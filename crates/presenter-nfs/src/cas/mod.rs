//! Volumes that keep their files in a fabric [`CasLeaseStore`](fabric_traits::CasLeaseStore) and are shown to the host over `NFSv4`.

pub mod presenter;
mod record;
pub mod volume;
