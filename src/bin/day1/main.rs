use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("src/bin/day1/input.txt")?;
    let reader = BufReader::new(file);

    let mut scores = HashMap::new();

    for line in reader.lines() {
        let e = line?.parse::<i32>()?;
        //println!("{}", line);

        *scores.entry(e).or_insert(0) += 1;
    }

    //let (mot, n) = scores.iter().max_by_key(|(_, v)| *v).unwrap();

    // Convert HashMap to a vector of tuples and sort by value
    let mut scores_vec: Vec<(&i32, &u32)> = scores.iter().collect();
    scores_vec.sort_by(|a, b| b.1.cmp(a.1));

    // Print sorted characters by frequency
    let mut i = 0;
    let mut final_score = 1;
    for (id, count) in scores_vec.clone() {
        println!("{}: {}", id, count);
        i = i + 1;
        final_score *= id;
        if i == 3 {
            break;
        }
    }

    //println!("{} {}", mot, n);
    println!("part1 : {}", final_score);

    // Print sorted characters by inverted frequency
    i = 0;
    final_score = 1;
    for (id, count) in scores_vec.into_iter().rev() {
        println!("{}: {}", id, count);
        i = i + 1;
        final_score *= id;
        if i == 3 {
            break;
        }
    }
    println!("part2 : {}", final_score);

    Ok(())

}
