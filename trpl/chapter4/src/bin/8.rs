fn main() {
    okay_demo();
    not_okay_demo();
}

fn okay_demo() {
    let mut s = String::from("hello");

    let r1 = &s;
    let r2 = &s;
    assert_eq!(r1, "hello");
    assert_eq!(r2, "hello");

    let r3 = &mut s;
    r3.push_str("!!!");
    assert_eq!(r3, "hello!!!");
}

fn not_okay_demo() {
    let mut s = String::from("world");

    let r1 = &s;
    let r2 = &s;
    let r3 = &mut s;

    println!("{r1}");
    println!("{r2}");
    println!("{r3}");
}
