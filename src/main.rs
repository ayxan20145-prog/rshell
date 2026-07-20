use gethostname::gethostname;
use std::{
    env,
    io::{self, Write},
    path::Path,
    process::Command,
};

fn main() {
    let user = env::var("USER").unwrap_or("unknown".to_string());
    let gethostname = gethostname();
    let host = gethostname.to_string_lossy();

    loop {
        let current_dir = env::current_dir().unwrap();
        print!("[{}@{} {}]$ ", user, host, shorten_path(&current_dir));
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
fn shorten_path(path: &Path) -> String {
    let home = env::var("HOME").unwrap();

    let path = path.to_string_lossy();

    path.replace(&home, "~")
}
