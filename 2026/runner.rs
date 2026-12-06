#[path = "day1/solution.rs"]
mod day1;

#[path = "day2/solution.rs"]
mod day2;

#[path = "day3/solution.rs"]
mod day3;

#[path = "day4/solution.rs"]
mod day4;

#[path = "day5/solution.rs"]
mod day5;

#[path = "day6/solution.rs"]
mod day6;

use std::fs;
use day1::SolutionDay1;
use day2::SolutionDay2;
use day3::SolutionDay3;
use day4::SolutionDay4;
use day5::SolutionDay5;
use day6::SolutionDay6;

fn main() {
    let solution_day1 = SolutionDay1::new(&fs::read_to_string("day1/input")
    .expect("failed to read day1/input"));
    println!("Day 1, part 1: {}", solution_day1.solve1());
    println!("Day 1, part 2: {}", solution_day1.solve2());
     let solution_day2 = SolutionDay2::new(&fs::read_to_string("day2/input")
    .expect("failed to read day2/input"));
    println!("Day 2, part 1: {}", solution_day2.solve1());
    println!("Day 2, part 2: {}", solution_day2.solve2());
    let solution_day3 = SolutionDay3::new(&fs::read_to_string("day3/input")
    .expect("failed to read day3/input"));
    println!("Day 3, part 1: {}", solution_day3.solve1());
    // println!("Day 3, part 2: {}", solution_day3.solve2());
    let solution_day4 = SolutionDay4::new(&fs::read_to_string("day4/input")
    .expect("failed to read day4/input"));
    println!("Day 4, part 1: {}", solution_day4.solve1());
    println!("Day 4, part 2: {}", solution_day4.solve2());
    let solution_day5 = SolutionDay5::new(&fs::read_to_string("day5/input")
    .expect("failed to read day5/input"));
    println!("Day 5, part 1: {}", solution_day5.solve1());
    println!("Day 5, part 2: {}", solution_day5.solve2());
    let solution_day6 = SolutionDay6::new(&fs::read_to_string("day6/input")
    .expect("failed to read day6/input"));
    println!("Day 6, part 1: {}", solution_day6.solve1());
    let (row, col) = solution_day6.solve2();
    println!("Day 6, part 2: {row},{col}");
}
