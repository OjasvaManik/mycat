use std::env;
use std::fs::File;
use std::io::{self, Read};

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let file_location: String;

    if let Some(first) = args.get(1) {
        file_location = first.to_string();
    } else {
        eprintln!("File or Directory not found.");
        std::process::exit(1);
    }

    let mut file = File::open(file_location.trim())?;
    let mut contents = String::new();

    file.read_to_string(&mut contents)?;

    println!("{contents}");
    Ok(())
}
