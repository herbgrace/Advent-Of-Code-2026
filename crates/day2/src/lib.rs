use std::collections::HashMap;

#[allow(dead_code)]
const INPUT: &str = include_str!(concat!(env!("DATA_DIR"), "/day2/input"));
#[allow(dead_code)]
const TEST_INPUT: &str = include_str!(concat!(env!("DATA_DIR"), "/day2/test"));
#[allow(dead_code)]
const TEST_INPUT2: &str = include_str!(concat!(env!("DATA_DIR"), "/day2/test2"));

pub fn calculate_first(input: Option<&str>) -> Result<i16, String> {
    let order: Vec<char> = vec!('r', 'o', 'y', 'g', 'b', 'v');
    let mut current: usize = 0; // Position of current
    let mut total_distance = 0;

    for char in input.unwrap_or_else(|| INPUT).chars() {
        let Some(new_pos) = order.iter().position(|&c| c == char) else {
            return Err("Invalid Robot Command".to_string());
        };

        if current == new_pos { // If we do a full loop of the pattern
            total_distance += i16::try_from(order.len()).unwrap();
            continue;
        }

        let difference: i16 = i16::try_from(new_pos).unwrap() - i16::try_from(current).unwrap();
        current = new_pos;
        let pos_distance = difference.rem_euclid(i16::try_from(order.len()).unwrap());
        total_distance += pos_distance; // Mathematical mod (always positive)
    }

    Ok(total_distance)
}

pub fn calculate_second(input: Option<&str>) -> Result<i16, String> {
    let mut totals: HashMap<char, usize> = HashMap::new();
    let mut result: String = String::from("");
    let order: Vec<char> = vec!('r', 'o', 'y', 'g', 'b', 'v');
    let mut current: usize = 0; // Starts on r

    for char in input.unwrap_or_else(|| INPUT).chars() {
        *totals.entry(char).or_insert(0) += 1; // Add one if exists, otherwise insert 1
    }

    let mut times_looped = 0;
    while times_looped < order.len() {
        let char = order[current];
        let count = *totals.get(&char).unwrap_or_else(|| &0);
        result.extend(std::iter::repeat_n(char, count));
        current = get_next_pos(current);
        times_looped += 1;
    }

    // println!("Reorganized string: {}", result);

    calculate_first(Some(result.as_str()))
}

fn get_next_pos(current: usize) -> usize {
    let ideal: i16 = i16::try_from(current).unwrap() - 1;
    usize::try_from(ideal.rem_euclid(6)).unwrap() // Make it positive if we
}