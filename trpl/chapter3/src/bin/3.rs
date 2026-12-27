fn main() {
    let tup = (1, false, "Hello");
    let (d, b, s) = tup;
    assert_eq!(d, 1);
    assert!(!b);
    assert_eq!(s, "Hello");
}
