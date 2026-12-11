use std::collections::HashMap;
use advent_of_code_2026::read_lines;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_content = include_str!("input.txt");

    let lines = read_lines(raw_content);

    let mut acc : i64 = 2026;
    for line in lines {
        let mut instruction = line.split(" = ").collect::<Vec<&str>>()[1];
        println!("Processing instruction: {}", instruction);

        if instruction.contains("if") {
            let condition_str = instruction.split(" if ").collect::<Vec<&str>>()[1];
            if condition_str.contains(">") {
                let to_compare = condition_str.split(" > ").collect::<Vec<&str>>()[1];

                if acc > to_compare.parse::<i64>().unwrap() {
                    instruction = instruction.split(" if ").collect::<Vec<&str>>()[0];
                }
                else {
                    continue;
                }
            } else if condition_str.contains("<") {
                let to_compare = condition_str.split(" < ").collect::<Vec<&str>>()[1];
                if acc < to_compare.parse::<i64>().unwrap() {
                    instruction = instruction.split(" if ").collect::<Vec<&str>>()[0];
                } else {
                    continue;
                }
            }
        }

        if instruction.contains("+") {
            let to_add = instruction.split(" + ").collect::<Vec<&str>>()[1];
            acc += to_add.parse::<i64>().unwrap();

        } else if instruction.contains("-") {
            let to_subtract = instruction.split(" - ").collect::<Vec<&str>>()[0];
            acc = to_subtract.parse::<i64>().unwrap() - acc;
        }
    }

    println!("Final value of acc: {}", acc);

    Ok(())

}
