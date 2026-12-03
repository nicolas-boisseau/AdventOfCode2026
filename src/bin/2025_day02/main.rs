use advent_of_code_2026::read_all_as_one_string;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_content = include_str!("input.txt");
    let all_contents = read_all_as_one_string(raw_content);

    // split on ","
    let couples: Vec<&str> = all_contents.split(",").collect();
    println!("{:?}", couples);

    let mut score = 0;
    for i in 0..couples.len() {
        let couple = couples[i];
        let splitted: Vec<&str> = couple.split("-").collect();
        let mut a = splitted[0].parse::<i64>()?;
        let b = splitted[1].parse::<i64>()?;
        while a <= b {
            let a_str = &a.to_string();
            if a_str[0..a_str.len()/2] == a_str[a_str.len()/2..] {
                score += a;
                println!("invalid ID : {}", a)
            }
            a+=1
        }
    }

    println!("Part1 final score : {}", score);

    Ok(())
}
