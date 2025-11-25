use std::{env, fs};
mod interpreter;

fn help() {
    println!(r#"rustfuck [FLAGS...][INPUT_FILE] SCRIPT [INPUT_FILE]

  -d --debug    run program in debug mode    
    "#);
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let source: String;
    let input: String;

    if args.len() > 1 {
        if args.len() > 2 {
            source = fs::read_to_string(args[2].clone())
                .expect(&format!("unable to read {}", args[2]));

            input = fs::read_to_string(args[1].clone())
            .expect(&format!("unable to read {}", args[1]));
        }
        else {
            input = String::from("");
            source = fs::read_to_string(args[1].clone())
            .expect(&format!("unable to read {}", args[1]));
        }

        interpreter::mainloop(&source, &input);
    }
    else {
        help();
    }
}