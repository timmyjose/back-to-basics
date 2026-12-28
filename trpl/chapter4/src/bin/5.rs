fn main() {
    let s = String::from("hello");
    takes_ownership(s);
    //assert_eq!(s, "hello");

    let x = 5;
    makes_copy(x);
    assert_eq!(x, 5);
}

fn takes_ownership(s: String) {
    println!("{s}");
}

fn makes_copy(x: i32) {
    println!("{x}");
}
