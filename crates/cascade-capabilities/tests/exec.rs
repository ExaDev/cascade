#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

//! On Windows, the programs that these tests start are those of Git. One that is killed while it starts leaves the state that they all share half made, and every other one then fails to start. So a test kills a program only after it has printed something, or lets it end. Killing the shell of Git leaves what the shell started, so such a program must also end by itself once nobody reads its output.

mod common;

use cascade_capabilities::{LOCAL_OWNER, Ports, id, registry};
use cascade_engine::manage::{Capability, DeviceId, Grant, Scope};
use common::{device, node_device, node_with_folders};
use herald::{
    DispatchError, Request, Resource, cancellation,
    stream::{Connection, StreamMessage},
};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};
use tempfile::TempDir;

/// What waiting for a frame may take before the test calls it lost: far more than a local process needs, so it fails only when a frame never comes.
const FRAME_WAIT: Duration = Duration::from_secs(20);

fn request(
    caller: Option<cascade_capabilities::Caller>,
    who: &str,
    name: &str,
    input: Value,
) -> Request {
    Request {
        capability: id(name),
        identity: who.to_owned(),
        input,
        confirmed: true,
        confirmation: None,
        context: caller.map(herald::Context::new),
        resource: Resource::Unscoped,
    }
}

async fn open(
    node: &Arc<cascade_capabilities::Node>,
    request: Request,
) -> Result<Connection, DispatchError> {
    registry(node, &Arc::new(Ports::new(Arc::clone(node))))
        .unwrap()
        .open_stream(request, cancellation().1)
        .await
}

async fn next(connection: &mut Connection) -> Option<StreamMessage> {
    tokio::time::timeout(FRAME_WAIT, connection.from_handler.recv())
        .await
        .expect("a frame within the wait")
}

fn control(message: &StreamMessage) -> Value {
    let StreamMessage::Text(text) = message else {
        panic!("expected a text frame, got {message:?}");
    };
    serde_json::from_str(text).unwrap()
}

/// Every frame until the session exits, as the output it produced and the exit message.
async fn until_exit(connection: &mut Connection) -> (Vec<u8>, Value) {
    let mut output = Vec::new();
    loop {
        match next(connection)
            .await
            .expect("the stream ended before the session exited")
        {
            StreamMessage::Binary(frame) => output.extend_from_slice(&frame[1..]),
            message @ StreamMessage::Text(_) => {
                let message = control(&message);
                if message["type"] == "exited" {
                    return (output, message);
                }
            }
        }
    }
}

#[tokio::test]
async fn a_process_runs_in_its_folder_and_reports_how_it_ended() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[]);
    let mut connection = open(
        &node,
        request(
            None,
            LOCAL_OWNER,
            "process.open",
            json!({
                "folder": dir.path().to_str().unwrap(),
                "argv": ["sh", "-c", "echo out; echo err >&2; exit 3"],
            }),
        ),
    )
    .await
    .unwrap();
    assert_eq!(
        control(&next(&mut connection).await.unwrap())["type"],
        "ready"
    );
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit = loop {
        match next(&mut connection).await.unwrap() {
            StreamMessage::Binary(frame) => match frame[0] {
                0 => stdout.extend_from_slice(&frame[1..]),
                1 => stderr.extend_from_slice(&frame[1..]),
                tag => panic!("unknown stream tag {tag}"),
            },
            message @ StreamMessage::Text(_) => break control(&message),
        }
    };
    assert_eq!(String::from_utf8(stdout).unwrap(), "out\n");
    assert_eq!(String::from_utf8(stderr).unwrap(), "err\n");
    assert_eq!(exit["type"], "exited");
    assert_eq!(exit["code"], 3);
}

#[tokio::test]
async fn a_terminal_takes_keystrokes_and_ends_when_its_shell_does() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[]);
    let mut connection = open(
        &node,
        request(
            None,
            LOCAL_OWNER,
            "terminal.open",
            json!({"folder": dir.path().to_str().unwrap(), "shell": "sh"}),
        ),
    )
    .await
    .unwrap();
    assert_eq!(
        control(&next(&mut connection).await.unwrap())["type"],
        "ready"
    );
    connection
        .to_handler
        .send(StreamMessage::Text(
            json!({"type": "resize", "cols": 100, "rows": 30}).to_string(),
        ))
        .await
        .unwrap();
    connection
        .to_handler
        .send(StreamMessage::Binary(
            b"echo marker-$((20+22))\rexit 0\r".to_vec(),
        ))
        .await
        .unwrap();
    let (output, exit) = until_exit(&mut connection).await;
    assert!(
        String::from_utf8_lossy(&output).contains("marker-42"),
        "terminal output was {:?}",
        String::from_utf8_lossy(&output)
    );
    assert_eq!(exit["code"], 0);
}

#[tokio::test]
async fn a_message_that_is_not_a_control_message_ends_the_stream_with_the_reason() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[]);
    let mut connection = open(
        &node,
        request(
            None,
            LOCAL_OWNER,
            "process.open",
            json!({"folder": dir.path().to_str().unwrap(), "argv": ["sh", "-c", "while echo up; do sleep 1; done"]}),
        ),
    )
    .await
    .unwrap();
    assert_eq!(
        control(&next(&mut connection).await.unwrap())["type"],
        "ready"
    );
    let up = next(&mut connection).await.unwrap();
    assert!(matches!(up, StreamMessage::Binary(_)), "{up:?}");
    connection
        .to_handler
        .send(StreamMessage::Text("{\"type\":\"explode\"}".to_owned()))
        .await
        .unwrap();
    let failure = loop {
        // The program goes on writing until then.
        if let message @ StreamMessage::Text(_) = next(&mut connection).await.unwrap() {
            break control(&message);
        }
    };
    assert_eq!(failure["type"], "error");
    assert!(failure["message"].as_str().unwrap().contains("control"));
}

#[tokio::test]
async fn exec_authority_is_held_over_the_exact_folder_and_never_node_wide() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[]);
    let work = dir.path().to_str().unwrap().to_owned();
    let db = cascade_engine::db::StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&Grant {
        grantee: DeviceId::new("ops"),
        capability: Capability::ExecProc,
        scope: Scope::folder(work.clone()),
        granted_by: node_device(),
        expires: None,
    })
    .unwrap();
    let process = |folder: &str| {
        request(
            Some(device("ops")),
            "ops",
            "process.open",
            json!({"folder": folder, "argv": ["true"]}),
        )
    };
    let mut held = open(&node, process(&work)).await.unwrap();
    until_exit(&mut held).await;
    // The root is node-wide and no grant satisfies a dangerous capability there.
    assert!(matches!(
        open(&node, process("/")).await,
        Err(DispatchError::Denied)
    ));
    // exec:proc is not exec:pty.
    let terminal = request(
        Some(device("ops")),
        "ops",
        "terminal.open",
        json!({"folder": work}),
    );
    assert!(matches!(
        open(&node, terminal).await,
        Err(DispatchError::Denied)
    ));
}
