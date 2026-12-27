fn main() {
    let x = 1;
    assert_eq!(x, 1);

    {
        let x = x * 12;
        assert_eq!(x, 12);
    }

    assert_eq!(x, 1);
}
