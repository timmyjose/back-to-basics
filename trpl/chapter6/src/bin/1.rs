#[derive(Debug)]
enum IpAddrKind {
    V4,
    V6,
}

#[derive(Debug)]
struct IpAddr {
    kind: IpAddrKind,
    addr: String,
}

fn main() {
    let ip1 = IpAddr {
        kind: IpAddrKind::V4,
        addr: String::from("127.0.0.1"),
    };

    println!("{ip1:#?}");

    let ip2 = IpAddr {
        kind: IpAddrKind::V4,
        addr: String::from("::1"),
    };

    println!("{ip2:#?}");
}