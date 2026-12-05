use super::barcode_is_match;
use super::find_pattern;
use super::identify_used_colors;

#[test]
fn good_pattern_match() {
    assert!(barcode_is_match("rgbrgbrgbr".to_string(), "rgb".to_string()));
}

#[test]
fn bad_pattern_doesnt_match() {
    assert!(!barcode_is_match("rgbrgbrgbr".to_string(), "rgg".to_string()));
}

#[test]
fn identify_used_colors_1() {
    let actual = String::from_iter(identify_used_colors("r?b??y".to_string()));
    let expected = "rby".to_string();


    assert_eq!(actual, expected);
}

#[test]
fn finds_shortest_pattern_with_unknown_colors() {
    assert_eq!(find_pattern("rgbrgbrgbr".to_string()), "rgb");
    assert_eq!(find_pattern("?rv".to_string()), "vr");
    assert_eq!(find_pattern("rbr?br".to_string()), "rbr");
    assert_eq!(find_pattern("???".to_string()), "r");
    assert_eq!(find_pattern("".to_string()), "");
}