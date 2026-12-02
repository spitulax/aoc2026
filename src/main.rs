use std::process::ExitCode;

use clap::Parser;

mod day1;
mod day2;

fn main() -> ExitCode {
    #[rustfmt::skip]
    let puzzles: Vec<Vec<fn()>> = vec![
        vec![day1::part1, day1::part2],
        vec![day2::part1, day2::part2],
    ];

    let args = Args::parse();
    match puzzles
        .get(args.day - 1)
        .and_then(|day| day.get(args.part - 1))
    {
        Some(puzzle) => {
            puzzle();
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
    day: usize,
    #[arg(short, long)]
    part: usize,
}
