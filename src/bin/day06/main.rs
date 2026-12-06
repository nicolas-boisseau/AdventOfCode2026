use advent_of_code_2026::read_lines;

pub mod graph;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_content = include_str!("sample.txt");
    let lines = read_lines(raw_content);

    // Create a graph from the input
    let mut graph = graph::Graph::new();
    for line in lines {
        let splitted = line.split("-").collect::<Vec<&str>>();
        let main = splitted[0].parse::<i32>()?;
        let neighbors = splitted[1].split(",").map(|s| s.parse::<i32>().unwrap()).collect::<Vec<i32>>();

        for (_, neighbor) in neighbors.iter().enumerate() {
            graph.add_edge(main, *neighbor);
        }
    }

    // graph.print();

    // https://mathworld.wolfram.com/GraphCenter.html
    graph.center().iter().for_each(|node| println!("Center node: {}", node));

    Ok(())
}
