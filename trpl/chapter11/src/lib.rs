///
/// # Examples
/// ````
/// assert_eq!(chapter11::add(1, 2), 3);
/// ````
pub fn add(x: i32, y: i32) -> i32 {
    x + y
}

#[cfg(test)]
mod tests {
    use super::add;

    #[test]
    fn add_works() {
        let x = 10;
        let y = 20;
        assert_eq!(add(x, y), 30);
    }
}
