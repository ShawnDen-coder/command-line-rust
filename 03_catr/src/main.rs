use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

use anyhow::Result;
use clap::Parser;

#[derive(Debug, Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(value_name = "FIELE", default_value = "-", required(true))]
    files: Vec<String>,

    #[arg(short('n'), long("number"), conflicts_with("number_nonblank_lines"))]
    number_lines: bool,

    #[arg(short('b'), long("number_nonblank"))]
    number_nonblank_lines: bool,
}

fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

fn run(args: Args) -> Result<()> {
    for filename in args.files {
        match open(&filename) {
            Err(err) => eprintln!("Failed to open {filename}: {err}"),
            Ok(reader) => {
                for (line_num, line) in reader.lines().enumerate() {
                    let line = line?;
                    let mut prv_num = 0;
                    if args.number_lines {
                        println!("{:>6}\t{line}", line_num + 1)
                    } else if args.number_nonblank_lines {
                        if line.is_empty() {
                            println!()
                        } else {
                            prv_num += 1;
                            println!("{prv_num:>6}\t{line}")
                        }
                    } else {
                        println!("{line}")
                    }
                }
            }
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
