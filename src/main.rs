use std::env;

fn echo(args: &Vec<String>){
    if args.len() != 3{
        println!("To use echo use command:");
        println!("./rustTools <echo> <value>");
        return
    }
    
    println!("{}", args[2]);
}

fn main(){
    let args: Vec<String> = env::args().collect();

    if args.len() == 1{
        println!("Use command:");
        println!("./rustTools <tool>");
        return
    }

    match args[1].as_str() {
       "echo" => echo(&args),
       _ => println!("Wrong Tool!"),
    }
}