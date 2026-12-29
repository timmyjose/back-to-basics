struct Point<T, U> {
    x: T,
    y: U,
}

impl<T, U> Point<T, U> {
    fn mixup<V, W>(self, other: Point<V, W>) -> Point<T, W> {
        Point {
            x: self.x,
            y: other.y,
        }
    }

    fn x(&self) -> &T {
        &self.x
    }

    fn y(&self) -> &U {
        &self.y
    }
}

fn main() {
    let p1 = Point { x: 100, y: true };
    let p2 = Point {
        x: false,
        y: "hello",
    };
    let p3 = p1.mixup(p2);
    assert_eq!(p3.x(), &100);
    assert_eq!(p3.y(), &"hello");
}
