use bitcode::{Decode, Encode};
use fjall::{Database, Keyspace, KeyspaceCreateOptions, PersistMode};
use std::path::Path;

const ZSTD_MIN: usize = 1024;
const FLAG_ZSTD: u8 = 1 << 0;

pub struct Store {
    db: Database,
    keyspace: Keyspace,
}

impl Store {
    /// # Errors
    /// Returns an error if the operation fails.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Box<dyn std::error::Error>> {
        let db = Database::builder(path.as_ref()).open()?;
        let keyspace = db.keyspace("data", KeyspaceCreateOptions::default)?;
        Ok(Self { db, keyspace })
    }

    /// # Errors
    /// Returns an error if the operation fails.
    pub fn save<T: Encode>(
        &self,
        key: &[u8],
        value: &T,
        sync: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let raw = bitcode::encode(value);
        let mut out = Vec::with_capacity(1 + raw.len());

        if raw.len() >= ZSTD_MIN {
            let comp = zstd::encode_all(raw.as_slice(), 3)?;
            if comp.len() < raw.len() {
                out.push(FLAG_ZSTD);
                out.extend_from_slice(&comp);
            } else {
                out.push(0);
                out.extend_from_slice(&raw);
            }
        } else {
            out.push(0);
            out.extend_from_slice(&raw);
        }

        self.keyspace.insert(key, out)?;
        if sync {
            self.db.persist(PersistMode::SyncAll)?;
        }
        Ok(())
    }

    /// # Errors
    /// Returns an error if the operation fails.
    pub fn read<T: for<'a> Decode<'a>>(
        &self,
        key: &[u8],
    ) -> Result<Option<T>, Box<dyn std::error::Error>> {
        let Some(bytes) = self.keyspace.get(key)? else {
            return Ok(None);
        };
        let (flags, payload) = bytes.split_first().ok_or("empty record")?;

        let raw = if *flags & FLAG_ZSTD != 0 {
            zstd::decode_all(payload)?
        } else {
            payload.to_vec()
        };

        Ok(Some(bitcode::decode(&raw)?))
    }
}
