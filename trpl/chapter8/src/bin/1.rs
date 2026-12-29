fn main() {
    let mut v = Vec::new();

    for n in [1, 2, 3, 4, 5] {
        v.push(n);
    }

    println!("{:#?}", v);

    for e in &mut v {
        *e += 100;
    }

    println!("{:#?}", v);
}