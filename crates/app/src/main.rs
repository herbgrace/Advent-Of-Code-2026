use day1::{calculate_first, calculate_second};

pub fn main() {
    println!("Largest 3 multiplied: {:?}", calculate_first().unwrap());
    println!("Smallest 3 multipled: {:?}", calculate_second().unwrap());
}