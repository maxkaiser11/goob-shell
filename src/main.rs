use std::env::current_dir;
use std::io::{Write, stdin};
use std::path::PathBuf;
use std::{fs, io, os};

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
                if cmd.is_empty() {
                    continue;
                }
                if cmd == "exit" {
                    break;
                }
                // println!("you typed: {cmd}");
                if cmd == "pwd" {
                    pwd();
                }
                if cmd == "ls" {
                    ls();
                }
            }
            Err(e) => {
                eprintln!("read error: {e}");
                break;
            }
        }
    }
}

fn pwd() -> io::Result<()> {
    let path = current_dir()?;
    println!("{}", path.display());
    Ok(())
}

fn ls() -> io::Result<()> {
    let path = current_dir()?;
    let paths = fs::read_dir(path).unwrap();
    for path in paths {
        println!("{}", path.unwrap().file_name().display());
    }
    Ok(())
}
