//! Running a command on this node: an interactive terminal and a headless process, each a stream that lives as long as the session does.
//!
//! The authority is the dangerous `exec:pty` or `exec:proc`, which no node-wide grant satisfies, so the caller names the folder the session runs in and holds the capability over exactly that folder; the root counts as node-wide and is refused. The session is killed when the stream closes, as the terminal route always did.
//!
//! **Messages.** The caller's binary frames are the process's standard input. The caller's text frames are JSON: `{"type":"resize","cols":N,"rows":N}` for a terminal and `{"type":"signal","signal":N}` for either. The node's binary frames are output, each beginning with one byte that names its stream (0 standard output, 1 standard error) followed by the bytes. The node's text frames are JSON: `{"type":"ready","session":N}` once the session runs, then `{"type":"exited","code":N|null,"signal":N|null}` when it ends, or `{"type":"error","message":"..."}` when it could not run.

use crate::{Declaration, Flags, grants::input, node::Node};
use cascade_exec::{ExecEvent, ExecProvider, ExecSessionId, ExecStreamKind, ProcSpec, PtySpec};
use herald::{
    Cancellation, Contract, Kind, PortFuture, Request,
    stream::{Duplex, StreamHandler, StreamMessage},
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};
use tokio::sync::mpsc;

/// The size a terminal opens at when the request names none.
const DEFAULT_COLS: u16 = 80;
const DEFAULT_ROWS: u16 = 24;

/// The signal that ends a session whose stream closed: SIGTERM.
const HANGUP_SIGNAL: i32 = 15;

/// The leading byte of an output frame.
const STDOUT: u8 = 0;
const STDERR: u8 = 1;

/// A terminal to open.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TerminalOpen {
    /// The folder the terminal opens in, which is its working directory and the scope the caller must hold `exec:pty` over. The root is refused.
    #[schemars(length(min = 1))]
    pub folder: String,
    /// The shell to run. The node's default when left out.
    #[serde(default)]
    pub shell: Option<String>,
    /// The width in columns, 80 when left out.
    #[serde(default)]
    pub cols: Option<u16>,
    /// The height in rows, 24 when left out.
    #[serde(default)]
    pub rows: Option<u16>,
}

/// A headless process to run.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProcessOpen {
    /// The folder the process runs in, which is its working directory and the scope the caller must hold `exec:proc` over. The root is refused.
    #[schemars(length(min = 1))]
    pub folder: String,
    /// The command and its arguments. The first is the program.
    #[schemars(length(min = 1))]
    pub argv: Vec<String>,
    /// Variables set in addition to the node's own environment.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

/// What a stream capability's output schema says: nothing, since what it produces is the stream.
#[derive(JsonSchema)]
#[allow(dead_code)]
struct Streamed {}

/// A control message the caller sends as a text frame.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Control {
    Resize { cols: u16, rows: u16 },
    Signal { signal: i32 },
}

fn text(message: &Value) -> StreamMessage {
    StreamMessage::Text(message.to_string())
}

fn error(message: impl std::fmt::Display) -> StreamMessage {
    text(&json!({"type": "error", "message": message.to_string()}))
}

/// What differs between the two kinds of session: how one starts, and what a control message does to it.
enum Session {
    Terminal(TerminalOpen),
    Process(ProcessOpen),
}

impl Session {
    async fn spawn(&self, exec: &dyn ExecProvider) -> Result<ExecSessionId, String> {
        match self {
            Self::Terminal(open) => exec
                .pty_spawn(PtySpec {
                    shell: open.shell.clone(),
                    argv: Vec::new(),
                    cwd: Some(open.folder.clone()),
                    env: Vec::new(),
                    cols: open.cols.unwrap_or(DEFAULT_COLS),
                    rows: open.rows.unwrap_or(DEFAULT_ROWS),
                })
                .await
                .map_err(|error| format!("could not start the terminal: {error}")),
            Self::Process(open) => exec
                .proc_spawn(ProcSpec {
                    argv: open.argv.clone(),
                    cwd: Some(open.folder.clone()),
                    env: open.env.clone().into_iter().collect(),
                })
                .await
                .map_err(|error| format!("could not start the process: {error}")),
        }
    }

    async fn write(
        &self,
        exec: &dyn ExecProvider,
        id: ExecSessionId,
        bytes: &[u8],
    ) -> Result<(), String> {
        match self {
            Self::Terminal(_) => exec.pty_write(id, bytes).await.map_err(|e| e.to_string()),
            // A headless process has no standard input channel in the provider.
            Self::Process(_) => Err("a process takes no input".to_owned()),
        }
    }

    async fn signal(
        &self,
        exec: &dyn ExecProvider,
        id: ExecSessionId,
        signal: i32,
    ) -> Result<(), String> {
        match self {
            Self::Terminal(_) => exec.pty_kill(id, signal).await.map_err(|e| e.to_string()),
            Self::Process(_) => exec
                .proc_signal(id, signal)
                .await
                .map_err(|e| e.to_string()),
        }
    }

    async fn end(&self, exec: &dyn ExecProvider, id: ExecSessionId) {
        let _ = match self {
            Self::Terminal(_) => exec.pty_kill(id, HANGUP_SIGNAL).await,
            Self::Process(_) => exec.proc_kill(id).await,
        };
    }
}

/// Runs one session for the stream, and ends it when the stream or the session does.
async fn serve(
    node: &Node,
    session: Session,
    mut duplex: Duplex,
    mut cancellation: Cancellation,
) -> Result<(), String> {
    let engine = node.engine().map_err(|failure| failure.message)?;
    let exec = engine
        .exec()
        .ok_or_else(|| "this node has no exec provider".to_owned())?
        .clone();
    let id = session.spawn(exec.as_ref()).await?;
    let Some(mut events) = exec.subscribe(id) else {
        session.end(exec.as_ref(), id).await;
        return Err("could not follow the session's output".to_owned());
    };
    let ready = text(&json!({"type": "ready", "session": id.0}));
    if duplex.outbound.send(ready).await.is_err() {
        session.end(exec.as_ref(), id).await;
        return Ok(());
    }
    loop {
        tokio::select! {
            () = cancellation.cancelled() => break,
            message = duplex.inbound.recv() => match message {
                // The caller went away.
                None => break,
                Some(StreamMessage::Binary(bytes)) => session.write(exec.as_ref(), id, &bytes).await?,
                Some(StreamMessage::Text(control)) => match serde_json::from_str::<Control>(&control) {
                    Ok(Control::Resize { cols, rows }) => match &session {
                        Session::Terminal(_) => exec.pty_resize(id, cols, rows).await.map_err(|e| e.to_string())?,
                        Session::Process(_) => return Err("a process has no size to change".to_owned()),
                    },
                    Ok(Control::Signal { signal }) => session.signal(exec.as_ref(), id, signal).await?,
                    Err(refused) => return Err(format!("not a control message: {refused}")),
                },
            },
            event = events.recv() => match event {
                None => break,
                Some(ExecEvent::Output { stream, bytes }) => {
                    let tag = if stream == ExecStreamKind::Stderr { STDERR } else { STDOUT };
                    let mut frame = Vec::with_capacity(bytes.len() + 1);
                    frame.push(tag);
                    frame.extend(bytes);
                    // A reader that is slow slows the process: the channel is bounded.
                    if duplex.outbound.send(StreamMessage::Binary(frame)).await.is_err() {
                        break;
                    }
                }
                Some(ExecEvent::Exited { code, signal }) => {
                    let _ = duplex
                        .outbound
                        .send(text(&json!({"type": "exited", "code": code, "signal": signal})))
                        .await;
                    return Ok(());
                }
            },
        }
    }
    session.end(exec.as_ref(), id).await;
    Ok(())
}

struct Terminal(Arc<Node>);
struct Process(Arc<Node>);

/// Opens `session` for `duplex`, telling the caller why it could not run.
async fn open(
    node: &Node,
    session: Result<Session, String>,
    duplex: Duplex,
    cancellation: Cancellation,
) -> Result<(), Value> {
    let outbound: mpsc::Sender<StreamMessage> = duplex.outbound.clone();
    let result = match session {
        Ok(session) => serve(node, session, duplex, cancellation).await,
        Err(message) => Err(message),
    };
    if let Err(message) = result {
        let _ = outbound.send(error(&message)).await;
        return Err(json!({"message": message}));
    }
    Ok(())
}

impl StreamHandler for Terminal {
    fn open<'a>(
        &'a self,
        request: &'a Request,
        duplex: Duplex,
        cancellation: Cancellation,
    ) -> PortFuture<'a, Result<(), Value>> {
        Box::pin(async move {
            let session = input::<TerminalOpen>(request.input.clone())
                .map(Session::Terminal)
                .map_err(|failure| failure.message);
            open(&self.0, session, duplex, cancellation).await
        })
    }
}

impl StreamHandler for Process {
    fn open<'a>(
        &'a self,
        request: &'a Request,
        duplex: Duplex,
        cancellation: Cancellation,
    ) -> PortFuture<'a, Result<(), Value>> {
        Box::pin(async move {
            let session = input::<ProcessOpen>(request.input.clone())
                .map(Session::Process)
                .map_err(|failure| failure.message);
            open(&self.0, session, duplex, cancellation).await
        })
    }
}

fn contract<I: JsonSchema>(declaration: &Declaration) -> Contract {
    let mut contract = crate::contract::<I, Streamed>(
        Kind::Stream,
        declaration,
        Flags {
            destructive: true,
            idempotent: false,
            confirm: false,
        },
    );
    contract.resource = Some("/folder".to_owned());
    contract
}

/// The exec capabilities with their handlers.
#[must_use]
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn StreamHandler>)> {
    vec![
        (
            contract::<TerminalOpen>(&Declaration {
                name: "terminal.open",
                title: "Open a terminal",
                description: "An interactive terminal on this node, in a folder, for as long as the stream lasts. Binary frames from the caller are keystrokes, and binary frames from the node are output, each led by a byte naming its stream. Text frames carry JSON: resize and signal from the caller, ready, exited and error from the node. Closing the stream ends the session.",
                needed: "exec:pty",
            }),
            Arc::new(Terminal(Arc::clone(node))),
        ),
        (
            contract::<ProcessOpen>(&Declaration {
                name: "process.open",
                title: "Run a process",
                description: "A headless process on this node, in a folder, for as long as the stream lasts. Binary frames from the node are its output, each led by a byte that is 0 for standard output and 1 for standard error. Text frames carry JSON: signal from the caller, ready, exited and error from the node. Closing the stream ends the process.",
                needed: "exec:proc",
            }),
            Arc::new(Process(Arc::clone(node))),
        ),
    ]
}
