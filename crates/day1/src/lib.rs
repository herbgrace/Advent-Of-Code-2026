use std::{collections::HashMap};

#[allow(dead_code)]
const INPUT: &str = include_str!(concat!(env!("DATA_DIR"), "/day1/input1"));
#[allow(dead_code)]
const TEST_INPUT: &str = include_str!(concat!(env!("DATA_DIR"), "/day1/test1"));

// Unused with new way of getting data from files
// Since this would require looping through file twice instead of once
// fn load_data(input: &str) -> Result<Vec<u16>, String> {
//     let mut result: Vec<u16> = Vec::new();

//     for line in input.lines() {
//         let line_num: u16 = line.parse::<u16>().map_err(|e| e.to_string())?;
//         result.push(line_num);
//     }

//     Ok(result)
// }

pub fn calculate_first() -> Result<u32, String>{
    let mut seen: HashMap<u16, u16> = HashMap::new();

    let mut highest: u16 = 0;
    let mut second_highest: u16 = 0;
    let mut third_highest: u16 = 0;

    for line in INPUT.lines() {
        let num: u16 = line.parse::<u16>().map_err(|e| e.to_string())?;
        let count: u16 = *seen.get(&num).unwrap_or_else(|| &0); // The number of times each number has appeared (defaulting to 0)
        let count = count + 1; // Increase seen counter by 1 (we've seen it again)
        seen.insert(num, count); // Store the new count in the HashMap

        // println!("Number {} has been seen {} times", num, count);

        if count > *seen.get(&highest).unwrap_or_else(|| &0) && num != highest {
            // New highest will only ever happen if our current num is in 2nd place
            second_highest = highest;
            highest = num;
            continue;
        } else if count > *seen.get(&second_highest).unwrap_or_else(|| &0) && num != highest {
            // New second highest will only ever happen if our current is in 3rd
            third_highest = second_highest;
            second_highest = num;
            continue;
        } else if count > *seen.get(&third_highest).unwrap_or_else(|| &0) && num != highest && num != second_highest {
            third_highest = num;
            continue;
        }
    }

    Ok(u32::from(highest) * u32::from(second_highest) * u32::from(third_highest))
}

pub fn calculate_second() -> Result<u32, String> {
    let mut seen: HashMap<u16, u16> = HashMap::new();

    for line in INPUT.lines() {
        let num: u16 = line.parse::<u16>().map_err(|e| e.to_string())?;
        let count: u16 = *seen.get(&num).unwrap_or_else(|| &0); // The number of times each number has appeared (defaulting to 0)
        seen.insert(num, count + 1); // Store the new count in the HashMap
    }

    let mut coll: Vec<(u16, u16)> = seen.into_iter().collect::<Vec<_>>();
    coll.sort_by_key(|k| k.1);

    // println!("Smallest 3 {:?}, {:?}, {:?}", coll[0], coll[1], coll[2]);

    Ok(u32::from(coll[0].0) * u32::from(coll[1].0) * u32::from(coll[2].0))
}