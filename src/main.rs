use std::{
    io::{self, Write},
    process::Command,
};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let input = input.trim();

        let parts: Vec<&str> = input.split_ascii_whitespace().collect();

        if parts.is_empty() {
            continue;
        }

        let command = parts[0];
        let args = &parts[1..];

        match command {
            "exit" => break,
            "cd" => {
                let dir = args.get(0).unwrap_or(&"/");

                if let Err(e) = std::env::set_current_dir(dir) {
                    println!("{}", e);
                }
            }
            _ => match Command::new(command).args(args).spawn() {
                Ok(mut child) => {
                    child.wait().unwrap();
                }
                Err(e) => eprintln!("{}", e),
            },
        }
    }
}
