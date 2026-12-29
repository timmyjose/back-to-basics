fn main() {
    let mut s = String::new();

    s.push_str("Hello, world");
    assert_eq!(s, "Hello, world");

    s.push('!');
    assert_eq!(s, "Hello, world!");

    for c in s.chars() {
        println!("{:#?}", c);
    }
}
