#[derive(Debug, Copy, Clone, PartialEq)]
enum ShirtColor {
    Red,
    Blue,
}

#[derive(Debug)]
struct Inventory {
    shirts: Vec<ShirtColor>,
}

impl Inventory {
    fn giveaway(&self, user_preference: Option<ShirtColor>) -> ShirtColor {
        user_preference.unwrap_or_else(|| self.most_stocked())
    }

    fn most_stocked(&self) -> ShirtColor {
        let mut num_red = 0;
        let mut num_blue = 0;

        for color in &self.shirts {
            match color {
                ShirtColor::Red => num_red += 1,
                ShirtColor::Blue => num_blue += 1,
            }
        }

        if num_red > num_blue {
            ShirtColor::Red
        } else {
            ShirtColor::Blue
        }
    }
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_store() -> Inventory {
        Inventory {
            shirts: vec![
                ShirtColor::Blue,
                ShirtColor::Blue,
                ShirtColor::Red,
                ShirtColor::Red,
                ShirtColor::Blue,
            ],
        }
    }

    #[test]
    fn test_most_stocked() {
        let store = get_store();
        assert_eq!(store.most_stocked(), ShirtColor::Blue);
    }

    #[test]
    fn test_giveaway_no_user_preference() {
        let store = get_store();
        assert_eq!(store.giveaway(None), ShirtColor::Blue);
    }

    #[test]
    fn test_giveaway_user_preference_matches() {
        let store = get_store();
        assert_eq!(store.giveaway(Some(ShirtColor::Blue)), ShirtColor::Blue);
    }

    #[test]
    fn test_giveaway_user_preference_not_matches() {
        let store = get_store();
        assert_eq!(store.giveaway(Some(ShirtColor::Red)), ShirtColor::Red);
    }
}
