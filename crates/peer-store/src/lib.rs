//! Keeping content with peers, and sharing it by name.
//!
//! **Content** is named by the hash of what is stored ([`content`]): a root names pages, and pages name chunks, so any holder's answer is checked against the name alone and a holder need not be trusted.
//!
//! **Sealed content** is encrypted by whoever produced it before anything leaves the machine ([`seal`]). Its name is the hash of the ciphertext. No message to a holder has a place for a key, so a holder has the ciphertext, its size and its timing. **Open content** is what its publisher wants every peer it trusts to read, such as public model weights. The machine it is on publishes it; it is never placed with a peer.
//!
//! **A holder** ([`Service`] over a [`Store`]) keeps for a peer what its own owner offered that peer, and refuses the rest. It has no offers to begin with, and then keeps nothing and creates nothing. The application says whom it admits ([`Admission`]). A peer it does not admit is refused, and what an owner stored that no longer stands is *frozen*: nobody reads it, changes it or deletes it, and its bytes stay. It is asked anew for every request, so a removal counts at once and an admission made again lifts it.
//!
//! **An owner** places content in several copies, makes a lost copy again from one that is left, and reads from whichever holder answers with the right bytes ([`place`], [`fetch`]). What it placed, where, and the key are in its own record ([`Kept`]). [`Owner`] does all of that and keeps the record.
//!
//! Nothing here opens a connection or listens, and nothing this crate is built from does: [`Holder`] and [`Peers`] are what a transport implements, and the caller of a [`Service`] says which peer it proved. So an application that has an identity, rules and a transport of its own uses this crate with them, and there is no other way in.

#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)
)]

pub mod content;
mod holder;
mod kept;
mod ledger;
mod owner;
mod pack;
pub mod seal;
mod service;
mod store;

pub use content::{Hash, Root};
pub use holder::{
    Copies, Fault, FetchError, Holder, HolderError, Parts, PlaceError, Placement, fetch, place,
    withdraw,
};
pub use kept::{Kept, KeptContent};
pub use owner::{NotAReference, Owner, OwnerError, Peers, Placed, Reachable, Reference};
pub use pack::{PackError, Packed};
pub use seal::ContentKey;
pub use service::{Admission, Refusal, Service, Status};
pub use store::{Contents, HeldContent, Offer, Store, StoreError, Usage};
