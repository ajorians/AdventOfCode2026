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

    let mut seed = 2026;
    for line in contents {
        run_line(&mut seed, &line);
        println!("Line: {} -> {:?}", line, seed );
    }

    println!("Location ID: {:?}", seed);
    Ok(())
}

fn run_line(acc: &mut i64, line: &String) {
    if( !condition_check(acc.clone(), line.clone()) )
    {
        return;
    }

    let reStatement = Regex::new(r"([a-zA-Z_]\w*)\s*=\s*(?<left>[a-zA-Z_]\w*|-?\d+)\s*(?<op>[+\-])\s*(?<right>[a-zA-Z_]\w*|-?\d+)").unwrap();
    if let Some(captures) = reStatement.captures(&line)
    {
        let left = captures["left"].to_string();
        let op = captures["op"].to_string();
        let right = captures["right"].to_string();

        let l =
            {
                if left == "acc" { acc.clone() } else { left.parse::<i64>().unwrap() }
            };

        let r =
            {
                if right == "acc" { acc.clone() } else { right.parse::<i64>().unwrap() }
            };

        let new_acc =
            {
                if op == "+"
                {
                    l + r
                }
                else { l - r }
            };

        *acc = new_acc;
    }
    else {
        println!("Unknown statement: {}", line);
    }
}

fn condition_check(acc: i64, line: String) -> bool {
    let reCondition = Regex::new(r"if\s+(?<left>[a-zA-Z_]\w*|-?\d+)\s*(?<operator>[<>])\s*(?<right>[a-zA-Z_]\w*|-?\d+)").unwrap();

    if let Some(captures) = reCondition.captures(&line)
    {
        let left = captures["left"].to_string();
        let op = captures["operator"].to_string();
        let right = captures["right"].to_string();

        let l =
            {
                if left == "acc" { acc } else { left.parse::<i64>().unwrap() }
            };

        let r =
            {
                if right == "acc" { acc } else { right.parse::<i64>().unwrap() }
            };

        if op == "<"
        {
            return l < r
        }
        else {
            return l > r
        }
    }

    return true;
}



