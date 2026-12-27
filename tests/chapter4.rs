use bitcoin::NetworkKind;
use bitcoin::hex::FromHex;
use bitcoin::secp256k1::Secp256k1;
use programming_bitcoin::ecc::{PrivateKey, S256Point, Signature};
use programming_bitcoin::helper::*;

fn public_key(secret: u64) -> S256Point {
    let key: PrivateKey = format!("{secret:064x}").parse().unwrap();
    S256Point::from_secret_key(&Secp256k1::new(), &key)
}

#[test]
fn ex4_1_and_2_sec() {
    for secret in [
        5000,
        2018u64.pow(5),
        0xdeadbeef12345,
        5001,
        2019u64.pow(5),
        0xdeadbeef54321,
    ] {
        let point = public_key(secret);
        let sec = point.serialize_uncompressed();
        assert_eq!(sec[0], 4);
        assert_eq!(S256Point::from_slice(&sec).unwrap(), point);
        let compressed = point.serialize();
        assert_eq!(compressed[0], 2 + sec[64] % 2);
        assert_eq!(&compressed[1..], &sec[1..33]);
        assert_eq!(S256Point::from_slice(&compressed).unwrap(), point);
    }
}

#[test]
fn ex4_3_der() {
    let r = "37206a0610995c58074999cb9767b87af4c4978db68c06e8e6e81d282047a7c6";
    let s = "8ca63759c1157ebeaec0d03cecca119fc9a75bf8e6d0fa65c841c8e2738cdaec";
    let compact = Vec::from_hex(&format!("{r}{s}")).unwrap();
    let sig = Signature::from_compact(&compact).unwrap();
    let der = Vec::from_hex(&format!("30450220{r}022100{s}")).unwrap();
    assert_eq!(&sig.serialize_der()[..], der);
    assert_eq!(Signature::from_der(&der).unwrap(), sig);
}

#[test]
fn ex4_4_base58() {
    for (hex, expected) in [
        ("000001", "112"),
        (
            "7c076ff316692a3d7eb3c3bb0f8b1488cf72e1afcd929e29307032997a838a3d",
            "9MA8fRQrT4u8Zj8ZRd6MAiiyaxb2Y1CMpvVkHQu5hVM6",
        ),
        (
            "eff69ef2b1bd93a66ed5219add4fb51e11a840f404876325a1e8ffe0529a2c",
            "4fE3H2E6XMp4SsxtwinF7w9a34ooUrwWe4WsW1458Pd",
        ),
        (
            "c7207fee197d27c618aea621406f6bf5ef6fca38681d82b2f06fddbdce6feab6",
            "EQJsjkd6JaGwxrjEhfeqPenqHwrBmPQZjJGNSCHBkcF7",
        ),
    ] {
        assert_eq!(encode_base58(&Vec::from_hex(hex).unwrap()), expected);
    }
}

#[test]
fn ex4_5_addresses() {
    for (secret, expected) in [
        (5002, "mmTPbXQFxboEtNRkwfh6K51jvdtHLxGeMA"),
        (2020u64.pow(5), "muC5h84joNRi2Aiw1FzvS9RkPEXGwaoxGE"),
        (0x12345deadbeef, "mg2MoJnGVV7JKFEawp6zKrKL6gDsoXJJRA"),
    ] {
        assert_eq!(
            address(public_key(secret), false, NetworkKind::Test).to_string(),
            expected
        );
    }
    assert_eq!(
        address(public_key(1), true, NetworkKind::Main).to_string(),
        "1BgGZ9tcN4rm9KBzDn7KprQz87SZ26SAMH"
    );
}

#[test]
fn little_endian() {
    assert_eq!(1u32.to_le_bytes(), [1, 0, 0, 0]);
    for (n, hex) in [
        (10011545u64, "99c3980000000000"),
        (32454049, "a135ef0100000000"),
    ] {
        let bytes = <[u8; 8]>::from_hex(hex).unwrap();
        assert_eq!(n.to_le_bytes(), bytes);
        assert_eq!(u64::from_le_bytes(bytes), n);
    }
}

#[test]
fn compact_size_boundaries() {
    for (n, size) in [
        (252, 1),
        (253, 3),
        (65535, 3),
        (65536, 5),
        (u32::MAX as u64, 5),
        (1 << 32, 9),
        (u64::MAX, 9),
    ] {
        let mut bytes = encode_varint(n);
        assert_eq!(bytes.len(), size);
        bytes.push(42);
        let mut stream = bytes.as_slice();
        assert_eq!(read_varint(&mut stream).unwrap(), n);
        assert_eq!(stream, [42]);
    }
    assert!(read_varint(&mut &[0xfd, 1][..]).is_err());
    assert!(read_varint(&mut &[0xfd, 1, 0][..]).is_err());
}
