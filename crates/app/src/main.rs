#![allow(dead_code)]

pub fn main() {
    // solve_day_one();
    // solve_day_two();
    solve_day_three();
}

fn solve_day_one() {
    println!("Largest 3 multiplied: {:?}", day1::calculate_first().unwrap());
    println!("Smallest 3 multipled: {:?}", day1::calculate_second().unwrap());
}

fn solve_day_two() {
    println!("Robot Travel Distance: {:?}", day2::calculate_first(None).unwrap());
    println!("Rearranged Travel Distance: {:?}", day2::calculate_second(None).unwrap());
}

fn solve_day_three() {
    println!("Number of squares in the forest: {:?}", day3::calculate_first().unwrap());
}