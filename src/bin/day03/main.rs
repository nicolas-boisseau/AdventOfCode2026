use advent_of_code_2026::read_char_matrix;
use std::ops::Add;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    x: isize,
    y: isize,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

fn is_hash(m: &[Vec<char>], pos: Point) -> bool {
    let (Ok(x), Ok(y)) = (usize::try_from(pos.x), usize::try_from(pos.y)) else {
        return false;
    };
    m.get(y).and_then(|row| row.get(x)) == Some(&'#')
}

fn distance_squared(a: Point, b: Point) -> isize {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    dx * dx + dy * dy
}

fn try_find_square(m: &[Vec<char>], pos: Point) -> u32 {
    if !is_hash(m, pos) {
        return 0;
    }

    let mut count = 0;
    for dx in [-1, 1] {
        for dy in [-1, 1] {
            let mut size = 1;
            loop {
                let horizontal = pos + Point { x: dx * size, y: 0 };
                let vertical = pos + Point { x: 0, y: dy * size };
                if horizontal.x < 0 || vertical.y < 0
                    || horizontal.x as usize >= m[pos.y as usize].len()
                    || vertical.y as usize >= m.len()
                {
                    break;
                }
                let opposite = horizontal + Point { x: 0, y: dy * size };
                if is_hash(m, horizontal) && is_hash(m, vertical) && is_hash(m, opposite) {
                    count += 1;
                }
                size += 1;
            }
        }
    }
    count
}


fn try_find_square2(m: &[Vec<char>], pos: Point) -> u32 {
    if !is_hash(m, pos) {
        return 0;
    }

    let mut points = Vec::new();
    for (y, row) in m.iter().enumerate() {
        for (x, ch) in row.iter().enumerate() {
            let point = Point { x: x as isize, y: y as isize };
            if *ch == '#' && point != pos {
                points.push(point);
            }
        }
    }

    let mut count = 0;
    for (i, &b) in points.iter().enumerate() {
        for &c in &points[i + 1..] {
            let side_squared = distance_squared(pos, b);
            if distance_squared(pos, c) == side_squared
                && distance_squared(b, c) == 2 * side_squared
            {
                let opposite = Point { x: b.x + c.x - pos.x, y: b.y + c.y - pos.y };
                if is_hash(m, opposite) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_content = include_str!("sample_part2_day1.txt");
    let m = read_char_matrix(raw_content);

    let mut total = 0;
    let mut total2 = 0;
    for (y, row) in m.iter().enumerate() {
        for x in 0..row.len() {
            total += try_find_square(&m, Point { x: x as isize, y: y as isize });
            total2 += try_find_square2(&m, Point { x: x as isize, y: y as isize });
        }
    }
    println!("part1: {}", total / 4);
    println!("part2: {}", total2 / 4);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_square_from_each_corner() {
        let m = read_char_matrix(".#..#\n.....\n.....\n.#..#");
        for pos in [Point { x: 1, y: 0 }, Point { x: 4, y: 0 }, Point { x: 1, y: 3 }, Point { x: 4, y: 3 }] {
            assert_eq!(try_find_square(&m, pos), 1);
        }
        assert_eq!(try_find_square(&m, Point { x: 0, y: 0 }), 0);
    }

    #[test]
    fn counts_multiple_sizes_and_handles_missing_cells() {
        let m = read_char_matrix("###\n##\n#.#");
        assert_eq!(try_find_square(&m, Point { x: 0, y: 0 }), 2);
        assert_eq!(try_find_square(&m, Point { x: -1, y: 0 }), 0);
        assert_eq!(try_find_square(&m, Point { x: 5, y: 5 }), 0);
    }

    #[test]
    fn finds_rotated_square_from_each_corner() {
        let m = read_char_matrix(".#.\n#.#\n.#.");
        for pos in [Point { x: 1, y: 0 }, Point { x: 0, y: 1 }, Point { x: 2, y: 1 }, Point { x: 1, y: 2 }] {
            assert_eq!(try_find_square(&m, pos), 1);
        }
    }

    #[test]
    fn rejects_non_square_and_missing_corner() {
        let m = read_char_matrix("##.\n..#\n...");
        assert_eq!(try_find_square(&m, Point { x: 0, y: 0 }), 0);
        let m = read_char_matrix(".#.\n#.#\n...");
        assert_eq!(try_find_square(&m, Point { x: 1, y: 0 }), 0);
    }
}
