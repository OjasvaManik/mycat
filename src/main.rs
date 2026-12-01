use std::env;
use std::fs::File;
use std::io::{self, Read, Write};

fn main() -> io::Result<()> {
    let file_location = env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Usage: mycat <file>"))?;

    let mut file = File::open(file_location)?;
    let mut stdout = io::stdout().lock();

    let mut buffer: [u8; 1024] = [0u8; 1024];
    loop {
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        stdout.write_all(&buffer[..bytes_read])?;
    }

    Ok(())
}
