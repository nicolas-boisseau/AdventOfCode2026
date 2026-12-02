use advent_of_code_2026::read_all_as_one_string;
fn part1() -> Result<(), Box<dyn std::error::Error>> {
    let raw_content = include_str!("sample3.txt");
    let program: String = String::from(read_all_as_one_string(raw_content));
    let program_chars: Vec<char> = program.chars().collect();

    println!("Program to run: {:?}", program);

    let pattern = String::from("roygbv");
    let pattern_chars: Vec<char> = pattern.chars().collect();

    let mut current_position = 0;
    let mut total_distance = 0;
    for p_c in program_chars {
        let (distance, final_position) = distance_to(pattern_chars.clone(), current_position, p_c);
        current_position = final_position;
        total_distance += distance;
    }

    println!("Total distance: {}", total_distance);

    Ok(())
}

fn distance_to(pattern_chars: Vec<char>, start_position: usize, p_c: char) -> (i32, usize) {
    // Start by moved at least 1
    let mut distance = 1;
    let mut current_position: usize = (start_position + 1) % pattern_chars.len();

    while pattern_chars[current_position] != p_c {
        current_position = (current_position + 1) % pattern_chars.len();
        distance += 1;
    }

    (distance, current_position)
}

fn part2() -> Result<(), Box<dyn std::error::Error>> {

    let raw_content = include_str!("sample_part2.txt");
    let program: String = String::from(read_all_as_one_string(raw_content));
    let mut program_chars: Vec<char> = program.chars().collect();

    println!("Program to run: {:?}", program);

    let pattern = String::from("roygbv");
    let pattern_chars: Vec<char> = pattern.chars().collect();

    let mut current_position = 0;
    let mut total_distance = 0;
    while !program_chars.is_empty() {
        program_chars.sort_by(|a, b| {
            distance_to(pattern_chars.clone(), current_position, *b)
                .cmp(&distance_to(pattern_chars.clone(), current_position, *a))
        });

        let p_c = program_chars.remove(0);
        let (distance, final_position) = distance_to(pattern_chars.clone(), current_position, p_c);
        current_position = final_position;
        total_distance += distance;
    }

    println!("Total distance: {}", total_distance);

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {

    //part1()?;
    part2()?;

    Ok(())
}