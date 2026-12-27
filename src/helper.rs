//! Chapter 4: Bitcoin encodings. Fixed-width integers use Rust's `to_le_bytes` / `from_le_bytes`.
use crate::ecc::S256Point;
use bitcoin::consensus::{encode, serialize};
use bitcoin::hashes::{Hash, hash160, sha256d};
use bitcoin::{Address, NetworkKind, PublicKey, VarInt};

pub use bitcoin::base58::{encode as encode_base58, encode_check as encode_base58_checksum};

pub fn hash160(data: &[u8]) -> [u8; 20] {
    hash160::Hash::hash(data).to_byte_array()
}
pub fn hash256(data: &[u8]) -> [u8; 32] {
    sha256d::Hash::hash(data).to_byte_array()
}

pub fn address(point: S256Point, compressed: bool, network: NetworkKind) -> Address {
    let key = PublicKey {
        inner: point,
        compressed,
    };
    Address::p2pkh(key.pubkey_hash(), network)
}

pub fn encode_varint(value: u64) -> Vec<u8> {
    serialize(&VarInt(value))
}

/// Consume just one CompactSize integer, leaving the rest of the stream intact.
pub fn read_varint(input: &mut &[u8]) -> Result<u64, encode::Error> {
    let (VarInt(value), consumed) = encode::deserialize_partial(input)?;
    *input = &input[consumed..];
    Ok(value)
}
