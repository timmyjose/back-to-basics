fn main() {
    let s1 = "hello";
    assert_eq!(first_word(s1), "hello");

    let s2 = "hello world";
    assert_eq!(first_word(s2), "hello");

    let s3 = String::from("helloworld");
    assert_eq!(first_word(&s3), "helloworld");

    let s4 = String::from("hello");
    assert_eq!(first_word(&s4), "hello");

    let s5 = "";
    assert_eq!(first_word(s5), "");
}

fn first_word(s: &str) -> &str {
    for (idx, b) in s.bytes().enumerate() {
        if b == b' ' {
            return &s[..idx];
        }
    }
    s
}
