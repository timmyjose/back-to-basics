fn main() {
    let s = String::from("hello, world");
    let slen = calculate_length(&s);
    println!("{s} has length {slen}");
}

fn calculate_length(s: &str) -> usize {
    s.len()
}
