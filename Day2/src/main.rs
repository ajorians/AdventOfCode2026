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
    let letters: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut position = 0;
    let mut total_spots_moved = 0;

    for line in &contents {
        for letter in line.chars() {
            print!("{}", letter);

            while( true )
            {
                position += 1;
                total_spots_moved += 1;
                if( position >= letters.len() )
                {
                    position = 0;
                }

                let ch = letters[position];
                if( ch == letter )
                {
                    break;
                }
            }

        }
    }

    println!("Total spots moved is: {:?}", total_spots_moved);
    Ok(())
}
