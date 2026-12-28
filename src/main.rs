mod cli;
mod io;

use crate::cli::parse_args;
use crate::io::{inspect_csv, print_summary};
use std::env::args;

fn main() {
    let args: Vec<String> = args().collect();
    let program_name = args[0].split("\\").last().unwrap();
    println!("Running {}", program_name);

    let filename;
    let head_length;
    let total_rows;
    let head;

    (filename, head_length) = parse_args(args);
    (total_rows, head) = inspect_csv(filename, head_length);
    print_summary(total_rows, head);
}
