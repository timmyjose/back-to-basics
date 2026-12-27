fn main() {
    let tup = (1, false, "Hello");
    assert_eq!(tup.0, 1);
    assert!(!tup.1);
    assert_eq!(tup.2, "Hello");
}
