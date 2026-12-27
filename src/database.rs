use bitcode::{Decode, Encode};
use fjall::{Database as FjallDb, Keyspace, KeyspaceCreateOptions, PersistMode};

const ZSTD_MIN: usize = 1024;
const FLAG_ZSTD: u8 = 1 << 0;

pub struct Store {
    db: FjallDb,
    ks: Keyspace,
}

impl Store {
    pub fn open(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let db = FjallDb::builder(path).open()?;
        let ks = db.keyspace("data", KeyspaceCreateOptions::default)?;
        Ok(Self { db, ks })
    }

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

        self.ks.insert(key, out)?;
        if sync {
            self.db.persist(PersistMode::SyncAll)?;
        }
        Ok(())
    }

    pub fn read<T: for<'a> Decode<'a>>(
        &self,
        key: &[u8],
    ) -> Result<Option<T>, Box<dyn std::error::Error>> {
        let Some(bytes) = self.ks.get(key)? else {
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