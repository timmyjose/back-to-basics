fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();

    assert_eq!(s1, "hello");
    assert_eq!(s2, "hello");
}
