use programming_bitcoin::ecc::FieldElement;

#[test]
fn ex1_1_equality() {
    let a = FieldElement::init(7, 13);
    assert_eq!(a, FieldElement::init(7, 13));
    assert_ne!(a, FieldElement::init(6, 13));
    assert_ne!(a, FieldElement::init(7, 19));
}

#[test]
fn ex1_2_add_subtract() {
    let f = |n| FieldElement::init(n, 57);
    assert_eq!(f(44) + f(33), f(20));
    assert_eq!(f(9) - f(29), f(37));
    assert_eq!(f(-20).value(), 37);
    assert_eq!(f(17) + f(42) + f(49), f(51));
    assert_eq!(f(52) - f(30) - f(38), f(41));
}

#[test]
fn ex1_3_multiply_and_pow() {
    let f = |n| FieldElement::init(n, 97);
    assert_eq!(f(95) * f(45) * f(31), f(23));
    assert_eq!(f(17) * f(13) * f(19) * f(44), f(68));
    assert_eq!(f(12).pow(7) * f(77).pow(49), f(63));
}

#[test]
fn ex1_5_multiplication_permutations() {
    for k in [1, 3, 7, 13, 18] {
        let mut products: Vec<_> = (0..19)
            .map(|i| FieldElement::init(i * k, 19).value())
            .collect();
        products.sort_unstable();
        assert!(products.into_iter().eq(0..19));
    }
}

#[test]
fn ex1_7_fermat() {
    for p in [7, 11, 17, 31] {
        for i in 1..p {
            assert_eq!(FieldElement::init(i, p).pow(p - 1).value(), 1);
        }
    }
}

#[test]
fn ex1_8_division_and_negative_exponents() {
    let f = |n| FieldElement::init(n, 31);
    assert_eq!(f(3) / f(24), f(4));
    assert_eq!(f(17).pow(-3), f(29));
    assert_eq!(f(4).pow(-4) * f(11), f(13));
}

#[test]
#[should_panic(expected = "no multiplicative inverse")]
fn zero_has_no_inverse() {
    FieldElement::init(0, 31).pow(-1);
}
