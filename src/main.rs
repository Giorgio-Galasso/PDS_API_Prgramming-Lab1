mod cli;
mod io;

use std::env::args;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::{exit, id};
use crate::cli::parse_args;
use crate::io::print_head;

fn main() {
    let args: Vec<String> = args().collect();

    let program_name = &args[0];
    print!("Running {}", program_name);




    let mut head;

    let filename;

    (filename, head) = parse_args(args);

    print_head(filename, head);

}