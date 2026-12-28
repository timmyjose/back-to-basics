#[derive(Debug)]
struct NonCopy {
    data1: String,
    data2: i32,
}

#[derive(Debug)]
struct FullCopy {
    data: i32,
}

fn main() {
    let nc1 = NonCopy {
        data1: String::from("one"),
        data2: 1,
    };

    println!("nc1 = {nc1:#?}");

    let nc2 = NonCopy { ..nc1 };
    println!("nc2 = {nc2:#?}");

    // this will not work since `nc1` has been consumed (partial move)
    //println!("n1 again = {nc1:#?}");

    let fc1 = FullCopy { data: 10 };
    println!("fc1 = {fc1:#?}");

    let fc2 = FullCopy { ..fc1 };
    println!("fc2 = {fc2:#?}");

    // this is fine since there was no partial move, only copy
    println!("fc1 again = {fc1:#?}");

    // Important: this is still fine because the struct update used only the Copy fields, so there
    // was no partial move

    let nc3 = NonCopy {
        data1: String::from("Howdy"),
        data2: 100,
    };
    println!("nc3 = {nc3:3?}");
    let nc4 = NonCopy {
        data1: String::from("nc4"),
        ..nc3
    };
    println!("nc4 = {nc4:#?}");
    println!("nc3 = {nc3:#?}");
}
