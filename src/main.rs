use std::env;
use std::io::Write;
use std::path::PathBuf;
use std::{io, process::Command};

#[derive(Debug)]
struct Instruction {
    command: String,
    arguments: Option<Vec<String>>,
}

enum ExecutionStatus {
    Success,
    Exit,
}

fn main() {
    loop {
        print_cwd_prompt();

        match get_user_input() {
            Ok(success) => match success {
                Some(instruction) => match execute_instruction(instruction) {
                    Ok(status) => match status {
                        ExecutionStatus::Success => continue,
                        ExecutionStatus::Exit => std::process::exit(0),
                    },
                    Err(e) => eprintln!("Mash: {}", e),
                },
                None => continue,
            },
            Err(e) => {
                eprintln!("Mash: Failed to read input: {}", e);
                continue;
            }
        }
    }
}

fn execute_instruction(instruction: Instruction) -> Result<ExecutionStatus, String> {
    match instruction.command.as_str() {
        "cd" => match instruction.arguments {
            Some(args) => {
                if let Some(dir) = args.first() {
                    match env::set_current_dir(dir) {
                        Ok(_) => Ok(ExecutionStatus::Success),
                        Err(_) => Err(String::from("Failed to change directory")),
                    }
                } else {
                    Err(String::from(""))
                }
            }
            None => Err(String::from("No directory specified")),
        },
        "exit" => Ok(ExecutionStatus::Exit),
        _ => {
            let child = Command::new(instruction.command)
                .args(instruction.arguments.unwrap_or_default())
                .spawn();

            match child {
                Ok(mut c) => {
                    if let Ok(status) = c.wait() {
                        if let Some(code) = status.code() {
                            if code != 0 {
                                println!("Mash: Command exited with status {}", code);
                            }
                        }
                        Ok(ExecutionStatus::Success)
                    } else {
                        Err(String::from("Error while waiting for process to finish"))
                    }
                }
                Err(_) => Err(String::from("Command not found")),
            }
        }
    }
}

fn print_cwd_prompt() {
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

    flush_stdout();
}

fn flush_stdout() {
    if let Err(e) = io::stdout().flush() {
        match e.kind() {
            io::ErrorKind::BrokenPipe => std::process::exit(0),
            _ => eprintln!("Mash: Output buffer error: {}", e),
        }
    }
}

fn get_user_input() -> Result<Option<Instruction>, String> {
    let mut input = String::new();

    if let Err(_) = io::stdin().read_line(&mut input) {
        return Err(String::from("Failed to read input"));
    }

    let mut parts = input.trim().split_whitespace();

    match parts.next() {
        Some(cmd) => {
            let args: Vec<String> = parts.map(|v| v.to_string()).collect();
            let arguments = if args.is_empty() { None } else { Some(args) };

            Ok(Some(Instruction {
                command: cmd.to_owned(),
                arguments: arguments,
            }))
        }
        None => Ok(None),
    }
}
