

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("C:\\Programming\\adventofcode\\day1\\input.txt").expect("Failed to open file");
    let reader = BufReader::new(file);

    let lines: Vec<String> = reader
        .lines()
        .map(|line| line.expect("Failed to read line"))
        .collect();

    let mut counts: HashMap<String, i32> = HashMap::new();

    for line in lines {
        let count = counts.entry(line).or_insert(0);
        *count += 1;
    }

    let mut sorted: Vec<(&String, &i32)>  = counts.iter().collect();

    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let top_3: Vec<&String> = sorted
        .iter()
        .take(3)
        .map(|(key, _)| *key)
        .collect();

    let result_top: i32 = top_3
        .iter()
        .map(|key| key.parse::<i32>().expect("Invalid integer"))
        .product();

    sorted.sort_by(|a, b| a.1.cmp(b.1));

    let bottom_3: Vec<&String> = sorted
        .iter()
        .take(3)
        .map(|(key, _)| *key)
        .collect();

    let result_bottom: i32 = bottom_3
        .iter()
        .map(|key| key.parse::<i32>().expect("Invalid integer"))
        .product();

    println!("Top 3 values: {:?}", top_3);
    println!("Product of top 3 values: {:?}", result_top);
    println!("Bottom 3 values: {:?}", bottom_3);
    println!("Product of bottom 3 values: {:?}", result_bottom);
}
