//! `NFSv4.0` (RFC 7530, with the wire form of RFC 7531).
//!
//! [`compound`] serves a [`Volume`](super::volume::Volume). It has every operation of the protocol except delegations, named attributes, and links, which a client learns from the attributes or from `NFS4ERR_NOTSUPP`. A server that restarts has lost all state, and its clients must mount again.

pub mod attr;
pub mod codec;
pub mod compound;
pub mod handles;
pub mod proto;
pub mod state;

#[cfg(test)]
mod tests;
