use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::exit;

pub fn print_head(filename:String, head:usize) -> (){

    let mut total_lines = 0;
    
    let file = match File::open(filename) {
        Ok(file) => file,
        Err(why) => {
            eprintln!("Couldn't open file: {}", why);
            exit(1);
        },
    };

    for (idx, result) in BufReader::new(file).lines().enumerate() {
        match result {
            Ok(line) => {total_lines += 1;
                if idx < head {
                    println!("{:4}: {}", idx, line)}
            },
            Err(why) => {
                eprintln!("Error in line {}: {}", idx + 1, why);
                exit(2);
            }

        }
    }

    println!("Finished! Total lines: {}", total_lines);
}