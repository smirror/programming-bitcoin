use bitcoin::hex::FromHex;
use bitcoin::opcodes::all::*;
use bitcoin::script::{Builder, PushBytesBuf};
use bitcoin::{Sequence, absolute};
use programming_bitcoin::script::{
    LockContext, ScriptBuf, evaluate, evaluate_with_context, parse, serialize,
};

fn script(hex: &str) -> ScriptBuf {
    ScriptBuf::from_bytes(Vec::from_hex(hex).unwrap())
}

#[test]
fn parse_and_serialize_script_sig() {
    let sig = "304402207899531a52d59a6de200179928ca900254a36b8dff8bb75f5f5d71b1cdc26125022008b422690b8461cb52c3cc30330b23d574351872b7c361e9aae3649071c1a71601";
    let sec = "035d5c93d9ac96881f19ba1f686f15f009ded7c62efe85a872e6a19b43c15a2937";
    let bytes = Vec::from_hex(&format!("6a47{sig}21{sec}")).unwrap();
    let parsed = parse(&bytes).unwrap();
    let mut instructions = parsed.instructions();
    for expected in [sig, sec] {
        let data = instructions.next().unwrap().unwrap().push_bytes().unwrap();
        assert_eq!(data.as_bytes(), Vec::from_hex(expected).unwrap());
    }
    assert!(instructions.next().is_none());
    assert_eq!(serialize(&parsed), bytes);
}

#[test]
fn pushdata_boundaries_and_truncation() {
    for len in [75, 76, 255, 256, 520, 521] {
        let bytes = PushBytesBuf::try_from(vec![1; len]).unwrap();
        let sig = Builder::new().push_slice(bytes).into_script();
        assert_eq!(parse(&serialize(&sig)).unwrap(), sig);
        assert_eq!(evaluate(&sig, &script(""), [0; 32]), len <= 520);
    }
    assert!(parse(&[2, 0x4c, 1]).is_err());
    assert!(parse(&[2, 0x51]).is_err());
}

#[test]
fn ex6_3_arithmetic() {
    // OP_DUP OP_DUP OP_MUL OP_ADD OP_6 OP_EQUAL
    let pubkey = script("767695935687");
    assert!(evaluate(&script("52"), &pubkey, [0; 32]));
    assert!(!evaluate(&script("53"), &pubkey, [0; 32]));
}

#[test]
fn op_hash160() {
    let sig = Builder::new().push_slice(b"hello world").into_script();
    let pubkey = script("a914d7d5ee7824ff93f94c3055af9382c86c68b5ca9287");
    assert!(evaluate(&sig, &pubkey, [0; 32]));
}

#[test]
fn sha1_known_digest() {
    let sig = Builder::new().push_slice(b"abc").into_script();
    let pubkey = script("a714a9993e364706816aba3e25717850c26c9cd0d89d87");
    assert!(evaluate(&sig, &pubkey, [0; 32]));
}

#[test]
fn stack_manipulation() {
    // Start with [1, 2, 3]. Compare the whole resulting stack, top first.
    for (op, expected) in [
        (OP_2DUP, &[3, 2, 3, 2, 1][..]),
        (OP_SWAP, &[2, 3, 1]),
        (OP_TUCK, &[3, 2, 3, 1]),
        (OP_ROT, &[1, 3, 2]),
        (OP_OVER, &[2, 3, 2, 1]),
        (OP_NIP, &[3, 1]),
    ] {
        let mut builder = Builder::new().push_opcode(op);
        for &n in expected {
            builder = builder.push_int(n).push_opcode(OP_EQUALVERIFY);
        }
        let pubkey = builder
            .push_opcode(OP_DEPTH)
            .push_opcode(OP_NOT)
            .into_script();
        assert!(evaluate(&script("515253"), &pubkey, [0; 32]), "{op}");
    }
}

#[test]
fn op_checksig() {
    let digest =
        <[u8; 32]>::from_hex("7c076ff316692a3d7eb3c3bb0f8b1488cf72e1afcd929e29307032997a838a3d")
            .unwrap();
    let sig = script(concat!(
        "483045022000eff69ef2b1bd93a66ed5219add4fb51e11a840f404876325a1e8ffe0529a2c",
        "022100c7207fee197d27c618aea621406f6bf5ef6fca38681d82b2f06fddbdce6feab601"
    ));
    let pubkey = script(concat!(
        "4104",
        "887387e452b8eacc4acfde10d9aaf7f6d9a0f975aabb10d006e4da568744d06c",
        "61de6d95231cd89026e286df3b6ae4a894a3378e393e93a0f45b666329a0ae34ac"
    ));
    assert!(evaluate(&sig, &pubkey, digest));
    assert!(!evaluate(&sig, &pubkey, [0; 32]));
    assert!(!evaluate(&script("00"), &pubkey, digest));
}

#[test]
fn p2pkh_from_chapter5() {
    use bitcoin::{EcdsaSighashType, hashes::Hash, sighash::SighashCache};
    use programming_bitcoin::tx::{TxFetcher, parse};

    let raw = Vec::from_hex(include_str!("fixtures/multi-input.hex").trim()).unwrap();
    let tx = parse(&raw).unwrap();
    let mut cache =
        TxFetcher::load_cache(&include_bytes!("fixtures/transactions.json")[..]).unwrap();
    let hashes = SighashCache::new(&tx);
    for (i, input) in tx.input.iter().enumerate() {
        let prev = cache.previous_output(input.previous_output).unwrap();
        let digest = hashes
            .legacy_signature_hash(i, &prev.script_pubkey, EcdsaSighashType::All.to_u32())
            .unwrap();
        assert!(evaluate(
            &input.script_sig,
            &prev.script_pubkey,
            digest.to_byte_array()
        ));
        assert!(!evaluate(&input.script_sig, &prev.script_pubkey, [0; 32]));
    }
}

#[test]
fn branches_and_altstack() {
    // IF 2 TOALTSTACK FROMALTSTACK ELSE IF RETURN ENDIF 3 ENDIF 2 EQUAL
    let pubkey = script("63526b6c67636a6853685287");
    assert!(evaluate(&script("51"), &pubkey, [0; 32]));
    assert!(!evaluate(&script("0000"), &pubkey, [0; 32]));
    assert!(evaluate(&script("00"), &script("6451670068"), [0; 32]));
}

#[test]
fn invalid_scripts_and_false_values() {
    for invalid in [
        "", "00", "0100", "0180", "51ff", "51ab", "76", "6a51", "516351", "5167", "4c", "514f79",
    ] {
        assert!(
            !evaluate(&script(""), &script(invalid), [0; 32]),
            "{invalid}"
        );
    }
}

#[test]
fn timelocks_require_context() {
    let context = LockContext {
        version: 2,
        lock_time: absolute::LockTime::from_consensus(500),
        sequence: Sequence(10),
    };
    for (op, limit) in [(OP_CLTV, 500), (OP_CSV, 10)] {
        let pubkey = Builder::new().push_opcode(op).into_script();
        let sig = Builder::new().push_int(limit).into_script();
        assert!(evaluate_with_context(&sig, &pubkey, [0; 32], Some(context)));
        assert!(!evaluate(&sig, &pubkey, [0; 32]));
        let later = Builder::new().push_int(limit + 1).into_script();
        assert!(!evaluate_with_context(
            &later,
            &pubkey,
            [0; 32],
            Some(context)
        ));
    }
}
