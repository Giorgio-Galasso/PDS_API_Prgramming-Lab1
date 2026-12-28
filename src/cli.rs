use std::process::exit;

pub fn parse_args(args: Vec<String>) -> (String, usize) {
    let filename: String;
    let head: usize;
    if args.len() < 2 {
        eprintln!("The CSV file is required.");
        exit(1);
    } else {
        filename = args[1].clone();
        if args.len() == 4 && String::eq(&args[2], "--head") {
            match args[3].parse::<i32>() {
                Ok(num) => {
                    if num < 0 {
                        eprintln!("Error: head must be a non-negative integer");
                        exit(1);
                    } else {
                        match usize::try_from(num) {
                            Ok(num) => {
                                head = num;
                                //println!("Head: {}", head);
                            }
                            Err(_) => {
                                eprintln!("Error: conversion gone wrong");
                                exit(1);
                            }
                        }
                    }
                }
                Err(_) => {
                    eprintln!("Error: head must be a non-negative integer",);
                    exit(1);
                }
            }
        } else {
            if args.len() == 2 {
                head = 10;
            }
            else {
                eprintln!("Invalid arguments. Usage: <file.csv> [--head <N>]");
                exit(1);
            }
        }
    }
    (filename, head)
}
