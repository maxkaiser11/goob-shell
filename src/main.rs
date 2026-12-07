use std::io::{Write, stdin};
use std::io;

fn main() {
    let stdin = io::stdin();
    println!("Goob Shell");
      loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut cmd = String::new();
         match stdin.read_line(&mut cmd) {
            Ok(0) => break,
            Ok(_) => {
                let cmd = cmd.trim();
                if cmd.is_empty() { continue; }
                if cmd == "exit" { break; }
                println!("you typed: {cmd}");
            }
            Err(e) => {
                eprintln!("read error: {e}");
                break;
            }
        }
    }
}
