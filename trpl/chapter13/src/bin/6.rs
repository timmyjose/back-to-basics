use std::{thread, time::Duration};

fn main() {
    immutable_capture_demo();
    mutable_capture_demo();
    move_demo();
}

fn move_demo() {
    let mut v = vec![1, 2, 3, 4, 5];
    println!("Before move closure, v = {v:#?}");
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(2));
        v.push(10);
        println!("v inside the closure = {v:#?}");
    })
    .join()
    .expect("error while joining thread");
}

fn mutable_capture_demo() {
    let mut v = vec![1, 2, 3];
    let mut mutably_borrows = || {
        v.push(4);
        v.push(5);
    };

    //println!("Before mutably_borrows, v = {v:#?}");
    mutably_borrows();
    println!("After mutably_borrows, v = {v:#?}");
}

fn immutable_capture_demo() {
    let v = vec![1, 2, 3, 4, 5];
    let only_borrows = || println!("v is {v:#?}");
    only_borrows();
    println!("After only_borrows, v = {v:#?}");
}
