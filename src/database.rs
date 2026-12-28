use bitcode::{Decode, Encode};
use fjall::{Config, Keyspace, PartitionCreateOptions, PartitionHandle, PersistMode};

const ZSTD_MIN: usize = 1024;
const FLAG_ZSTD: u8 = 1 << 0;

pub struct Store {
    keyspace: Keyspace,
    partition: PartitionHandle,
}

impl Store {
    pub fn open(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let keyspace = Config::new(path).open()?;
        let partition = keyspace.open_partition("data", PartitionCreateOptions::default())?;
        Ok(Self { keyspace, partition })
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

        self.partition.insert(key, out)?;
        if sync {
            self.keyspace.persist(PersistMode::SyncAll)?;
        }
        Ok(())
    }

    pub fn read<T: for<'a> Decode<'a>>(
        &self,
        key: &[u8],
    ) -> Result<Option<T>, Box<dyn std::error::Error>> {
        let Some(bytes) = self.partition.get(key)? else {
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