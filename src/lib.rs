
pub fn read_lines(raw_content: &str) -> Vec<String> {
    // transform raw_content (from an include_str) into a Vec<String> including each lines
    raw_content.lines().map(|s| s.to_string()).collect()
}