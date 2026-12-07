use std::{
    env::current_dir,
    fs,
    io::{self, Write},
};

pub fn repl() {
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
                let cmd_vec: Vec<&str> = cmd.split_whitespace().collect();
                match cmd_vec[0] {
                    "exit" => {
                        break;
                    }
                    "pwd" => {
                        if let Err(e) = pwd() {
                            eprintln!("{e}")
                        }
                    }
                    "ls" => {
                        if let Err(e) = ls() {
                            eprintln!("{e}")
                        }
                    }
                    "echo" => echo(cmd_vec[1..].join(" ").as_str()),
                    _ => eprintln!("unknown command"),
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
    let paths = fs::read_dir(path)?;
    for path in paths {
        println!("{}", path?.file_name().display());
    }
    Ok(())
}

fn echo(content: &str) {
    println!("{}", content);
}
