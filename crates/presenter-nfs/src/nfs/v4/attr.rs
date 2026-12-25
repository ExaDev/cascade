//! File attributes (RFC 7530, section 5): which ones the server has, and their wire form.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::codec::{BadXdr, Reader, put_bitmap, put_bool, put_opaque, put_u32, put_u64};
use super::handles::FileId;
use super::proto::{
    FATTR4_CHANGE, FATTR4_CHOWN_RESTRICTED, FATTR4_FH_EXPIRE_TYPE, FATTR4_FILEHANDLE,
    FATTR4_FILEID, FATTR4_FSID, FATTR4_HOMOGENEOUS, FATTR4_LEASE_TIME, FATTR4_LINK_SUPPORT,
    FATTR4_MAXFILESIZE, FATTR4_MAXLINK, FATTR4_MAXNAME, FATTR4_MAXREAD, FATTR4_MAXWRITE,
    FATTR4_MODE, FATTR4_MOUNTED_ON_FILEID, FATTR4_NAMED_ATTR, FATTR4_NO_TRUNC, FATTR4_NUMLINKS,
    FATTR4_OWNER, FATTR4_OWNER_GROUP, FATTR4_RAWDEV, FATTR4_RDATTR_ERROR, FATTR4_SIZE,
    FATTR4_SPACE_AVAIL, FATTR4_SPACE_FREE, FATTR4_SPACE_TOTAL, FATTR4_SPACE_USED,
    FATTR4_SUPPORTED_ATTRS, FATTR4_SYMLINK_SUPPORT, FATTR4_TIME_ACCESS, FATTR4_TIME_ACCESS_SET,
    FATTR4_TIME_METADATA, FATTR4_TIME_MODIFY, FATTR4_TIME_MODIFY_SET, FATTR4_TYPE,
    FATTR4_UNIQUE_HANDLES, NF4DIR, NF4REG, NFS4_OK, NFS4ERR_ATTRNOTSUPP, NFS4ERR_BADXDR,
    NFS4ERR_INVAL, NFS4ERR_PERM, SET_TO_CLIENT_TIME4, SET_TO_SERVER_TIME4,
};
use super::state::LEASE;
use crate::nfs::volume::{AttributeChange, Attributes, Space};

/// The most data that one READ or WRITE carries.
pub const MAX_IO: u32 = 1024 * 1024;

/// The longest name, which the file systems below also have.
pub const MAX_NAME: usize = 255;

/// The attributes that a client may read.
const READABLE: [u32; 35] = [
    FATTR4_SUPPORTED_ATTRS,
    FATTR4_TYPE,
    FATTR4_FH_EXPIRE_TYPE,
    FATTR4_CHANGE,
    FATTR4_SIZE,
    FATTR4_LINK_SUPPORT,
    FATTR4_SYMLINK_SUPPORT,
    FATTR4_NAMED_ATTR,
    FATTR4_FSID,
    FATTR4_UNIQUE_HANDLES,
    FATTR4_LEASE_TIME,
    FATTR4_RDATTR_ERROR,
    FATTR4_CHOWN_RESTRICTED,
    FATTR4_FILEHANDLE,
    FATTR4_FILEID,
    FATTR4_HOMOGENEOUS,
    FATTR4_MAXFILESIZE,
    FATTR4_MAXLINK,
    FATTR4_MAXNAME,
    FATTR4_MAXREAD,
    FATTR4_MAXWRITE,
    FATTR4_MODE,
    FATTR4_NO_TRUNC,
    FATTR4_NUMLINKS,
    FATTR4_OWNER,
    FATTR4_OWNER_GROUP,
    FATTR4_RAWDEV,
    FATTR4_SPACE_AVAIL,
    FATTR4_SPACE_FREE,
    FATTR4_SPACE_TOTAL,
    FATTR4_SPACE_USED,
    FATTR4_TIME_ACCESS,
    FATTR4_TIME_METADATA,
    FATTR4_TIME_MODIFY,
    FATTR4_MOUNTED_ON_FILEID,
];

/// The attributes that only SETATTR, OPEN and CREATE name.
const WRITE_ONLY: [u32; 2] = [FATTR4_TIME_ACCESS_SET, FATTR4_TIME_MODIFY_SET];

/// The user and group that own every file, as decimal ids: a client that authenticates with `AUTH_SYS` works with ids and has no names to map (RFC 7530, section 5.9).
#[derive(Debug, Clone)]
pub struct Ownership {
    pub user: String,
    pub group: String,
}

impl Ownership {
    /// The user that runs the server.
    #[cfg(unix)]
    #[must_use]
    pub fn of_server() -> Self {
        Self {
            user: rustix::process::geteuid().as_raw().to_string(),
            group: rustix::process::getegid().as_raw().to_string(),
        }
    }

    /// Windows has no numeric ids.
    #[cfg(not(unix))]
    #[must_use]
    pub fn of_server() -> Self {
        Self {
            user: "nobody".to_owned(),
            group: "nogroup".to_owned(),
        }
    }
}

/// The values of a file's attributes.
#[derive(Debug, Clone, Copy)]
pub struct FileView<'a> {
    pub id: FileId,
    pub handle: &'a [u8],
    pub attributes: Attributes,
    pub writable: bool,
    pub space: Space,
    pub owner: &'a Ownership,
}

/// Whether `requested` needs [`FileView::space`].
#[must_use]
pub fn needs_space(requested: &[u32]) -> bool {
    requested.iter().any(|attribute| {
        matches!(
            *attribute,
            FATTR4_SPACE_AVAIL | FATTR4_SPACE_FREE | FATTR4_SPACE_TOTAL
        )
    })
}

/// Encodes a `fattr4` with the requested attributes that the server has.
pub fn put_fattr(out: &mut Vec<u8>, requested: &[u32], view: &FileView<'_>) {
    let granted: Vec<u32> = READABLE
        .into_iter()
        .filter(|attribute| requested.contains(attribute))
        .collect();
    let mut values = Vec::new();
    for attribute in &granted {
        put_value(&mut values, *attribute, view);
    }
    put_bitmap(out, &granted);
    put_opaque(out, &values);
}

/// Encodes a `fattr4` that says only why the attributes of a directory entry are missing.
pub fn put_fattr_error(out: &mut Vec<u8>, status: u32) {
    put_bitmap(out, &[FATTR4_RDATTR_ERROR]);
    put_opaque(out, &status.to_be_bytes());
}

fn put_value(out: &mut Vec<u8>, attribute: u32, view: &FileView<'_>) {
    let attributes = &view.attributes;
    match attribute {
        FATTR4_SUPPORTED_ATTRS => {
            let all: Vec<u32> = READABLE.into_iter().chain(WRITE_ONLY).collect();
            put_bitmap(out, &all);
        }
        FATTR4_TYPE => put_u32(out, if attributes.is_dir { NF4DIR } else { NF4REG }),
        // A handle names its file for as long as both exist.
        FATTR4_FH_EXPIRE_TYPE => put_u32(out, 0),
        FATTR4_CHANGE => put_u64(out, attributes.change),
        FATTR4_SIZE | FATTR4_SPACE_USED => put_u64(out, attributes.size),
        FATTR4_LINK_SUPPORT | FATTR4_SYMLINK_SUPPORT | FATTR4_NAMED_ATTR => put_bool(out, false),
        FATTR4_FSID => {
            put_u64(out, 1);
            put_u64(out, 0);
        }
        FATTR4_UNIQUE_HANDLES | FATTR4_CHOWN_RESTRICTED | FATTR4_HOMOGENEOUS | FATTR4_NO_TRUNC => {
            put_bool(out, true);
        }
        FATTR4_LEASE_TIME => {
            put_u32(out, u32::try_from(LEASE.as_secs()).unwrap_or(u32::MAX));
        }
        FATTR4_RDATTR_ERROR => put_u32(out, NFS4_OK),
        FATTR4_FILEHANDLE => put_opaque(out, view.handle),
        FATTR4_FILEID | FATTR4_MOUNTED_ON_FILEID => put_u64(out, view.id),
        // Clients hold a file offset in a signed 64-bit integer.
        FATTR4_MAXFILESIZE => put_u64(out, i64::MAX.unsigned_abs()),
        FATTR4_MAXLINK | FATTR4_NUMLINKS => put_u32(out, 1),
        FATTR4_MAXNAME => put_u32(out, u32::try_from(MAX_NAME).unwrap_or(u32::MAX)),
        FATTR4_MAXREAD | FATTR4_MAXWRITE => put_u64(out, u64::from(MAX_IO)),
        FATTR4_MODE => put_u32(out, mode(attributes, view.writable)),
        FATTR4_OWNER => put_opaque(out, view.owner.user.as_bytes()),
        FATTR4_OWNER_GROUP => put_opaque(out, view.owner.group.as_bytes()),
        FATTR4_RAWDEV => put_u64(out, 0),
        FATTR4_SPACE_AVAIL | FATTR4_SPACE_FREE => put_u64(out, view.space.free),
        FATTR4_SPACE_TOTAL => put_u64(out, view.space.total),
        // The volume records only when the content changed. A file without a time shows the epoch.
        FATTR4_TIME_ACCESS | FATTR4_TIME_METADATA | FATTR4_TIME_MODIFY => {
            put_time(out, attributes.modified.unwrap_or(UNIX_EPOCH));
        }
        _ => {}
    }
}

const fn mode(attributes: &Attributes, writable: bool) -> u32 {
    let all = if attributes.is_dir || attributes.executable {
        0o755
    } else {
        0o644
    };
    if writable { all } else { all & 0o555 }
}

fn put_time(out: &mut Vec<u8>, time: SystemTime) {
    let (seconds, nanoseconds) = match time.duration_since(UNIX_EPOCH) {
        Ok(after) => (after.as_secs(), after.subsec_nanos()),
        // The seconds are signed and the nanoseconds count forwards from them.
        Err(before) => {
            let before = before.duration();
            match before.subsec_nanos() {
                0 => (before.as_secs().wrapping_neg(), 0),
                nanoseconds => (
                    before.as_secs().wrapping_add(1).wrapping_neg(),
                    1_000_000_000 - nanoseconds,
                ),
            }
        }
    };
    put_u64(out, seconds);
    put_u32(out, nanoseconds);
}

/// The attributes that a request sets, and their numbers for the reply.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Requested {
    pub change: AttributeChange,
    pub attributes: Vec<u32>,
}

/// Decodes the `fattr4` of a SETATTR, OPEN or CREATE. The outer error is that of arguments that cannot be decoded, the inner one refuses attributes that can.
pub fn read_fattr(
    args: &mut Reader<'_>,
    owner: &Ownership,
) -> Result<Result<Requested, u32>, BadXdr> {
    let attributes = args.bitmap()?;
    let mut values = Reader::new(args.opaque()?);
    let mut change = AttributeChange::default();
    for attribute in &attributes {
        match *attribute {
            FATTR4_SIZE => change.size = Some(values.u64()?),
            FATTR4_MODE => change.executable = Some(values.u32()? & 0o100 != 0),
            FATTR4_TIME_MODIFY_SET => match read_time(&mut values)? {
                Ok(time) => change.modified = Some(time),
                Err(status) => return Ok(Err(status)),
            },
            // The volume has no time of last access.
            FATTR4_TIME_ACCESS_SET => {
                if let Err(status) = read_time(&mut values)? {
                    return Ok(Err(status));
                }
            }
            FATTR4_OWNER | FATTR4_OWNER_GROUP => {
                let only = if *attribute == FATTR4_OWNER {
                    &owner.user
                } else {
                    &owner.group
                };
                if values.opaque()? != only.as_bytes() {
                    return Ok(Err(NFS4ERR_PERM));
                }
            }
            readable if READABLE.contains(&readable) => return Ok(Err(NFS4ERR_INVAL)),
            _ => return Ok(Err(NFS4ERR_ATTRNOTSUPP)),
        }
    }
    if !values.is_empty() {
        return Ok(Err(NFS4ERR_BADXDR));
    }
    Ok(Ok(Requested { change, attributes }))
}

fn read_time(values: &mut Reader<'_>) -> Result<Result<SystemTime, u32>, BadXdr> {
    match values.u32()? {
        SET_TO_SERVER_TIME4 => Ok(Ok(SystemTime::now())),
        SET_TO_CLIENT_TIME4 => {
            let seconds = values.u64()?.cast_signed();
            let nanoseconds = values.u32()?;
            if nanoseconds >= 1_000_000_000 {
                return Ok(Err(NFS4ERR_INVAL));
            }
            let whole = Duration::from_secs(seconds.unsigned_abs());
            let base = if seconds < 0 {
                UNIX_EPOCH.checked_sub(whole)
            } else {
                UNIX_EPOCH.checked_add(whole)
            };
            Ok(base
                .and_then(|base| base.checked_add(Duration::from_nanos(u64::from(nanoseconds))))
                .ok_or(NFS4ERR_INVAL))
        }
        _ => Err(BadXdr),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(owner: &Ownership) -> FileView<'_> {
        FileView {
            id: 9,
            handle: b"handle",
            attributes: Attributes {
                is_dir: false,
                size: 3,
                executable: true,
                change: 77,
                modified: Some(UNIX_EPOCH + Duration::new(5, 6)),
            },
            writable: true,
            space: Space { total: 10, free: 4 },
            owner,
        }
    }

    fn owner() -> Ownership {
        Ownership {
            user: "501".to_owned(),
            group: "20".to_owned(),
        }
    }

    #[test]
    fn a_fattr_holds_its_values_in_opaque_data_in_the_order_of_their_numbers() {
        let mut out = Vec::new();
        // In an order that is not that of the numbers, with one (12, the ACL) that the server does not have.
        let requested = [FATTR4_MODE, FATTR4_SIZE, 12, FATTR4_TYPE];
        put_fattr(&mut out, &requested, &view(&owner()));
        let mut wire = Reader::new(&out);
        assert_eq!(
            wire.bitmap(),
            Ok(vec![FATTR4_TYPE, FATTR4_SIZE, FATTR4_MODE])
        );
        let mut values = Reader::new(wire.opaque().unwrap());
        assert_eq!(values.u32(), Ok(NF4REG));
        assert_eq!(values.u64(), Ok(3));
        assert_eq!(values.u32(), Ok(0o755));
        assert!(values.is_empty() && wire.is_empty());
    }

    #[test]
    fn every_supported_attribute_has_a_value() {
        for attribute in READABLE {
            let mut out = Vec::new();
            put_value(&mut out, attribute, &view(&owner()));
            assert!(!out.is_empty(), "attribute {attribute}");
        }
    }

    #[test]
    fn a_time_before_the_epoch_keeps_its_nanoseconds_positive() {
        let mut out = Vec::new();
        let time = UNIX_EPOCH - Duration::new(1, 250_000_000);
        put_time(&mut out, time);
        let mut wire = SET_TO_CLIENT_TIME4.to_be_bytes().to_vec();
        wire.extend_from_slice(&out);
        assert_eq!(read_time(&mut Reader::new(&wire)), Ok(Ok(time)));
        assert_eq!(Reader::new(&out).u64(), Ok((-2_i64).cast_unsigned()));
    }

    #[test]
    fn a_change_of_an_attribute_that_cannot_change_is_refused() {
        let cases = [
            (FATTR4_TYPE, NFS4ERR_INVAL),
            (FATTR4_OWNER, NFS4ERR_PERM),
            (12, NFS4ERR_ATTRNOTSUPP),
        ];
        for (attribute, status) in cases {
            let mut args = Vec::new();
            put_bitmap(&mut args, &[attribute]);
            put_opaque(&mut args, b"\0\0\0\x03502\0");
            let result = read_fattr(&mut Reader::new(&args), &owner());
            assert_eq!(result, Ok(Err(status)), "attribute {attribute}");
        }
    }
}
