use perm2oct::perm_to_octal;
use std::env;
use std::process;

fn print_help() {
    println!("Usage: perm2oct <permission-string>");
    println!("Convert a 9-character permission string (e.g. rwxr-xr-x) to octal (e.g. 755).");
    println!("\nOptions:");
    println!("  -h, --help       Show this help message");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("perm2oct: missing file operand");
        println!("Try `perm2oct --help` for more");
        process::exit(1);
    } else if args[1] == "-h" || args[1] == "--help" {
        print_help();
        process::exit(0);
    }

    match perm_to_octal(&args[1]) {
        Ok(octal_string) => println!("{}", octal_string),
        Err(e) => {
            eprintln!("{}", e);
            process::exit(1);
        }
    }
}
