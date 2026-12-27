fn main() {
    let a1 = [1, 2, 3, 4, 5];

    for e in a1 {
        println!("{e}");
    }

    let a2 = [1; 10];
    for e in a2 {
        println!("{e}");
    }
}
