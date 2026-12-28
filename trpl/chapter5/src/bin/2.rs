#[derive(Debug)]
struct Color(i32, i32, i32);

#[derive(Debug)]
struct Point(i32, i32, i32);

fn process_color(c: Color) {
    println!("{c:#?}");
}

fn process_point(p: Point) {
    println!("{p:#?}");
}

fn main() {
    let c = Color(100, 255, 300);
    process_color(c);

    let p = Point(0, 100, -200);
    process_point(p);
}
