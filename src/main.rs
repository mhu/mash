use std::env;
use std::io::Write;
use std::{io, process::Command};

#[derive(Debug)]
struct Instruction<'a> {
    command: Option<&'a str>,
    arguments: Option<Vec<&'a str>>,
}

fn main() {
    loop {
        let cwd = env::current_dir().expect("Cannot read current directory");
        print!("{} > ", cwd.display());
        io::stdout().flush().expect("Failed to flush stdout");

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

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
                                    println!("Failed to change directory");
                                }
                            }
                        }
                    }
                    None => println!("No directory specified"),
                },
                "exit" => break,
                _ => {
                    let child = Command::new(command)
                        .args(instruction.arguments.unwrap_or_default())
                        .spawn();

                    match child {
                        Ok(mut c) => {
                            c.wait().unwrap();
                        }
                        Err(_) => {
                            eprintln!("Command not found: {}", command);
                        }
                    };
                }
            }
        }
    }
}
