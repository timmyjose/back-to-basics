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
    let mut handle = File::open(file)?;

    let mut username = String::new();
    handle.read_to_string(&mut username)?;
    Ok(username)
}
