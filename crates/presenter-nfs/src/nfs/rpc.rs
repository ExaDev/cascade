//! ONC RPC version 2 over TCP (RFC 5531).

use tokio::io::{AsyncRead, AsyncReadExt};

use super::v4::codec::{BadXdr, Reader, put_opaque, put_u32};

/// The bit of a record mark that says that no fragment follows. The other bits are the length of the fragment.
const LAST_FRAGMENT: u32 = 1 << 31;

const CALL: u32 = 0;
const REPLY: u32 = 1;
const RPC_VERSION: u32 = 2;
const MSG_ACCEPTED: u32 = 0;
const MSG_DENIED: u32 = 1;
const RPC_MISMATCH: u32 = 0;
const AUTH_NONE: u32 = 0;
const AUTH_SYS: u32 = 1;

/// Why an accepted call has no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    ProgramUnavailable,
    /// The server has the program in these versions only.
    VersionMismatch {
        low: u32,
        high: u32,
    },
    ProcedureUnavailable,
    GarbageArguments,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Call<'a> {
    pub xid: u32,
    pub program: u32,
    pub version: u32,
    pub procedure: u32,
    /// The user that an `AUTH_SYS` credential names. Nothing proves it.
    pub user: Option<u32>,
    pub arguments: &'a [u8],
}

/// A message that is not a call that this server can answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BadCall {
    /// There is nothing to reply to.
    Malformed,
    /// The caller uses another version of RPC; this is the reply.
    Reply(Vec<u8>),
}

impl From<BadXdr> for BadCall {
    fn from(BadXdr: BadXdr) -> Self {
        Self::Malformed
    }
}

impl<'a> Call<'a> {
    pub fn decode(message: &'a [u8]) -> Result<Self, BadCall> {
        let mut reader = Reader::new(message);
        let xid = reader.u32()?;
        if reader.u32()? != CALL {
            return Err(BadCall::Malformed);
        }
        if reader.u32()? != RPC_VERSION {
            let mut reply = Vec::new();
            for word in [
                xid,
                REPLY,
                MSG_DENIED,
                RPC_MISMATCH,
                RPC_VERSION,
                RPC_VERSION,
            ] {
                put_u32(&mut reply, word);
            }
            return Err(BadCall::Reply(reply));
        }
        let (program, version, procedure) = (reader.u32()?, reader.u32()?, reader.u32()?);
        let flavour = reader.u32()?;
        let credential = reader.opaque()?;
        let user = if flavour == AUTH_SYS {
            let mut credential = Reader::new(credential);
            // A stamp and the name of the machine come first.
            credential.u32()?;
            credential.opaque()?;
            Some(credential.u32()?)
        } else {
            None
        };
        let _verifier_flavour = reader.u32()?;
        let _verifier = reader.opaque()?;
        Ok(Self {
            xid,
            program,
            version,
            procedure,
            user,
            arguments: reader.rest(),
        })
    }

    #[must_use]
    pub fn reply(&self, result: Result<Vec<u8>, Refusal>) -> Vec<u8> {
        let mut reply = Vec::new();
        for word in [self.xid, REPLY, MSG_ACCEPTED, AUTH_NONE] {
            put_u32(&mut reply, word);
        }
        put_opaque(&mut reply, &[]);
        match result {
            Ok(result) => {
                put_u32(&mut reply, 0);
                reply.extend_from_slice(&result);
            }
            Err(Refusal::ProgramUnavailable) => put_u32(&mut reply, 1),
            Err(Refusal::VersionMismatch { low, high }) => {
                for word in [2, low, high] {
                    put_u32(&mut reply, word);
                }
            }
            Err(Refusal::ProcedureUnavailable) => put_u32(&mut reply, 3),
            Err(Refusal::GarbageArguments) => put_u32(&mut reply, 4),
        }
        reply
    }
}

/// Reads one message, or `None` when the peer closed the connection between messages.
///
/// # Errors
///
/// Fails when the connection does, or when the message is longer than `limit`.
pub async fn read_record(
    stream: &mut (impl AsyncRead + Unpin + Send),
    limit: usize,
) -> std::io::Result<Option<Vec<u8>>> {
    let mut message = Vec::new();
    let mut first = true;
    loop {
        let mark = match stream.read_u32().await {
            Ok(mark) => mark,
            Err(error) if first && error.kind() == std::io::ErrorKind::UnexpectedEof => {
                return Ok(None);
            }
            Err(error) => return Err(error),
        };
        first = false;
        let length = usize::try_from(mark & !LAST_FRAGMENT).unwrap_or(usize::MAX);
        let before = message.len();
        if length > limit - before {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("RPC message longer than {limit} bytes"),
            ));
        }
        message.resize(before + length, 0);
        stream
            .read_exact(message.get_mut(before..).unwrap_or_default())
            .await?;
        if mark & LAST_FRAGMENT != 0 {
            return Ok(Some(message));
        }
    }
}

/// `message` as a record of one fragment.
#[must_use]
pub fn record(message: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(message.len() + 4);
    // The server's replies are far shorter than the 2 GiB that a fragment can be.
    put_u32(
        &mut out,
        LAST_FRAGMENT | u32::try_from(message.len()).unwrap_or(u32::MAX),
    );
    out.extend_from_slice(message);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_record_mark_holds_a_length_and_the_last_fragment_bit() {
        // RFC 5531, section 11: the first fragment has more to follow, the second has not.
        let wire = [
            &[0, 0, 0, 2][..],
            b"ab",
            &[0x80, 0, 0, 1],
            b"c",
            &[0x80, 0, 0, 0],
        ]
        .concat();
        let mut stream = wire.as_slice();
        assert_eq!(read_record(&mut stream, 3).await.unwrap().unwrap(), b"abc");
        assert_eq!(read_record(&mut stream, 3).await.unwrap().unwrap(), b"");
        assert_eq!(read_record(&mut stream, 3).await.unwrap(), None);
        assert_eq!(record(b"abc"), *b"\x80\0\0\x03abc");
    }

    #[tokio::test]
    async fn a_record_over_the_limit_or_cut_short_is_an_error() {
        let mut long = &b"\0\0\0\x02ab\x80\0\0\x02cd"[..];
        assert!(read_record(&mut long, 3).await.is_err());
        let mut short = &b"\x80\0\0\x05ab"[..];
        assert!(read_record(&mut short, 9).await.is_err());
    }

    #[test]
    fn a_call_names_its_user_and_replies_have_the_wire_form_of_rfc_5531() {
        let mut message = Vec::new();
        for word in [7, 0, 2, 100_003, 4, 1, AUTH_SYS] {
            put_u32(&mut message, word);
        }
        let mut credential = Vec::new();
        put_u32(&mut credential, 0);
        put_opaque(&mut credential, b"host");
        for word in [501, 20, 0] {
            put_u32(&mut credential, word);
        }
        put_opaque(&mut message, &credential);
        put_u32(&mut message, AUTH_NONE);
        put_opaque(&mut message, &[]);
        message.extend_from_slice(b"args");

        let call = Call::decode(&message).unwrap();
        assert_eq!(
            (call.program, call.version, call.procedure),
            (100_003, 4, 1)
        );
        assert_eq!((call.user, call.arguments), (Some(501), &b"args"[..]));

        let words = |reply: Vec<u8>| -> Vec<u32> {
            reply
                .chunks(4)
                .map(|word| u32::from_be_bytes(word.try_into().unwrap()))
                .collect()
        };
        assert_eq!(
            words(call.reply(Ok(vec![0, 0, 0, 9]))),
            [7, 1, 0, 0, 0, 0, 9]
        );
        let refusal = Refusal::VersionMismatch { low: 3, high: 4 };
        assert_eq!(words(call.reply(Err(refusal))), [7, 1, 0, 0, 0, 2, 3, 4]);

        // Byte 11 is the RPC version.
        message[11] = 3;
        let Err(BadCall::Reply(reply)) = Call::decode(&message) else {
            panic!("a call of RPC version 3 was accepted");
        };
        assert_eq!(words(reply), [7, 1, 1, 0, 2, 2]);
    }
}
