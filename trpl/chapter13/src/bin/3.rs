fn main() {
    let closure0 = |x| x + 1;
    let closure1 = |x| x + 1;
    let closure2 = |x: i32| x + 1;
    let closure3 = |x: i32| -> i32 { x + 1 };

    assert_eq!(closure0(10), closure1(10));
    assert_eq!(closure0(10), closure2(10));
    assert_eq!(closure0(10), closure3(10));
}
