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

    let matrix = to_character_matrix(&contents);
    
    let dimension = matrix.width();

    let mut num_squares = 0;
    for y in 0..dimension
    {
        for x in 0..dimension
        {
            if( matrix[y][x] == '#' )
            {
                //Find all the squares
                for bottom_left in y+1..dimension
                {
                    if( matrix[bottom_left][x] != '#' )
                    {
                        continue;
                    }

                    let distance_from_top_left = bottom_left - y;

                    if( x + distance_from_top_left >= dimension )
                    {
                        continue;
                    }

                    if( matrix[y][x+distance_from_top_left] == '#' && matrix[bottom_left][x+distance_from_top_left] == '#' )
                    {
                        //This is a square
                        println!("Square: {},{},{},{}", x, y, x + distance_from_top_left, y + distance_from_top_left);
                        num_squares = num_squares + 1;
                    }
                }

            }
        }
    }

    println!("Total number of squares: {:?}", num_squares);
    Ok(())
}

#[derive(Debug, Clone)]
struct CharacterMatrix {
    rows: Vec<Vec<char>>
}

impl std::ops::Index<usize> for CharacterMatrix {
    type Output = [char];

    fn index(&self, row: usize) -> &[char] {
        &self.rows[row]
    }
}

impl CharacterMatrix {
    fn item_at_row_column(&self, row: usize, col: usize) -> Option<char> {
        // `.get()` safely returns `None` if `row` is out of bounds
        self.rows.get(row)?.get(col).copied()
    }
    
    fn width(&self) -> usize {
        self.rows[0].len()
    }
    
    fn height(&self) -> usize {
        self.rows.len()
    }
}

fn to_character_matrix(lines: &Vec<String>) -> CharacterMatrix {
    let dimension = lines.len();
    let characterMatrix : CharacterMatrix = CharacterMatrix{ rows: lines.iter().map(|l| l.chars().collect()).collect() };
    return characterMatrix;
}
