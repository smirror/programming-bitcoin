//! Chapter 5: transactions, previous outputs and fees (in satoshis).
use bitcoin::consensus::encode::{self, deserialize_hex, serialize_hex};
use bitcoin::NetworkKind;
use std::collections::BTreeMap;
use std::io::{Read, Write};

pub use bitcoin::consensus::serialize;
pub use bitcoin::{OutPoint, Transaction as Tx, TxIn, TxOut, Txid};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub fn parse(raw: &[u8]) -> std::result::Result<Tx, encode::Error> {
    encode::deserialize(raw)
}

/// Offline by default. Call `with_network` to allow Blockstream requests on cache misses.
#[derive(Default)]
pub struct TxFetcher {
    cache: BTreeMap<Txid, Tx>,
    network: Option<NetworkKind>,
}

impl TxFetcher {
    pub fn with_network(mut self, network: NetworkKind) -> Self {
        self.network = Some(network);
        self
    }

    fn decode(id: Txid, hex: &str) -> Result<Tx> {
        let tx: Tx = deserialize_hex(hex.trim())?;
        if tx.compute_txid() != id {
            return Err(format!("transaction ID mismatch for {id}").into());
        }
        Ok(tx)
    }

    pub fn load_cache(reader: impl Read) -> Result<Self> {
        let entries: BTreeMap<String, String> = serde_json::from_reader(reader)?;
        let mut fetcher = Self::default();
        for (id, raw) in entries {
            let id = id.parse()?;
            fetcher.cache.insert(id, Self::decode(id, &raw)?);
        }
        Ok(fetcher)
    }

    pub fn dump_cache(&self, writer: impl Write) -> Result<()> {
        let entries: BTreeMap<_, _> = self
            .cache
            .iter()
            .map(|(id, tx)| (id.to_string(), serialize_hex(tx)))
            .collect();
        serde_json::to_writer_pretty(writer, &entries)?;
        Ok(())
    }

    pub fn fetch(&mut self, id: Txid, fresh: bool) -> Result<&Tx> {
        if fresh || !self.cache.contains_key(&id) {
            let base = match self.network {
                Some(NetworkKind::Main) => "https://blockstream.info/api",
                Some(NetworkKind::Test) => "https://blockstream.info/testnet/api",
                None => return Err(format!("offline: cannot fetch {id}").into()),
            };
            let raw = ureq::get(format!("{base}/tx/{id}/hex"))
                .call()?
                .body_mut()
                .read_to_string()?;
            self.cache.insert(id, Self::decode(id, &raw)?);
        }
        Ok(&self.cache[&id])
    }

    pub fn previous_output(&mut self, outpoint: OutPoint) -> Result<&TxOut> {
        self.fetch(outpoint.txid, false)?
            .output
            .get(outpoint.vout as usize)
            .ok_or_else(|| format!("missing output {outpoint}").into())
    }

    pub fn fee(&mut self, tx: &Tx) -> Result<u64> {
        let mut total = 0u64;
        for input in &tx.input {
            let value = self.previous_output(input.previous_output)?.value.to_sat();
            total = total.checked_add(value).ok_or("input value overflow")?;
        }
        for output in &tx.output {
            total = total
                .checked_sub(output.value.to_sat())
                .ok_or("outputs exceed inputs")?;
        }
        Ok(total)
    }
}
