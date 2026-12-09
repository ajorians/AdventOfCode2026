use std::{
    collections::HashMap,
    fs::File,
    io::{prelude::*, BufReader},
    path::Path,
};
use regex::Regex;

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

    let first_three: Vec<String> = contents.iter().take(3).cloned().collect();
    let first_line: String = first_three[0].clone();
    let second_line: String = first_three[1].clone();
    let third_line: String = first_three[2].clone();

    let reSeed = Regex::new(r"Seed: (?<seed>.+)").unwrap();
    let captures = reSeed.captures(&first_line).unwrap();
    let seed : String = captures["seed"].to_string();

    let rePassStart = Regex::new(r"Password start: (?<start>.+)").unwrap();
    let capturesPassStart = rePassStart.captures(&second_line).unwrap();
    let password_start : i32 = capturesPassStart["start"].to_string().parse()?;

    let rePassLength = Regex::new(r"Password length: (?<length>.+)").unwrap();
    let capturesPassLength = rePassLength.captures(&third_line).unwrap();
    let password_length: i32 = capturesPassLength["length"].to_string().parse()?;

    let password : String = compute_password( seed, password_start, password_length );

    println!("password is: {:?}", password);
    Ok(())
}

fn substr(s: &str, start: usize, len: usize) -> String {
    s.chars().skip(start).take(len).collect()
}

fn compute_password(seed: String, password_start: i32, password_length: i32) -> String {
    let mut extended_seed : String = seed.clone();
    let desired_length : usize = (password_start + password_length) as usize;

    let mut step_number = 0;
    while( extended_seed.len() < desired_length )
    {
        step_number += 1;

        let start_copy_index = step_number-1;
        let num_chars_copy = step_number;
        
        let slice : String = substr(&extended_seed, start_copy_index, num_chars_copy);

        let reversed_slice = slice.chars().rev().collect::<String>();

        extended_seed += &reversed_slice;
        println!("Extended: {} after step: {}", extended_seed, step_number);
    }

    let password : String = substr( &extended_seed, (password_start - 1) as usize, password_length as usize );

    return password;
}

