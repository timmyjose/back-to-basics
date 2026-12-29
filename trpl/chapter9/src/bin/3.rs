use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let handle = match File::open("foo.txt") {
        Ok(handle) => handle,
        Err(err) => match err.kind() {
            ErrorKind::NotFound => match File::create("foo.txt") {
                Ok(handle) => handle,
                Err(err) => panic!("Problem creating non-existent file: {err:?}"),
            },
            _ => panic!("{err}"),
        },
    };

    println!("{handle:#?}");
}
