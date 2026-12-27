use std::{cmp::Ordering, io};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

fn read_num() -> Result<i32> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().parse::<i32>()?)
}

fn get_secret(low: i32, high: i32) -> i32 {
    rand::random_range(low..=high)
}

fn main() {
    let secret = get_secret(1, 100);

    println!("Welcome to the Guessing Game. Your goal is to guess the secret number (in the range 1-100 inclusive)");
    let mut num_guesses = 0;

    loop {
        let guess = match read_num() {
            Ok(guess) => guess,
            Err(err) => {
                eprintln!("Error: {err}. Try again...");
                continue;
            }
        };

        match guess.cmp(&secret) {
            Ordering::Less => {
                num_guesses += 1;
                println!("Too small! Try again...");
            }
            Ordering::Greater => {
                num_guesses += 1;
                println!("Too big! Try again...");
            }
            Ordering::Equal => {
                num_guesses += 1;
                println!("You win! You took {num_guesses} guesses");
                break;
            }
        }
    }
}
