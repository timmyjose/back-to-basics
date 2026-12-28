#[derive(Debug)]
struct AlwaysEqual;

impl<T> PartialEq<T> for AlwaysEqual {
    fn eq(&self, _other: &T) -> bool {
        true
    }
}

#[derive(Debug)]
struct Foo;

fn main() {
    let equal = AlwaysEqual;

    assert_eq!(equal, 1);
    assert_eq!(equal, false);
    assert_eq!(equal, "hello");
    assert_eq!(equal, 1.2348);
    assert_eq!(equal, Foo);
}
