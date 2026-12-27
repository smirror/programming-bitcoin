use bitcoin::hex::FromHex;
use bitcoin::secp256k1::Secp256k1;
use programming_bitcoin::ecc::{
    sign, verify, FieldElement, Point, PrivateKey, S256Point, Signature,
};
use programming_bitcoin::helper::hash256;

fn point(x: i64, y: i64) -> Option<Point<FieldElement>> {
    let f = |n| FieldElement::init(n, 223);
    Point::new(f(x), f(y), f(0), f(7))
}

#[test]
fn ex3_1_curve_membership() {
    for (x, y) in [(192, 105), (17, 56), (1, 193)] {
        assert!(point(x, y).is_some());
    }
    for (x, y) in [(200, 119), (42, 99)] {
        assert!(point(x, y).is_none());
    }
}

#[test]
fn ex3_2_addition() {
    for ((x, y), (u, v), (a, b)) in [
        ((170, 142), (60, 139), (220, 181)),
        ((47, 71), (17, 56), (215, 68)),
        ((143, 98), (76, 66), (47, 71)),
    ] {
        assert_eq!(
            point(x, y).unwrap() + point(u, v).unwrap(),
            point(a, b).unwrap()
        );
    }
}

#[test]
fn ex3_4_scalar_multiplication() {
    for (k, x, y, a, b) in [
        (2, 192, 105, 49, 71),
        (2, 143, 98, 64, 168),
        (2, 47, 71, 36, 111),
        (4, 47, 71, 194, 51),
        (8, 47, 71, 116, 55),
    ] {
        assert_eq!(point(x, y).unwrap() * k, point(a, b).unwrap());
    }
    for (x, y, k) in [(47, 71, 21), (47, 71, 0), (6, 0, 2)] {
        assert_eq!((point(x, y).unwrap() * k).coordinates(), None);
    }
}

#[test]
fn ex3_5_order_seven() {
    let p = point(15, 86).unwrap();
    assert!((1..7).all(|k| (p * k).coordinates().is_some()));
    assert_eq!((p * 7).coordinates(), None);
}

#[test]
fn ex3_6_verify_book_signatures() {
    let p: S256Point = concat!(
        "04",
        "887387e452b8eacc4acfde10d9aaf7f6d9a0f975aabb10d006e4da568744d06c",
        "61de6d95231cd89026e286df3b6ae4a894a3378e393e93a0f45b666329a0ae34"
    )
    .parse()
    .unwrap();
    for (z, r, s) in [
        (
            "ec208baa0fc1c19f708a9ca96fdeff3ac3f230bb4a7ba4aede4942ad003c0f60",
            "ac8d1c87e51d0d441be8b3dd5b05c8795b48875dffe00b7ffcfac23010d3a395",
            "068342ceff8935ededd102dd876ffd6ba72d6a427a3edb13d26eb0781cb423c4",
        ),
        (
            "7c076ff316692a3d7eb3c3bb0f8b1488cf72e1afcd929e29307032997a838a3d",
            "00eff69ef2b1bd93a66ed5219add4fb51e11a840f404876325a1e8ffe0529a2c",
            "c7207fee197d27c618aea621406f6bf5ef6fca38681d82b2f06fddbdce6feab6",
        ),
    ] {
        let compact = Vec::from_hex(&format!("{r}{s}")).unwrap();
        let signature = Signature::from_compact(&compact).unwrap();
        assert!(verify(&p, <[u8; 32]>::from_hex(z).unwrap(), signature));
        assert!(!verify(&p, [0; 32], signature));
    }
}

#[test]
fn ex3_7_sign_and_verify() {
    let key: PrivateKey = format!("{:064x}", 12345).parse().unwrap();
    let point = S256Point::from_secret_key(&Secp256k1::new(), &key);
    let digest = hash256(b"Programming Bitcoin!");
    let sig = sign(&key, digest);
    assert_eq!(sig, sign(&key, digest));
    assert!(verify(&point, digest, sig));
    assert!(!verify(&point, hash256(b"Programming Bitcoin?"), sig));
}
