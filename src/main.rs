use clap::Parser;
use std::{fs, path::PathBuf, process::ExitCode};

mod day1;
mod day2;

fn main() -> ExitCode {
    #[rustfmt::skip]
    let puzzles: Vec<Vec<fn(&str)>> = vec![
        vec![day1::part1, day1::part2],
        vec![day2::part1, day2::part2],
    ];

    let args = Args::parse();
    let input =
        fs::read_to_string(&args.input).unwrap_or_else(|_| panic!("Cannot read {:#?}", args.input));

    match puzzles
        .get((args.day - 1) as usize)
        .and_then(|day| day.get((args.part - 1) as usize))
    {
        Some(puzzle) => {
            puzzle(&input);
            ExitCode::SUCCESS
        }
        None => {
            eprintln!("Cannot find day {} part {}", args.day, args.part);
            ExitCode::FAILURE
        }
    }
}

#[derive(Parser)]
struct Args {
    #[arg(short, long)]
    day: isize,
    #[arg(short, long)]
    part: isize,
    #[arg(short, long)]
    input: PathBuf,
}
