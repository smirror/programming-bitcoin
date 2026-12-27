use bitcoin::hex::{DisplayHex, FromHex};
use programming_bitcoin::tx::{Tx, TxFetcher, parse, serialize};
use std::collections::BTreeMap;

const CACHE: &[u8] = include_bytes!("fixtures/transactions.json");
const SINGLE: &str = "452c629d67e41baec3ac6f04fe744b4b9617f8f859c63b3002f8684e7a4fee03";

fn single_input(fetcher: &mut TxFetcher) -> Tx {
    fetcher
        .fetch(SINGLE.parse().unwrap(), false)
        .unwrap()
        .clone()
}

fn multi_input() -> Tx {
    let bytes = Vec::from_hex(include_str!("fixtures/multi-input.hex").trim()).unwrap();
    let tx = parse(&bytes).unwrap();
    assert_eq!(serialize(&tx), bytes);
    assert_eq!(
        tx.compute_txid().to_string(),
        "ee51510d7bbabe28052038d1deb10c03ec74f06a79e21913c6fcf48d56217c87"
    );
    tx
}

#[test]
fn transaction_fields() {
    let tx = single_input(&mut TxFetcher::load_cache(CACHE).unwrap());
    assert_eq!(tx.version.0, 1);
    assert_eq!(tx.lock_time.to_consensus_u32(), 410393);
    assert_eq!(tx.input.len(), 1);
    let input = &tx.input[0];
    assert_eq!(
        input.previous_output.txid.to_string(),
        "d1c789a9c60383bf715f3f6ad9d14b91fe55f3deb369fe5d9280cb1a01793f81"
    );
    assert_eq!(input.previous_output.vout, 0);
    assert_eq!(input.sequence.0, 0xfffffffe);
    assert_eq!(
        serialize(&input.script_sig).to_lower_hex_string(),
        concat!(
            "6b483045022100ed81ff192e75a3fd2304004dcadb746fa5e24c5031ccfcf21320b0277457c98f",
            "02207a986d955c6e0cb35d446a89d3f56100f4d7f67801c31967743a9c8e10615bed01",
            "210349fc4e631e3624a545de3f89f5d8684c7b8138bd94bdd531d2e213bf016b278a"
        )
    );
    assert_eq!(tx.output.len(), 2);
    for (out, amount, script) in [
        (
            &tx.output[0],
            32454049,
            "1976a914bc3b654dca7e56b04dca18f2566cdaf02e8d9ada88ac",
        ),
        (
            &tx.output[1],
            10011545,
            "1976a9141c4bc762dd5423e332166702cb75f40df79fea1288ac",
        ),
    ] {
        assert_eq!(out.value.to_sat(), amount);
        assert_eq!(serialize(&out.script_pubkey).to_lower_hex_string(), script);
    }
}

#[test]
fn ex5_5_multi_input() {
    let tx = multi_input();
    assert_eq!(tx.input.len(), 4);
    assert_eq!(tx.input[1].script_sig.instructions().count(), 2);
    assert_eq!(
        tx.output[0].script_pubkey.to_hex_string(),
        "76a914ab0c0b2e98b1ab6dbf67d4750b0a56244948a87988ac"
    );
    assert_eq!(tx.output[1].value.to_sat(), 40000000);
}

#[test]
fn fees_from_cached_previous_outputs() {
    let mut fetcher = TxFetcher::load_cache(CACHE).unwrap();
    let tx = single_input(&mut fetcher);
    assert_eq!(fetcher.fee(&tx).unwrap(), 40000);
    assert_eq!(fetcher.fee(&multi_input()).unwrap(), 140500);
}

#[test]
fn cache_preserves_witness_and_legacy_transactions() {
    let fetcher = TxFetcher::load_cache(CACHE).unwrap();
    let mut output = Vec::new();
    fetcher.dump_cache(&mut output).unwrap();
    let entries = |data: &[u8]| serde_json::from_slice::<BTreeMap<String, String>>(data).unwrap();
    assert_eq!(entries(CACHE), entries(&output));
}

#[test]
fn invalid_transactions_and_missing_outputs() {
    let mut fetcher = TxFetcher::load_cache(CACHE).unwrap();
    let mut tx = single_input(&mut fetcher);
    assert!(parse(&serialize(&tx)[..50]).is_err());
    assert!(TxFetcher::default().fee(&tx).is_err());
    tx.output[0].value = bitcoin::Amount::MAX_MONEY;
    assert!(fetcher.fee(&tx).is_err());
    tx.input[0].previous_output.vout = u32::MAX;
    assert!(
        fetcher
            .previous_output(tx.input[0].previous_output)
            .is_err()
    );
    let bad_id = std::str::from_utf8(CACHE)
        .unwrap()
        .replace(SINGLE, &"0".repeat(64));
    assert!(TxFetcher::load_cache(bad_id.as_bytes()).is_err());
}
