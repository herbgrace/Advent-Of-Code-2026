#[allow(dead_code)]
const INPUT: &str = include_str!(concat!(env!("DATA_DIR"), "/day2/input"));
#[allow(dead_code)]
const TEST_INPUT: &str = include_str!(concat!(env!("DATA_DIR"), "/day2/test"));

pub fn calculate_first() -> Result<i16, String> {
    let order: Vec<char>  = vec!('r', 'o', 'y', 'g', 'b', 'v');
    let mut current: usize = 0; // Position of current
    let mut total_distance = 0;

    for char in INPUT.chars() {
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