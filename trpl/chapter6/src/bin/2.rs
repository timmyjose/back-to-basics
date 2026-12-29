#![allow(dead_code)]

#[derive(Debug)]
enum IpAddr {
    V4(String),
    V6(String),
}

fn main() {
    let ip1 = IpAddr::V4(String::from("127.0.0.1"));
    println!("{ip1:#?}");

    let ip2 = IpAddr::V6(String::from("::1"));
    println!("{ip2:#?}");
}
