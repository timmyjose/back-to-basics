fn main() {
    let s1 = String::from("one");
    let s2 = "two";

    let res = longest(&s1, s2);
    assert_eq!(res, "one");
}

fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() >= s2.len() {
        s1
    } else {
        s2
    }
}
