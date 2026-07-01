use clap::Parser;
use regex::Regex;
use std::fs::File;
use std::io::{self, Read};
use walkdir::WalkDir;

#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
   
    #[arg(short, long)]
    pattern: String,

   
    #[arg(short, long)]
    file: String,

   
    #[arg(short, long)]
    count: bool,
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    let regex = Regex::new(&args.pattern).unwrap();

    for entry in WalkDir::new(&args.file) {
        let entry = entry?;

        if entry.file_type().is_file() {
            search_file(entry.path(), &regex, args.count)?;
        }
    }

    Ok(())
}

fn search_file(
    path: &std::path::Path,
    regex: &Regex,
    count_only: bool,
) -> io::Result<()> {
    let mut file = File::open(path)?;

   let mut content = String::new();

    if file.read_to_string(&mut content).is_err() {
        
        return Ok(());
    }

    let mut count = 0;

    for (line_no, line) in content.lines().enumerate() {
        if regex.is_match(line) {
            count += 1;

            if !count_only {
                println!(
                    "{}:{}: {}",
                    path.display(),
                    line_no + 1,
                    line
                );
            }
        }
    }

    if count_only && count > 0 {
        println!("{}: {}", path.display(), count);
    }

    Ok(())
}