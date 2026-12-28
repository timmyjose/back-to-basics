fn main() {
    let mut s = String::from("Hello");
    change(&mut s);
    assert_eq!(s, "Hello!!!");
}

fn change(s: &mut String) {
    s.push_str("!!!");
}
