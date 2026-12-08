use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::Write;
use advent_of_code_2026::read_lines;

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

fn add(a: Point, b: Point) -> Point {
    Point { x: a.x + b.x, y: a.y + b.y }
}

fn between(a: Point, b: Point) -> Point {
    Point { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_content = include_str!("input.txt");
    let lines = read_lines(raw_content);

    let mut points_exacts = HashMap::new();
    let mut instructions: VecDeque<&str> = VecDeque::new();

    for line in lines.iter() {
        if line.contains("is at") {
            let parts: Vec<&str> = line.split("is at ").collect();
            let coords: Vec<&str> = parts[1].split(",").collect();
            let x: i32 = coords[0].parse()?;
            let y: i32 = coords[1].parse()?;
            points_exacts.insert(parts[0].trim(), Point { x, y });
        }
        else if line.contains("from") {
            instructions.push_back(line.as_str());
        }
        else if line.contains("between") {
            instructions.push_back(line.as_str());
        }
    }

    //println!("{:?}", points_exacts);
    println!("{:?}", instructions);

    // lets try to compute the instructions until all resolved
    let mut blocked = 0;
    while !instructions.is_empty() {
        let instruction = instructions.pop_front().unwrap();
        println!("Processing instruction: {}", instruction);

        if instruction.contains("from") {
            let parts: Vec<&str> = instruction.split(" from ").collect();
            let from_point_str = parts[1];
            if points_exacts.contains_key(from_point_str) {
                blocked = 0;

                let from_point = points_exacts.get(from_point_str).unwrap();

                let subpart: Vec<&str>  = parts[0].split(" is ").collect();
                let delta_coord: Vec<&str> = subpart[1].split(",").collect();
                let delta_x: i32 = delta_coord[0].parse()?;
                let delta_y: i32 = delta_coord[1].parse()?;
                let delta_point = Point{ x: delta_x, y: delta_y };
                let new_point = add(*from_point, delta_point);

                points_exacts.insert(subpart[0], new_point);

                continue;
            }
        }
        else if instruction.contains("between") {
            let parts: Vec<&str> = instruction.split(" is between ").collect();
            let subpart: Vec<&str> = parts[1].split(" and ").collect();
            let first_point_str = subpart[0];
            let second_point_str = subpart[1];
            if points_exacts.contains_key(first_point_str) && points_exacts.contains_key(second_point_str) {

                blocked = 0;

                let point_a = points_exacts.get(first_point_str).unwrap();
                let point_b = points_exacts.get(second_point_str).unwrap();

                let new_point = between(*point_a, *point_b);
                points_exacts.insert(parts[0], new_point);
                continue;
            }
        }

        println!("Instruction not recognized: {}. Will be retried", instruction);
        instructions.push_back(instruction);
        blocked += 1;

        if points_exacts.contains_key("SHOVEL") {
            println!("SHOVEL point is {}, {}", points_exacts["SHOVEL"].x, points_exacts["SHOVEL"].y);
            break;
        }

        if blocked > 1000 {
            println!("Too many blocked instructions, stopping to prevent infinite loop.");

            println!("=============================================");
            println!("{} points resolved:", points_exacts.len());
            println!("{} instructions left:", instructions.len());
            // for instr in &instructions {
            //     println!("{}", instr);
            // }
            break;
        }

    }

    println!("All instructions processed !");

    Ok(())

}
