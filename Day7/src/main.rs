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

    let locations : HashMap<String, Location> = create_locations( contents );


    println!("Shovel is at : {:?},{:?}", 0, 0);
    Ok(())
}

#[derive(Debug, Clone)]
struct Point {
    X : i32,
    Y : i32,
}

#[derive(Debug, Clone)]
struct RelativeLocation {
    XDelta : i32,
    YDelta : i32,
}

#[derive(Debug, Clone)]
struct BetweenTwoItems {
    Item1 : String,
    Item2 : String,
}

#[derive(Debug, Clone)]
struct Location {
    Point : Option<Point>,
    RelativeLocation : Option<RelativeLocation>,
    BetweenTwoItems : Option<BetweenTwoItems>,
}

fn create_locations(contents: Vec<String>) -> HashMap<String, Location> {
    for line in contents
    {
        let rePoint = Regex::new(r"(?<item>.+) is at (?<x>\d+),(?<y>\d+)").unwrap();

        //let captures = re.captures(&buttonsText).unwrap()
        if( rePoint.is_match(&*line))
        {

        }
    }

    todo!()
}
