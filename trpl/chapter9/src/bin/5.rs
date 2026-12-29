use std::{
    fs::File,
    io::{self, Read},
};

fn main() {
    match read_username("users.txt") {
        Ok(username) => println!("{username}"),
        Err(err) => eprintln!("Error: {err:?}"),
    }
}

fn read_username(file: &str) -> Result<String, io::Error> {
    let mut handle = match File::open(file) {
        Ok(handle) => handle,
        Err(err) => return Err(err),
    };

    let mut username = String::new();

    match handle.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(err) => return Err(err),
    }
}
