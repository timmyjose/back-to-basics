use minigrep::{search, Config, Result};
use std::fs;

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<String>>();

    if args.len() < 2 {
        usage();
    }

    let config = Config::new(&args);

    run(config)?;

    Ok(())
}

fn run(config: Config) -> Result<()> {
    let contents = fs::read_to_string(&config.file_path)?;

    for line in search(&config.query, &contents) {
        println!("{line}");
    }

    Ok(())
}

fn usage() {
    println!("Usage: minigrep <needle> <haystack>");
    std::process::exit(0);
}
