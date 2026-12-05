use advent_of_code_2026::read_lines;
use advent_of_code_2026::read_all_as_one_string;

#[cfg(test)]
mod tests;

fn barcode_is_match(barcode: String, pattern: String) -> bool {
    let mut i = 0;
    while i < barcode.len() {
        let j = i % pattern.len();
        if barcode.chars().nth(i) != pattern.chars().nth(j) {
            return false;
        }
        i += 1;
    }
    true
}

fn identify_used_colors(barcode: String) -> Vec<char> {
    let mut used_colors: Vec<char> = Vec::new();
    for (_, c) in barcode.chars().enumerate() {
        if !used_colors.contains(&c) && c != '?' {
            used_colors.push(c);
        }
    }

    if used_colors.is_empty() {
        used_colors.push('r');
    }

    return used_colors;
}

fn find_pattern(barcode: String) -> String {
    let colors: Vec<char> = barcode.chars().collect();
    let default_color = colors.iter().copied().find(|&c| c != '?').unwrap_or('r');

    for length in 1..=colors.len() {
        let mut pattern = vec![None; length];
        let mut matches = true;

        for (i, &color) in colors.iter().enumerate() {
            if color == '?' {
                continue;
            }
            let slot = &mut pattern[i % length];
            if slot.is_some() && *slot != Some(color) {
                matches = false;
                break;
            }
            *slot = Some(color);
        }

        if matches {
            return pattern.into_iter().map(|color| color.unwrap_or(default_color)).collect();
        }
    }
    String::new()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_content = include_str!("sample2.txt");
    let lines = read_lines(raw_content.clone());
    let all_as_string = read_all_as_one_string(raw_content);

    let mut final_score = 0;

    for (i, line) in lines.iter().enumerate() {
        println!("{} {}", i + 1, line);

        let p = find_pattern(line.to_string());
        println!("{}", p);
        final_score += p.len();
    }

    println!("part1 : {}", final_score);

    let part2_pattern = find_pattern(all_as_string.to_string());
    println!("part2, score: {}", part2_pattern.len());

    Ok(())

}
