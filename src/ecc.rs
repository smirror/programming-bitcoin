//! Chapters 1–3: small fields and curves for the exercises, libsecp256k1 for Bitcoin keys.
use crate::{inv_gcd, pow_mod};
use bitcoin::secp256k1::{Message, Secp256k1};
use std::ops;

pub use bitcoin::secp256k1::{PublicKey as S256Point, SecretKey as PrivateKey, ecdsa::Signature};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FieldElement {
    num: i64,
    prime: i64,
}

impl FieldElement {
    /// The small modulus bound keeps products in i64 and matches `pow_mod`.
    pub fn init(num: i64, prime: i64) -> Self {
        assert!((2..=i32::MAX as i64).contains(&prime));
        Self {
            num: num.rem_euclid(prime),
            prime,
        }
    }

    pub fn value(self) -> i64 {
        self.num
    }

    fn inverse(self) -> Self {
        let (gcd, inverse) = inv_gcd(self.num, self.prime);
        assert_eq!(gcd, 1, "element has no multiplicative inverse");
        Self::init(inverse, self.prime)
    }

    pub fn pow(self, exp: i64) -> Self {
        let base = if exp < 0 { self.inverse() } else { self };
        Self::init(
            pow_mod(base.num, exp.unsigned_abs(), self.prime as i32),
            self.prime,
        )
    }

    pub fn add(&self, other: &Self) -> Self {
        *self + *other
    }
    pub fn sub(&self, other: &Self) -> Self {
        *self - *other
    }
    pub fn mul(&self, other: &Self) -> Self {
        *self * *other
    }
}

impl ops::Add for FieldElement {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        assert_eq!(self.prime, rhs.prime, "different fields");
        Self::init(self.num + rhs.num, self.prime)
    }
}

impl ops::Sub for FieldElement {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        assert_eq!(self.prime, rhs.prime, "different fields");
        Self::init(self.num - rhs.num, self.prime)
    }
}

impl ops::Neg for FieldElement {
    type Output = Self;
    fn neg(self) -> Self {
        Self::init(-self.num, self.prime)
    }
}

impl ops::Mul for FieldElement {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        assert_eq!(self.prime, rhs.prime, "different fields");
        Self::init(self.num * rhs.num, self.prime)
    }
}

impl ops::Div for FieldElement {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        self.mul(&rhs.inverse())
    }
}

/// A point on y² = x³ + ax + b. `None` represents the point at infinity.
/// Use coordinates with exact division (e.g. rationals or `FieldElement`), not integers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point<T> {
    xy: Option<(T, T)>,
    a: T,
    b: T,
}

impl<T: Copy + PartialEq + ops::Add<Output = T> + ops::Mul<Output = T>> Point<T> {
    pub fn new(x: T, y: T, a: T, b: T) -> Option<Self> {
        (y * y == x * x * x + a * x + b).then_some(Self {
            xy: Some((x, y)),
            a,
            b,
        })
    }

    pub fn infinity(a: T, b: T) -> Self {
        Self { xy: None, a, b }
    }
    pub fn coordinates(self) -> Option<(T, T)> {
        self.xy
    }
}

impl<T> ops::Add for Point<T>
where
    T: Copy
        + PartialEq
        + ops::Add<Output = T>
        + ops::Sub<Output = T>
        + ops::Neg<Output = T>
        + ops::Mul<Output = T>
        + ops::Div<Output = T>,
{
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        assert!(self.a == rhs.a && self.b == rhs.b, "different curves");
        let Some((x1, y1)) = self.xy else { return rhs };
        let Some((x2, y2)) = rhs.xy else { return self };
        let slope = if x1 != x2 {
            (y2 - y1) / (x2 - x1)
        } else if y1 == -y2 {
            return Self::infinity(self.a, self.b);
        } else {
            let square = x1 * x1;
            (square + square + square + self.a) / (y1 + y1)
        };
        let x = slope * slope - x1 - x2;
        let y = slope * (x1 - x) - y1;
        Self {
            xy: Some((x, y)),
            ..self
        }
    }
}

impl<T: Copy> ops::Mul<u64> for Point<T>
where
    Self: ops::Add<Output = Self>,
{
    type Output = Self;
    fn mul(mut self, mut coefficient: u64) -> Self {
        let mut result = Self { xy: None, ..self };
        while coefficient != 0 {
            if coefficient & 1 != 0 {
                result = result + self;
            }
            coefficient >>= 1;
            if coefficient != 0 {
                self = self + self;
            }
        }
        result
    }
}

/// Deterministic RFC 6979 signing with a low-S result.
pub fn sign(key: &PrivateKey, digest: [u8; 32]) -> Signature {
    Secp256k1::signing_only().sign_ecdsa(&Message::from_digest(digest), key)
}

pub fn verify(point: &S256Point, digest: [u8; 32], mut signature: Signature) -> bool {
    // The book's ECDSA examples also use high-S signatures.
    signature.normalize_s();
    Secp256k1::verification_only()
        .verify_ecdsa(&Message::from_digest(digest), &signature, point)
        .is_ok()
}
