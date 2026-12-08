use core::error;
use std::{
    env::{self, current_dir}, error::Error, fs, io::{self, Write}, os, path::{self, Path, PathBuf},
};

use clearscreen::clear;

pub fn repl() {
    let stdin = io::stdin();
    loop {
        print!("🦀 ");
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
                        let result = match cmd_vec.get(1) {
                            Some(arg) => ls(&expand_tilde(arg), &mut io::stdout()),
                            None => current_dir().and_then(|dir| ls(&dir, &mut io::stdout())),
                        };
                        if let Err(e) = result {
                            eprintln!("{e}");
                        };
                    }
                    "echo" => echo(cmd_vec[1..].join(" ").as_str()),
                    "clear" => {
                        if let Err(e) = clear_screen() {
                            eprintln!("{e}");
                        };
                    },
                    "cd" => {
                        let target = cmd_vec.get(1).copied().unwrap_or("~");
                        if let Err(e) = cd(&expand_tilde(target)) {
                            eprintln!("cd: {target}: {e}");
                        }
                    },
                    "cat" => {
                        if cmd_vec.len() < 2 {
                            eprintln!("cat: missing file operand");
                        }
                        for arg in &cmd_vec[1..] {
                            if let Err(e) = cat(&expand_tilde(arg), &mut io::stdout()) {
                                eprintln!("cat: {arg}: {e}");
                            }
                        }
                    }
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

fn ls(path: &Path, out: &mut impl Write) -> io::Result<()> {
    for entry in fs::read_dir(path)? {
        writeln!(out, "{}", entry?.file_name().display())?;
    }
    Ok(())
}

fn expand_tilde(arg: &str) -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        if arg == "~" {
            return PathBuf::from(home);
        }
        if let Some(rest) = arg.strip_prefix("~/") {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(arg)
}

fn echo(content: &str) {
    println!("{}", content);
}

fn clear_screen() -> Result<(), clearscreen::Error> {
    clear()
}


fn cd(path: &Path) -> io::Result<()> {
    env::set_current_dir(&path)}

fn cat(path: &Path, out: &mut impl Write) -> io::Result<()> {
    let bytes = fs::read(path)?;
    out.write_all(&bytes);
    Ok(())
}




#[cfg(test)]
mod tests {
    use std::path::Path;

use super::*;

    #[test]
    fn ls_lists_files_in_dir() {
        let dir = std::env::temp_dir().join("goob_shell_ls_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("a.txt"), "").unwrap();
        fs::write(dir.join("b.txt"), "").unwrap();

        let mut buf = Vec::new();
        ls(&dir, &mut buf).unwrap();

        let ouput = String::from_utf8(buf).unwrap();
        let mut names: Vec<&str> = ouput.lines().collect();
        names.sort();
        assert_eq!(names, ["a.txt", "b.txt"]);

        fs::remove_dir_all(&dir).unwrap();
    }
    
    #[test]
    fn ls_errors_on_missing_dir() {
        let mut buf = Vec::new();
        let result = ls(Path::new("/definetely/not/a/real/dir"), &mut buf);
        assert!(result.is_err());
    }

    #[test]
    fn cat_prints_file_contents() {
        let file = std::env::temp_dir().join("goob_shell_ls_test.txt");
        fs::write(&file, "hello\nworld\n").unwrap();

        let mut buf = Vec::new();
        cat(&file, &mut buf).unwrap();

        assert_eq!(String::from_utf8(buf).unwrap(), "hello\nworld\n");
        fs::remove_file(&file).unwrap();
    }

    #[test]
    fn cat_errors_on_missing_file() {
        let mut buf = Vec::new();
        assert!(cat(Path::new("/definite/not/a/file"), &mut buf).is_err());
    }
}



