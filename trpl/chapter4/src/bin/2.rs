fn main() {
    let s1 = String::from("Hello");
    let s2 = s1;

    assert_eq!(s2, "Hello");
    //assert_eq!(s1, "Hello");
}
