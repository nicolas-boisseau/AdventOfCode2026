mod operations;

use operations::Operation;
use advent_of_code_2026::read_all_as_one_string;

struct OperationTracker {
    current_value: usize,
    applied_operations: Vec<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_content = include_str!("input.txt");
    let alltext = read_all_as_one_string(&raw_content);

    let raw_entries = alltext.split(" ").collect::<Vec<&str>>();

    let mut operations: Vec<Box<dyn Operation>> = Vec::new();

    for (_, r) in raw_entries.iter().enumerate() {
        // remove the first and last character (the brackets)
        let e = r[1..r.len()-1].to_string();
        match e.as_str() {
            "bksp" => operations.push(Box::new(operations::OpBksp {})),
            "oct" => operations.push(Box::new(operations::OpOctal {})),
            _ => {
                if e.contains("*") {
                    let value = e.replace("*", "").parse::<usize>()?;
                    operations.push(Box::new(operations::OpMultiplier { value }));
                } else if e.contains("/") {
                    let value = e.replace("/", "").parse::<usize>()?;
                    operations.push(Box::new(operations::OpDivider { value }));
                } else if e.contains("->") {
                    let parts: Vec<&str> = e.split("->").collect();
                    let to_replace = parts[0].parse::<usize>()?;
                    let value = parts[1].parse::<usize>()?;
                    operations.push(Box::new(operations::OpReplacer { to_replace, value }));
                } else {
                    let value = e.parse::<usize>()?;
                    operations.push(Box::new(operations::OpNumber { value }));
                }
            }
        }
    }

    let start_tracker = OperationTracker {
        current_value: 0,
        applied_operations: Vec::new(),
    };
    let mut uniques_values: Vec<usize> = Vec::new();
    uniques_values.push(start_tracker.current_value);

    let mut trackers: Vec<OperationTracker> = Vec::new();
    trackers.push(start_tracker);

    for _i in 0..3 {
        let mut new_trackers: Vec<OperationTracker> = Vec::new();
        for tracker in trackers.iter() {
            for op in operations.iter() {
                let new_value = op.apply(tracker.current_value);
                if !uniques_values.contains(&new_value) {
                    uniques_values.push(new_value);
                    let mut new_tracker = OperationTracker {
                        current_value: new_value,
                        applied_operations: tracker.applied_operations.clone(),
                    };
                    new_tracker.applied_operations.push(op.get_op_name());
                    new_trackers.push(new_tracker);
                }
            }
        }
        trackers = new_trackers;
    }

    println!("Unique values: {:?}", uniques_values);
    println!("Unique values summed: {:?}", uniques_values.iter().sum::<usize>());

    // Part 2 : maximum 4 digits. If an op gives more thant 4 digits, it is ignored.
    // But no limit on the number of operations.
    let start_tracker2 = OperationTracker {
        current_value: 0,
        applied_operations: Vec::new(),
    };
    let mut uniques2_values: Vec<usize> = Vec::new();
    uniques2_values.push(start_tracker2.current_value);
    let mut trackers2: Vec<OperationTracker> = Vec::new();
    trackers2.push(start_tracker2);

    while !trackers2.is_empty() {
        let mut new_trackers2: Vec<OperationTracker> = Vec::new();
        for tracker in trackers2.iter() {
            for op in operations.iter() {
                let new_value = op.apply(tracker.current_value);
                if new_value <= 9999 && !uniques2_values.contains(&new_value) {
                    uniques2_values.push(new_value);
                    let mut new_tracker = OperationTracker {
                        current_value: new_value,
                        applied_operations: tracker.applied_operations.clone(),
                    };
                    new_tracker.applied_operations.push(op.get_op_name());
                    new_trackers2.push(new_tracker);
                }
            }
        }
        trackers2 = new_trackers2;
    }

    println!("Unique values (part 2): {:?}", uniques2_values);
    println!("Unique values summed (part 2): {:?}", uniques2_values.iter().sum::<usize>());

    Ok(())

}

#[cfg(test)]
mod tests {
    use super::operations::{OpBksp, OpDivider, OpMultiplier, OpNumber, OpOctal, OpReplacer, Operation};

    #[test]
    fn operations_are_accessible_from_main() {
        assert_eq!(OpNumber { value: 7 }.apply(12), 127);
        assert_eq!(OpMultiplier { value: 3 }.apply(7), 21);
        assert_eq!(OpDivider { value: 2 }.apply(4), 2);
        assert_eq!(OpReplacer { to_replace: 0, value: 5 }.apply(101), 151);
        assert_eq!(OpOctal {}.apply(8), 10);
        assert_eq!(OpBksp {}.apply(123), 12);
    }
}
