use std::fs::File;
use std::io::ErrorKind;
use std::io::{BufRead, BufReader};
use std::process::exit;

pub fn inspect_csv(filename: String, head_length: usize) -> (usize, Vec<String>) {
    let mut total_rows = 0;
    let mut head: Vec<String> = Vec::new();

    let file = match File::open(filename) {
        Ok(file) => file,
        Err(why) => {
            match why.kind() {
                ErrorKind::NotFound => {
                    eprintln!("Error: file not found");
                }
                ErrorKind::PermissionDenied => {
                    eprintln!("Error: permission denied");
                }
                _ => {
                    eprintln!("Cannot open the file: {}", why);
                }
            }
            exit(1);
        }
    };

    for (idx, result) in BufReader::new(file).lines().enumerate() {
        match result {
            Ok(row) => {
                total_rows += 1;
                if idx < head_length {
                    //println!("{:4}: {}", idx, line)}
                    head.push(row);
                }
            }
            Err(why) => {
                eprintln!("Error in line {}: {}", idx + 1, why);
                exit(1);
            }
        }
    }

    //println!("Finished! Total lines: {}", total_rows);
    (total_rows, head)
}

pub fn print_summary(total_rows: usize, head: Vec<String>) {
    println!("rows: {}", total_rows);
    println!("head ({:?}):", head.len());
    //println!("col1, col2, col3");
    for r in head.iter() {
        println!("{}", r);
    }
}
