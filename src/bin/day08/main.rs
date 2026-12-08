use std::collections::{HashMap, VecDeque};
use advent_of_code_2026::read_lines;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_content = include_str!("input.txt");
    let lines = read_lines(raw_content);

    let mut seed: String = lines[0].replace("Seed: ", "").clone().trim().to_string();
    let password_start: usize = lines[1].replace("Password start: ", "").trim().parse()?;
    let password_length: usize = lines[2].replace("Password length: ", "").trim().parse()?;

    let mut offset = 0;
    while seed.len() < (password_start + password_length) as usize {

        let mut additional_seed = VecDeque::new();
        for c in seed[offset..(offset+offset+1)].chars() {
            additional_seed.push_front(c);
        }

        while !additional_seed.is_empty() {
            seed += &additional_seed.pop_front().unwrap().to_string();
        }

        println!("new seed: {}", seed);

        offset += 1;
    }

    println!("Password: {}", &seed[password_start-1..password_start-1+password_length]);

    Ok(())

}
