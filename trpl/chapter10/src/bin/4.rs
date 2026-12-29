trait Geometry {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;

    fn constant_value(&self) -> i32 {
        42
    }
}

#[derive(Debug)]
struct Circle {
    radius: f64,
}

impl Circle {
    pub fn new(radius: f64) -> Self {
        Self { radius }
    }
}

impl Geometry for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius.powi(2)
    }

    fn perimeter(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.radius
    }
}

#[derive(Debug)]
struct Rectangle {
    length: u32,
    breadth: u32,
}

impl Rectangle {
    pub fn new(length: u32, breadth: u32) -> Self {
        Self { length, breadth }
    }
}

impl Geometry for Rectangle {
    fn area(&self) -> f64 {
        (self.length * self.breadth) as f64
    }

    fn perimeter(&self) -> f64 {
        2.0 * (self.length + self.breadth) as f64
    }
}

fn handle_geo1(_geo: &impl Geometry) {}
fn handle_geo2<T: Geometry>(_geo: &T) {}

fn create_geometry() -> impl Geometry {
    Circle::new(1.0)
}

fn main() {
    let c = Circle::new(10.0);
    println!(
        "Area of circle = {:.3}, perimeter = {:.3}",
        c.area(),
        Geometry::perimeter(&c)
    );

    let r = Rectangle::new(10, 20);
    println!(
        "Area of rectangle = {:.3}, perimeter = {:.3}",
        r.area(),
        r.perimeter()
    );

    assert_eq!(c.constant_value(), 42);
    assert_eq!(r.constant_value(), 42);

    handle_geo1(&c);
    handle_geo1(&r);
    //handle_geo1(&100);

    handle_geo2(&c);
    handle_geo2(&r);
    //handle_geo2(&100);

    let geo = create_geometry();
    println!("{}, {}", geo.area(), geo.perimeter());
}
