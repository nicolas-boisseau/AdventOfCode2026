use std::collections::HashMap;
use advent_of_code_2026::read_all_as_one_string;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_content = include_str!("sample3.txt");
    let program: String = String::from(read_all_as_one_string(raw_content));
    let program_chars: Vec<char> = program.chars().collect();

    println!("Program to run: {:?}", program);

    let pattern = String::from("roygbv");
    let pattern_chars: Vec<char> = pattern.chars().collect();

    let mut current_position = 0;
    let mut total_distance = 0;
    for p_c in program_chars {

        // Start by moved at least 1
        let mut distance = 1;
        current_position = (current_position + 1) % pattern_chars.len();

        while pattern_chars[current_position] != p_c {
            current_position = (current_position + 1) % pattern_chars.len();
            distance += 1;
        }

        total_distance += distance;
    }

    println!("Total distance: {}", total_distance);

    Ok(())
}
