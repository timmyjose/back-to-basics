use std::{thread, time::Duration};

fn main() {
    let expensive_closure = generate_closure(10);
    assert_eq!(expensive_closure(), 20);
}

fn generate_closure(num: u32) -> impl FnOnce() -> u32 {
    move || -> u32 {
        println!("Calculatng...");
        thread::sleep(Duration::from_secs(2));
        num * 2
    }
}
