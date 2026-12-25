//! An owner's own record of what it placed with peers: the key, how many copies it wants, and where they are.
//!
//! The keys are nowhere else, so what is placed cannot be read without this file. It is private to the user, and it is not what a holder sees.

use crate::{content::Hash, ledger::Ledger, seal::ContentKey};
use rusqlite::{OptionalExtension as _, Transaction, params};
use std::path::Path;

const SCHEMA: &str = "
CREATE TABLE kept (
    content BLOB PRIMARY KEY,
    name TEXT NOT NULL,
    key BLOB NOT NULL,
    copies INTEGER NOT NULL
) STRICT, WITHOUT ROWID;
CREATE TABLE holders (
    content BLOB NOT NULL,
    holder TEXT NOT NULL,
    PRIMARY KEY (content, holder)
) STRICT, WITHOUT ROWID;
";

/// A content that was placed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptContent {
    pub content: Hash,
    /// What its owner calls it. Holders are not told.
    pub name: String,
    pub key: ContentKey,
    /// How many holders are to have a copy.
    pub copies: u32,
    /// The device ids of the holders that may have a copy or part of one: every one that was asked to begin and did not refuse, and while they are being asked, all that will be.
    pub holders: Vec<String>,
}

/// The record in one file. Making one creates nothing.
#[derive(Debug)]
pub struct Kept(Ledger);

type Row = ([u8; 32], String, Vec<u8>, u32);

fn kept(tx: &Transaction<'_>, row: Row) -> anyhow::Result<KeptContent> {
    let (content, name, key, copies) = row;
    Ok(KeptContent {
        content: Hash::from_bytes(content),
        name,
        key: ContentKey::from_bytes(&key)
            .ok_or_else(|| anyhow::anyhow!("the record holds something that is not a key"))?,
        copies,
        holders: tx
            .prepare("SELECT holder FROM holders WHERE content = ?1 ORDER BY holder")?
            .query_map([content], |row| row.get(0))?
            .collect::<Result<_, _>>()?,
    })
}

fn row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Row> {
    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
}

impl Kept {
    /// The record in the file at `path`, which need not exist.
    #[must_use]
    pub fn new(path: &Path) -> Self {
        Self(Ledger::new(path.to_owned(), SCHEMA))
    }

    /// Records a content, replacing what was recorded of it. Record it before the first part is sent, so that no copy is ever anywhere without its key here.
    ///
    /// # Errors
    ///
    /// When the file cannot be written.
    pub fn record(&self, content: &KeptContent) -> anyhow::Result<()> {
        self.0.write(|tx| {
            tx.execute(
                "INSERT OR REPLACE INTO kept (content, name, key, copies) VALUES (?1, ?2, ?3, ?4)",
                params![
                    content.content.as_bytes(),
                    content.name,
                    content.key.reveal(),
                    content.copies
                ],
            )?;
            tx.execute(
                "DELETE FROM holders WHERE content = ?1",
                [content.content.as_bytes()],
            )?;
            for holder in &content.holders {
                tx.execute(
                    "INSERT OR IGNORE INTO holders (content, holder) VALUES (?1, ?2)",
                    params![content.content.as_bytes(), holder],
                )?;
            }
            Ok(())
        })
    }

    /// What is recorded of `content`.
    ///
    /// # Errors
    ///
    /// When the file cannot be read.
    pub fn get(&self, content: Hash) -> anyhow::Result<Option<KeptContent>> {
        let found = self.0.existing(|tx| {
            tx.query_row(
                "SELECT content, name, key, copies FROM kept WHERE content = ?1",
                [content.as_bytes()],
                row,
            )
            .optional()?
            .map(|row| kept(tx, row))
            .transpose()
        })?;
        Ok(found.flatten())
    }

    /// Every content recorded, by what its owner calls it.
    ///
    /// # Errors
    ///
    /// When the file cannot be read.
    pub fn list(&self) -> anyhow::Result<Vec<KeptContent>> {
        let all = self.0.existing(|tx| {
            let rows: Vec<Row> = tx
                .prepare("SELECT content, name, key, copies FROM kept ORDER BY name, content")?
                .query_map([], row)?
                .collect::<Result<_, _>>()?;
            rows.into_iter().map(|row| kept(tx, row)).collect()
        })?;
        Ok(all.unwrap_or_default())
    }

    /// Forgets `content` and its key, which makes every copy that is left unreadable to this machine. Returns `false` when nothing was recorded.
    ///
    /// # Errors
    ///
    /// When the file cannot be written.
    pub fn forget(&self, content: Hash) -> anyhow::Result<bool> {
        let forgotten = self.0.existing(|tx| {
            tx.execute(
                "DELETE FROM holders WHERE content = ?1",
                [content.as_bytes()],
            )?;
            Ok(tx.execute("DELETE FROM kept WHERE content = ?1", [content.as_bytes()])? > 0)
        })?;
        Ok(forgotten.unwrap_or(false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_is_replaced_read_and_forgotten() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("kept.db");
        let kept = Kept::new(&path);
        let content = Hash::of(b"content");
        assert_eq!(kept.get(content).unwrap(), None);
        assert!(!kept.forget(content).unwrap());
        assert!(!path.exists(), "reading creates nothing");

        let mut one = KeptContent {
            content,
            name: "checkpoint".to_owned(),
            key: ContentKey::generate().unwrap(),
            copies: 2,
            holders: vec!["A".to_owned(), "B".to_owned()],
        };
        kept.record(&one).unwrap();
        one.holders = vec!["B".to_owned(), "C".to_owned()];
        kept.record(&one).unwrap();
        // Another process reads the same file.
        let other = Kept::new(&path);
        assert_eq!(other.get(content).unwrap().as_ref(), Some(&one));
        assert_eq!(other.list().unwrap(), [one]);
        assert!(other.forget(content).unwrap());
        assert_eq!(kept.list().unwrap(), []);
    }
}
