use std::collections::HashMap;

pub fn read_lines(raw_content: &str) -> Vec<String> {
    // transform raw_content (from an include_str) into a Vec<String> including each lines
    raw_content.lines().map(|s| s.to_string()).collect()
}

pub fn read_all_as_one_string(raw_content: &str) -> String {
    read_lines(raw_content).iter().map(|s| s.to_string()).collect()
}

pub fn read_char_matrix(raw_content: &str) -> Vec<Vec<char>> {
    raw_content.lines().map(|line| line.chars().collect()).collect()
}

pub fn print_grid(points: &HashMap<(i32, i32), char>, output: &mut impl std::io::Write) -> Result<(), Box<dyn std::error::Error>> {
    let min_x = points.iter().map(|((x, _), _)| *x).min().unwrap_or(0);
    let max_x = points.iter().map(|((x, _), _)| *x).max().unwrap_or(0);
    let min_y = points.iter().map(|((_, y), _)| *y).min().unwrap_or(0);
    let max_y = points.iter().map(|((_, y), _)| *y).max().unwrap_or(0);

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            if points.contains_key(&(x, y)) {
                write!(output, "{}", points[&(x, y)])?;
            } else {
                write!(output, ".")?;
            }
        }
        writeln!(output)?;
    }

    Ok(())
}

pub fn a_star_search_in_grid(
    grid: &HashMap<(i32, i32), char>,
    start: (i32, i32),
    goal: (i32, i32),
) -> Option<Vec<(i32, i32)>> {
    use std::collections::{BinaryHeap, HashMap};
    use std::cmp::Ordering;

    #[derive(Copy, Clone, Eq, PartialEq)]
    struct State {
        cost: usize,
        position: (i32, i32),
    }

    impl Ord for State {
        fn cmp(&self, other: &Self) -> Ordering {
            other.cost.cmp(&self.cost)
                .then_with(|| self.position.cmp(&other.position))
        }
    }

    impl PartialOrd for State {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    let mut open_set = BinaryHeap::new();
    let mut came_from = HashMap::new();
    let mut g_score = HashMap::new();

    g_score.insert(start, 0);
    open_set.push(State { cost: 0, position: start });

    while let Some(current) = open_set.pop() {
        if current.position == goal {
            let mut path = Vec::new();
            let mut current_pos = current.position;
            while let Some(&prev) = came_from.get(&current_pos) {
                path.push(current_pos);
                current_pos = prev;
            }
            path.push(start);
            path.reverse();
            return Some(path);
        }

        for neighbor in get_neighbors(current.position) {
            if !grid.contains_key(&neighbor) || grid[&neighbor] == '#' {
                continue; // Skip walls
            }

            let tentative_g_score = g_score.get(&current.position).unwrap_or(&usize::MAX) + 1;

            if tentative_g_score < *g_score.get(&neighbor).unwrap_or(&usize::MAX) {
                came_from.insert(neighbor, current.position);
                g_score.insert(neighbor, tentative_g_score);
                let f_score = tentative_g_score + heuristic(neighbor, goal);
                open_set.push(State { cost: f_score, position: neighbor });
            }
        }
    }

    None
}

fn get_neighbors(pos: (i32, i32)) -> Vec<(i32, i32)> {
    let (x, y) = pos;
    vec![(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
}

fn heuristic(pos: (i32, i32), goal: (i32, i32)) -> usize {
    let (x1, y1) = pos;
    let (x2, y2) = goal;
    (x1 - x2).abs() as usize + (y1 - y2).abs() as usize
}