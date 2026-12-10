use std::collections::HashMap;
use advent_of_code_2026::read_lines;
use advent_of_code_2026::print_grid;
use advent_of_code_2026::a_star_search_in_grid;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_content = include_str!("input.txt");

    let lines = read_lines(raw_content);

    let mut grid = HashMap::<(i32, i32), char>::new();
    let mut robot_regions = Vec::<HashMap::<(i32, i32), char>>::new();
    let mut robot_positions_by_region = HashMap::<i32, Vec<(i32, i32)>>::new();
    let mut shelters_positions_by_region = HashMap::<i32, Vec<(i32, i32)>>::new();
    let mut crytals_positions_by_region = HashMap::<i32, Vec<(i32, i32)>>::new();
    let mut y : i32 = 0;
    let mut region_id = 0;
    for line in lines {
        if line.is_empty() {
            robot_regions.push(grid.clone());
            grid.clear();
            y = 0;
            region_id += 1;
            continue;
        }
        for (x, c) in line.chars().enumerate() {
            *grid.entry((x as i32, y)).or_insert('.') = c;
            if c == '@' {
                robot_positions_by_region.entry(region_id).or_insert(Vec::new()).push((x as i32, y));
            } else if c == 'S' {
                shelters_positions_by_region.entry(region_id).or_insert(Vec::new()).push((x as i32, y));
            } else if c == '#' {
                crytals_positions_by_region.entry(region_id).or_insert(Vec::new()).push((x as i32, y));
            }
        }
        y += 1;
    }
    // push last region if not empty
    if !grid.is_empty() {
        robot_regions.push(grid.clone());
    }

    // for region in robot_regions {
    //     print_grid(&region, &mut std::io::stdout())?;
    // }

    // https://www.geeksforgeeks.org/dsa/shortest-path-algorithms-a-complete-guide/

    // A*
    let mut final_score = 1;

    let mut i: i32 = 0;
    for (_, region) in robot_regions.iter().enumerate() {
        println!("Region {}:", i);
        let mut region_score = 0;
        let mut new_region = region.clone();

        let nb_robot_for_region = robot_positions_by_region[&i].len();
        let robot_positions = robot_positions_by_region[&i].clone();
        let shelter_positions = shelters_positions_by_region[&i].clone();
        for sub_region_id in 0..nb_robot_for_region {
            let robot_position = robot_positions[sub_region_id];
            let shelter_position = shelter_positions[sub_region_id];

            let path = a_star_search_in_grid(region, robot_position, shelter_position);
            //println!("Path: {:?}", path);
            // for (x, y) in path.unwrap_or_default() {
            //     *new_region.entry((x, y)).or_insert('*') = '*';
            // }

            let sub_region_score = path.unwrap_or_default().len() - 1;
            println!("region_score[{}][{}] : {}", i, sub_region_id, sub_region_score);

            region_score += sub_region_score;
        }

        //print_grid(&new_region, &mut std::io::stdout())?;

        i += 1;
        println!("region_score[{}] : {}", i, region_score);
        final_score *= region_score;
    }

    println!("{}", final_score);

    Ok(())

}