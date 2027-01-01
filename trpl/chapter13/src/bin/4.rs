fn main() {
    let mut counter = make_counter();

    assert_eq!(counter(), 1);
    assert_eq!(counter(), 2);
    assert_eq!(counter(), 3);
    assert_eq!(counter(), 4);
    assert_eq!(counter(), 5);

    counter = make_counter();
    assert_eq!(counter(), 1);
    assert_eq!(counter(), 2);
    assert_eq!(counter(), 3);
    assert_eq!(counter(), 4);
    assert_eq!(counter(), 5);
}

fn make_counter() -> impl FnMut() -> i32 {
    let mut num = 0;

    move || {
        num += 1;
        println!("{num}");
        num
    }
}
