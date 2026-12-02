#[path = "day1/solution.rs"]
mod day1;

#[path = "day2/solution.rs"]
mod day2;

use std::fs;
use day1::SolutionDay1;
use day2::SolutionDay2;

fn main() {
    let solution_day1 = SolutionDay1::new(&fs::read_to_string("day1/input")
    .expect("failed to read day1/input"));
    println!("Day 1, part 1: {}", solution_day1.solve1());
    println!("Day 1, part 2: {}", solution_day1.solve2());
     let solution_day2 = SolutionDay2::new(&fs::read_to_string("day2/input")
    .expect("failed to read day2/input"));
    println!("Day 2, part 1: {}", solution_day2.solve1());
    println!("Day 2, part 2: {}", solution_day2.solve2());
}