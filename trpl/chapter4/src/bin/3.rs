fn main() {
    #[allow(unused_assignments)]
    let mut s = String::from("hello");
    s = String::from("world"); // "hello" is dropped here
    println!("ahoy {s}");
}
