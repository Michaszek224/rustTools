use std::path::Path;
use std::{env, fs};
use colored::Colorize;

fn echo(args: &Vec<String>) {
    if args.len() != 3 {
        println!("To use echo use command:");
        println!("./rustTools echo <value>");
        return;
    }

    println!("{}", args[2]);
}

fn ls(args: &Vec<String>, path: &Path,depth: usize) {
    match args.len() {
        2 => {
            for file in fs::read_dir(path).unwrap() {
                let entry = file.unwrap();
                let entry_path = entry.path();
                if entry_path.is_dir(){
                    println!("{}", entry.file_name().to_string_lossy().red());
                }
                else{
                    println!("{}", entry.file_name().to_string_lossy());
                }
            }
        }
        3 => {
            if args[2] == "rec" {
                for file in fs::read_dir(path).unwrap() {
                    let entry = file.unwrap();
                    let entry_path = entry.path();
                    let space = " ".repeat(depth*2);
                    if entry_path.is_dir() {
                        println!("{}{}", space, entry.file_name().to_string_lossy().red());
                        ls(&args, &entry_path, depth+1);
                    }
                    else{
                        println!("{}{}", space, entry.file_name().to_string_lossy());
                    }
                }
            } else {
                println!("To use ls recursive comamnd:");
                println!("./rustTools ls rec");
            }
        }
        _ => {
            println!("To use ls comamnd:");
            println!("./rustTools ls <optional command>");
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!("Use command:");
        println!("./rustTools <tool>");
        return;
    }

    match args[1].as_str() {
        "echo" => echo(&args),
        "ls" => ls(&args, Path::new("."), 0),
        _ => println!("Wrong Tool!"),
    }
}
