use num_rational::Rational64;
use programming_bitcoin::ecc::Point;

fn point(x: i64, y: i64) -> Option<Point<Rational64>> {
    Point::new(x.into(), y.into(), 5.into(), 7.into())
}

#[test]
fn ex2_1_curve_membership() {
    assert!(point(2, 4).is_none());
    assert!(point(-1, -1).is_some());
    assert!(point(18, 77).is_some());
    assert!(point(5, 7).is_none());
}

#[test]
fn ex2_4_addition() {
    let p = point(2, 5).unwrap();
    assert_eq!(p + point(-1, -1).unwrap(), point(3, -7).unwrap());
    let infinity = p + point(2, -5).unwrap();
    assert_eq!(infinity.coordinates(), None);
    assert_eq!(p + infinity, p);
    assert_eq!(infinity + p, p);
}

#[test]
fn ex2_6_doubling() {
    let p = point(-1, -1).unwrap();
    assert_eq!(p + p, point(18, 77).unwrap());

    let q = point(2, 5).unwrap();
    assert_eq!(
        (q + q).coordinates(),
        Some((Rational64::new(-111, 100), Rational64::new(287, 1000)))
    );
}
