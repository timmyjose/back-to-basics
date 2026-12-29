fn main() {
    let x = 5;
    let r = &x;
    assert_eq!(*r, 5);
}
