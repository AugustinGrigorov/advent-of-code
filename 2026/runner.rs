#[path = "day1/solution.rs"]
mod day1;

use std::fs;
use day1::SolutionDay1;

fn main() {
    let solution_day1 = SolutionDay1::new(&fs::read_to_string("day1/input")
    .expect("failed to read day1/input"));
    println!("Day 1, part 1: {}", solution_day1.solve1());
    println!("Day 1, part 2: {}", solution_day1.solve2());
}