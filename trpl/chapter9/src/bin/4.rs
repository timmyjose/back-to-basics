use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let handle = File::open("bar.txt").unwrap_or_else(|err| {
        if err.kind() == ErrorKind::NotFound {
            File::create("bar.txt").unwrap_or_else(|err| panic!("Problem creating file: {err:?}"))
        } else {
            panic!("Problem opening file: {err:?}")
        }
    });

    println!("{handle:#?}");
}
