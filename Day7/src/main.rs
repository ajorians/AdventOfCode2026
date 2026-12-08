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

    let ptShovel : Point = find_item( &locations, "SHOVEL".to_string() );

    println!("Shovel is at : {:?},{:?}", ptShovel.X, ptShovel.Y);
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
    Spot : String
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
    let mut locations = HashMap::new();
    let rePoint = Regex::new(r"(?<item>.+) is at (?<x>\d+),(?<y>\d+)").unwrap();
    let reRelativeLocation = Regex::new(r"(?<item>.+) is (?<x>.\d+),(?<y>.\d+) from (?<spot>.+)").unwrap();
    let reBetween = Regex::new( r"(?<item>.+) is between (?<item1>.+) and (?<item2>.+)").unwrap();

    for line in contents
    {
        if let Some(captures) = rePoint.captures(&line)
        {
            let point = Point {
                X: captures["x"].parse().unwrap(),
                Y: captures["y"].parse().unwrap(),
            };
            locations.insert(
                captures["item"].to_string(),
                Location { Point: Some(point), RelativeLocation: None, BetweenTwoItems: None },
            );
        }
        else if let Some(captures) = reRelativeLocation.captures(&line)
        {
            let relativeLocation = RelativeLocation {
                XDelta: captures["x"].parse().unwrap(),
                YDelta: captures["y"].parse().unwrap(),
                Spot: captures["spot"].to_string(),
            };
            locations.insert(
                captures["item"].to_string(),
                Location { Point: None, RelativeLocation: Some(relativeLocation), BetweenTwoItems: None },
            );
        }
        else if let Some(captures) = reBetween.captures(&line)
        {
            let between = BetweenTwoItems {
                Item1: captures["item1"].parse().unwrap(),
                Item2: captures["item2"].parse().unwrap(),
            };
            locations.insert(
                captures["item"].to_string(),
                Location { Point: None, RelativeLocation: None, BetweenTwoItems: Some( between ) },
            );
        }
    }

    locations
}

fn find_item(itemsMap: &HashMap<String, Location>, item: String) -> Point {
    let mut pt : Point = Point{ X: 0, Y: 0 };

    let location = itemsMap.get(&item).unwrap().clone();
    if( location.Point.is_some() )
    {
        pt = location.Point.unwrap();
    }
    else if( location.RelativeLocation.is_some() )
    {
        let relativeLocation = location.RelativeLocation.unwrap();
        pt = find_item(itemsMap, relativeLocation.Spot);
        pt = Point{ X: pt.X + relativeLocation.XDelta, Y: pt.Y + relativeLocation.YDelta };
    }
    else if( location.BetweenTwoItems.is_some() )
    {
        let betweenLocation = location.BetweenTwoItems.unwrap();
        let ptA = find_item(itemsMap, betweenLocation.Item1);
        let ptB = find_item(itemsMap, betweenLocation.Item2);
        pt = Point{ X: (ptA.X + ptB.X)/2, Y: (ptA.Y + ptB.Y)/2 };
    }
    else {
        println!("Item {} not found", item);
    }

    return pt;
}
