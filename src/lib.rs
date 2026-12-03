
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