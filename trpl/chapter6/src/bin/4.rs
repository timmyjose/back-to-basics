#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        match self {
            Message::Quit => println!("Ciao!"),
            Message::Move { x, y } => println!("Moving to position ({x}, {y})"),
            Message::Write(msg) => println!("{msg}"),
            Message::ChangeColor(r, g, b) => println!("Changed colour to ({r}, {g}, {b})"),
        }
    }
}

fn main() {
    let mut message = Message::Write(String::from("Hola!"));
    message.call();

    message = Message::ChangeColor(255, 0, 255);
    message.call();

    message = Message::Move { x: -100, y: 300 };
    message.call();

    message = Message::Quit;
    message.call();
}
