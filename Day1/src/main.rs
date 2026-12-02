use std::{
    collections::HashMap,
    fs::File,
    io::{prelude::*, BufReader},
    path::Path,
};

fn lines_from_file(filename: impl AsRef<Path>) -> Vec<String> {
    let file = File::open(filename).expect("no such file");
    let buf = BufReader::new(file);
    buf.lines()
        .map(|l| l.expect("Could not parse line"))
        .collect()
}

fn main() -> Result<(), std::num::ParseIntError> {
    let file_path = "input.txt";
    println!("In file {}", file_path);

    let contents = lines_from_file(file_path);

    let numbers: Vec<i32> = contents
        .iter()
        .map(|s| s.trim().parse::<i32>())
        .collect::<Result<Vec<i32>, _>>()?;

    let mut counts: HashMap<i32, usize> = HashMap::new();
    for &n in &numbers {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut by_count: Vec<(i32, usize)> = counts.into_iter().collect();
    by_count.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let top_three: Vec<(i32, usize)> = by_count.into_iter().rev().take(3).collect();
    println!("Top three: {:?}", top_three);

    let mut multiplied_values = 1;
    for &(number, _count) in &top_three {
        multiplied_values *= number;
    }

    println!("Multiplied is: {:?}", multiplied_values);
    Ok(())
}
