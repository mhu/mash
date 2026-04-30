use std::env;
use std::io::Write;
use std::path::PathBuf;
use std::{io, process::Command};

#[derive(Debug)]
struct Instruction<'a> {
    command: Option<&'a str>,
    arguments: Option<Vec<&'a str>>,
}

fn main() {
    loop {
        let cwd = match env::current_dir() {
            Ok(path) => path,
            Err(e) => {
                eprintln!("Mash: Error retrieving current directory: {}", e);

                let fallback = PathBuf::from("/");
                if let Err(e) = env::set_current_dir(&fallback) {
                    eprintln!("Mash: Cannot access root: {}", e);
                    std::process::exit(1);
                };
                fallback
            }
        };

        print!("{} > ", cwd.display());
        if let Err(e) = io::stdout().flush() {
            match e.kind() {
                io::ErrorKind::BrokenPipe => std::process::exit(0),
                _ => eprintln!("Mash: Output buffer error: {}", e),
            }
        }

        let mut input = String::new();

        if let Err(e) = io::stdin().read_line(&mut input) {
            eprintln!("Mash: Failed to read input: {}", e);
            continue;
        }

        let mut parts = input.trim().split_whitespace();

        let cmd = parts.next();
        let args: Vec<&str> = parts.collect();
        let arguments = if args.is_empty() { None } else { Some(args) };

        let instruction = Instruction {
            command: cmd,
            arguments: arguments,
        };

        if let Some(command) = instruction.command {
            match command {
                "cd" => match instruction.arguments {
                    Some(args) => {
                        if let Some(dir) = args.first() {
                            match env::set_current_dir(dir) {
                                Ok(_) => continue,
                                Err(_) => {
                                    println!("Mash: Failed to change directory");
                                }
                            }
                        }
                    }
                    None => println!("Mash: No directory specified"),
                },
                "exit" => break,
                _ => {
                    let child = Command::new(command)
                        .args(instruction.arguments.unwrap_or_default())
                        .spawn();

                    match child {
                        Ok(mut c) => {
                            if let Ok(status) = c.wait() {
                                if let Some(code) = status.code() {
                                    if code != 0 {
                                        println!("\n[Command exited with status {}]", code);
                                    }
                                }
                            }
                        }
                        Err(_) => {
                            eprintln!("Mash: Command not found: {}", command);
                        }
                    };
                }
            }
        }
    }
}
