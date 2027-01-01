#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let mut shapes = vec![
        Rectangle {
            width: 10,
            height: 10,
        },
        Rectangle {
            width: 10,
            height: 20,
        },
        Rectangle {
            width: 20,
            height: 10,
        },
        Rectangle {
            width: 11,
            height: 10,
        },
        Rectangle {
            width: 11,
            height: 19,
        },
    ];

    println!("Sorting in non-decreasing order by width...");
    shapes.sort_by_key(|r| r.width);
    println!("{shapes:?}");

    println!("Sorting in non-decreasing order by height...");
    shapes.sort_by_key(|r| r.height);
    println!("{shapes:?}");
}