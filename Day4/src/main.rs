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

    let mut total_instructions = 0;

    let mut computed_instructions = HashMap::<String,usize>::new();

    for line in &contents {
        println!("{}", line);

        if( computed_instructions.contains_key(line) ) {
            println!("Precomputed instructions: {:?}", computed_instructions[line]);
            total_instructions += computed_instructions[line];
            continue;
        }

        let num_instructions = compute_num_instructions( line );

        println!("Instructions needed: {:?}", num_instructions);

        computed_instructions.insert( line.clone(), num_instructions );

        total_instructions += num_instructions;
    }

    println!("Total instructions: {:?}", total_instructions);
    Ok(())
}

fn compute_num_instructions(line: &String) -> usize {
    let length = line.len();

    for n in 1..= length {
        let codes = create_codes( n );

        if( any_codes_work( &codes, line ) )
        {
            return n;
        }
    }
    return 0;
}

fn any_codes_work(codes: &Vec<String>, line: &String) -> bool {

    for code in codes {
        if( does_code_work( code, line ) )
        {
            return true;
        }
    }

    return false;
}

fn does_code_work(code: &String, line: &String) -> bool {
    // if code == "rgb" {
    //     println!("code: {:?}", code);
    // }

    let line_lenth = line.len();
    let code_len = code.len();

    let repeats_needed = line_lenth / code_len + 1;
    let code_repeated  = code.repeat( repeats_needed ).chars().collect::<Vec<char>>();
    let line_chars = line.chars().collect::<Vec<char>>();

    for i in 0..line_lenth
    {
        if( line_chars[i] == '?' )
        {
            continue;
        }
        if( code_repeated[i] == line_chars[i] )
        {
            continue;
        }

        return false;
    }

    println!("code that matches: {:?}", code);

    return true;
}

fn create_codes(num_letters: usize) -> Vec<String>
{
    let letters = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut codes: Vec<String> = Vec::new();
    for letter in letters.iter() {
        let new_code : String = letter.to_string();

        codes.push( new_code );
    }

    for i in 1..num_letters {
        let mut combinations: Vec<String> = Vec::new();

        while( !codes.is_empty() )
        {
            let item = codes.remove( 0 );

            for letter in letters.iter() {
                let mut new_code : String = item.clone();
                new_code.push( letter.clone() );

                combinations.push( new_code );
            }
        }

        codes = combinations;
    }

    return codes;
}
