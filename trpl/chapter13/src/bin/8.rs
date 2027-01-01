//trait Iterator {
//    type Item;
//
//    fn next(&mut self) -> Option<Self::Item>;
//}

fn main() {}

#[derive(Debug, PartialEq)]
struct Shoe {
    size: u32,
    style: String,
}

fn shoes_in_size(shoes: &[Shoe], size: u32) -> Vec<&Shoe> {
    shoes.iter().filter(|s| s.size == size).collect::<Vec<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iter() {
        let v = vec![1, 2, 3, 4, 5];

        let iter = v.iter();
        for val in iter {
            println!("{val}");
        }
    }

    #[test]
    fn test_iter_explicit() {
        let v = vec![1, 2, 3, 4, 5];
        let mut iter = v.iter();

        assert_eq!(iter.next(), Some(&1));
        assert_eq!(iter.next(), Some(&2));
        assert_eq!(iter.next(), Some(&3));
        assert_eq!(iter.next(), Some(&4));
        assert_eq!(iter.next(), Some(&5));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn test_consume_iter() {
        let v = vec![1, 2, 3, 4, 5];
        let iter = v.iter();
        let total = iter.sum::<i32>();
        assert_eq!(total, 15);
    }

    #[test]
    fn test_iter_adaptor() {
        let v = vec![1, 2, 3, 4, 5];
        let v2 = v.iter().map(|x| x * 10).collect::<Vec<_>>();
        assert_eq!(v2, vec![10, 20, 30, 40, 50]);
    }

    #[test]
    fn test_filter() {
        let shoes = vec![
            Shoe {
                size: 10,
                style: String::from("sneaker"),
            },
            Shoe {
                size: 13,
                style: String::from("sandal"),
            },
            Shoe {
                size: 10,
                style: String::from("boot"),
            },
        ];

        assert_eq!(
            shoes_in_size(&shoes, 10),
            vec![
                &Shoe {
                    size: 10,
                    style: String::from("sneaker")
                },
                &Shoe {
                    size: 10,
                    style: String::from("boot")
                }
            ]
        );

        assert_eq!(
            shoes_in_size(&shoes, 13),
            vec![&Shoe {
                size: 13,
                style: String::from("sandal")
            }]
        );
    }
}
