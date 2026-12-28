#[derive(Debug)]
struct Rectangle {
    length: u32,
    breadth: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.length * self.breadth
    }
}

fn main() {
    let r1 = Rectangle {
        length: 10,
        breadth: 20,
    };
    assert_eq!(r1.area(), 200);
    assert_eq!(Rectangle::area(&r1), 200);
}
