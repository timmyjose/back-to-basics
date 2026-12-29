use std::cmp::PartialOrd;
use std::default::Default;

fn max_value<T: Copy + PartialOrd + Default>(coll: &[T]) -> Option<T> {
    if coll.is_empty() {
        return None;
    }

    let mut mx = T::default();

    for e in coll.iter().skip(1) {
        if *e > mx {
            mx = *e;
        }
    }

    Some(mx)
}

fn main() {
    assert_eq!(max_value(&[1, 2, 3, 11, 5]), Some(11));
    assert_eq!(max_value(&vec![1.0, 2.0, 11.0, 3.0, 5.0]), Some(11.0));
    assert_eq!(
        max_value(&"Hello, World!".chars().collect::<Vec<char>>()),
        Some('r')
    );
}