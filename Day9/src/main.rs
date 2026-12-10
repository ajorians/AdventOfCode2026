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

    let mut board = build_board( contents );

    let mut made_change : bool = false;
    while( true )
    {
        made_change = false;

        let height = board.rows.len();
        let width = board.rows[0].len();

        for x in 0..width
        {
            for y in 0..height
            {
                let ch = board.rows[y][x];

                if( ch != '.')
                {
                    continue;
                }

                let possiblilties = find_possiblities( &board, x, y);

                if( possiblilties.len() == 1 )
                {
                    board.rows[y][x] = possiblilties.first().unwrap().clone();
                    //println!("Changing at {},{}", x, y);
                    //print_board( &board );
                    made_change = true;
                }
            }
        }

        if( made_change == false )
        {
            break;
        }
    }

    //let examine = find_possiblities( &board, 0, 1 );

    let mut total_cost : usize = 0;
    {
        let height = board.rows.len();
        let width = board.rows[0].len();

        for x in 0..width
        {
            for y in 0..height
            {
                let ch = board.rows[y][x];

                let cost =
                    {
                        if ch == '|'
                        {
                            2
                        }
                        else if ch == '-'
                        {
                            3
                        }
                        else if ch == 'F'
                        {
                            5
                        }
                        else if ch == '7'
                        {
                            7
                        }
                        else if ch == 'L'
                        {
                            11
                        }
                        else if ch == 'J'
                        {
                            13
                        }
                        else { 0 }
                    };

                let multiplied_cost = cost * (1 + y as usize + (x * 1000) as usize);
                total_cost += multiplied_cost;
            }
        }
    }

    println!("Microseconds: {:?}", total_cost);
    Ok(())
}

fn find_possiblities(board: &Board, x: usize, y: usize) -> Vec<char> {
    let height = board.rows.len();
    let width = board.rows[0].len();

    let chAbove : Option<char> =
        if y > 0 { Some(board.rows[y - 1][x]) } else { None };

    let chBelow : Option<char> =
        if y < height - 1 { Some(board.rows[y + 1][x]) } else { None };

    let chLeft : Option<char> =
        if x > 0 { Some(board.rows[y][x - 1]) } else { None };

    let chRight : Option<char> =
        if x < width - 1 { Some(board.rows[y][x + 1]) } else { None };

    let mut possibilites = vec!['J', '7', 'F', 'L', '-', '|'];

    if( chLeft == None )
    {
        remove_letters( &mut possibilites, vec!['J', '7', '-']);
    }
    if( chAbove == None )
    {
        remove_letters( &mut possibilites, vec!['J', 'L', '|']);
    }
    if( chRight == None )
    {
        remove_letters( &mut possibilites, vec!['F', 'L', '-']);
    }
    if( chBelow == None )
    {
        remove_letters( &mut possibilites, vec!['F', '7', '|']);
    }

    if( chLeft == Some( 'J' ) || chLeft == Some( '7' ) || chLeft == Some( '#' ) || chLeft == Some( '|' ))
    {
        remove_letters( &mut possibilites, vec!['J', '7', '-']);
    }
    if( chAbove == Some( 'J' ) || chAbove == Some( 'L' )  || chAbove == Some( '#' ) || chAbove == Some( '-' ))
    {
        remove_letters( &mut possibilites, vec!['J', 'L', '|']);
    }
    if( chRight == Some( 'F' ) || chRight == Some( 'L' )  || chRight == Some( '#' ) || chRight == Some( '|' ) )
    {
        remove_letters( &mut possibilites, vec!['F', 'L', '-']);
    }
    if( chBelow == Some( '7' ) || chBelow == Some( 'F' )  || chBelow == Some( '#' ) || chBelow == Some( '-' ))
    {
        remove_letters( &mut possibilites, vec!['F', '7', '|']);
    }

    if( chLeft == Some( 'F' ) || chLeft == Some( 'L' ) || chLeft == Some( '-' ))
    {
        remove_letters( &mut possibilites, vec!['F', 'L', '|']);
    }
    if( chAbove == Some( 'F' ) || chAbove == Some( '7' )  || chAbove == Some( '|' ))
    {
        remove_letters( &mut possibilites, vec!['F', '7', '-']);
    }
    if( chRight == Some( 'J' ) || chRight == Some( '7' )  || chRight == Some( '-' ))
    {
        remove_letters( &mut possibilites, vec!['J', '7', '|']);
    }
    if( chBelow == Some( 'J' ) || chBelow == Some( 'L' )  || chBelow == Some( '|' ))
    {
        remove_letters( &mut possibilites, vec!['J', 'L', '-']);
    }

    if( chLeft == Some( 'F' ) || chLeft == Some( 'L' )|| chLeft == Some( '-' ) ) && ( chRight == Some( 'J' ) ||  chRight == Some( '7' ) ||  chRight == Some( '-' ))
    {
        remove_letters( &mut possibilites, vec!['F', '7', '|', 'J', 'L']);
    }

    if( chAbove == Some( 'F' ) || chAbove == Some( '7' )|| chAbove == Some( '|' ) ) && ( chBelow == Some( 'J' ) ||  chBelow == Some( 'L' ) ||  chBelow == Some( '|' ))
    {
        remove_letters( &mut possibilites, vec!['F', '7', '-', 'J', 'L']);
    }

    return possibilites;
}

fn remove_letters(collection: &mut Vec<char>, items_to_remove: Vec<char>) {
    for item in items_to_remove {
        collection.retain(|&c| c != item);
    }
}

fn print_board(board: &Board) {
    for row in board.rows.iter() {
        println!("{:?}", row);
    }
    println!("----------------");
}

#[derive(Debug, Clone)]
struct Board {
    rows: Vec<Vec<char>>
}

impl std::ops::Index<usize> for Board {
    type Output = [char];

    fn index(&self, row: usize) -> &[char] {
        &self.rows[row]
    }
}

fn build_board(lines: Vec<String>) -> Board {
    Board {
        rows: lines.into_iter().map(|s| s.chars().collect()).collect(),
    }
}


