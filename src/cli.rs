use std::process::exit;

pub fn parse_args(args: Vec<String>) -> (String, usize) {
    let mut filename: String;
    let mut head: usize = 0;
    if args.len() == 1 {
        eprintln!("Il file .csv è obbligatorio");
        exit(1);
    } else {
            filename = args[1].clone();
            if args.len() == 4 && args[2] == "--head" {
                match args[3].parse::<usize>() {
                    Ok(num) => {
                        println!("Head: {}", head);
                        head = num;
                    },
                    Err(e) => eprintln!("Error: {}", e),
            }
        }
        else { head = 10; }
    }
    (filename, head)
}