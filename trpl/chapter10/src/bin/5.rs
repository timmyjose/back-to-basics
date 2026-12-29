fn main() {
    let r;

    {
        let x = 5;
        r = &x;
    }

    assert_eq!(*r, 5);
}
