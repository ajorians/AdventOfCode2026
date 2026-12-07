use std::{
    collections::HashMap,
    fs::File,
    io::{prelude::*, BufReader},
    path::Path,
};
use std::ops::Index;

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

    let buttons = convert_to_buttons(&contents);

    let button_combinations : Vec<ButtonCombination> = compute_combinations( buttons );

    let combination_values : HashMap<i32, ButtonCombination> = calculate_values( button_combinations );

    let mut sorted_values: Vec<(i32, ButtonCombination)> = combination_values.into_iter().collect();
    sorted_values.sort_by(|a, b| a.0.cmp(&b.0));

    let mut sum = 0;
    for combination_value in sorted_values {
        println!( "Combination: {:?} from: {:?}", combination_value.0, combination_value.1 );
        sum += combination_value.0;
    }

    println!("Sum of numbers: {:?}", sum);
    Ok(())
}

#[derive(Debug, Clone)]
struct Button {
    text: String
}

fn convert_to_buttons(lines: &Vec<String>) -> Vec<Button> {
    let mut buttons: Vec<Button> = Vec::new();

    for line in lines {
        let buttons_text : Vec<String> = line.split_whitespace().map(String::from).collect();

        for button_text in buttons_text {
            let button : Button = Button{ text: button_text };
            buttons.push( button );
        }
    }

    return buttons;
}

#[derive(Debug, Clone)]
struct ButtonCombination {
    buttonPresses: Vec<Button>
}

fn compute_combinations(buttons: Vec<Button>) -> Vec<ButtonCombination> {
    let mut result : Vec<ButtonCombination> = Vec::new();

    // let combination : ButtonCombination = ButtonCombination{
    //     buttonPresses: vec![Button{text: "[9]".to_string()}, Button{text: "[1->9]".to_string()}, Button{text: "[bksp]".to_string()}],
    // };
    // result.push(combination);

    let no_button_pressed_combination : ButtonCombination = ButtonCombination { buttonPresses: vec![] };
    result.push(no_button_pressed_combination);

    for level_deep in 0..3
    {
        let prior_combinations = result.clone();

        for combination in prior_combinations.iter()
        {
            for button in buttons.iter() {
                let mut buttons : Vec<Button> = combination.buttonPresses.clone();
                buttons.push( button.clone() );
                let combination: ButtonCombination = ButtonCombination { buttonPresses: buttons };
                result.push(combination);
            }
        }
    }

    return result;
}

fn calculate_values(button_combinations: Vec<ButtonCombination>) -> HashMap<i32, ButtonCombination> {
    let mut result : HashMap<i32, ButtonCombination> = HashMap::new();

    for combination in button_combinations.iter()
    {
        let mut current_value : i32 = 0;

        for button_pressed in combination.buttonPresses.iter()
        {
            let text : String = button_pressed.text.clone();

            assert!( text.starts_with("[") && text.ends_with("]") );

            let inner_text : String = button_pressed.text[1..text.len() - 1].to_owned();

            let is_all_digits = !inner_text.is_empty() && inner_text.chars().all(|c| c.is_ascii_digit());

            if( is_all_digits )
            {
                let value : i32 = inner_text.parse().unwrap();

                if( current_value == 0 )
                {
                    current_value = value;
                }
                else {
                    current_value = current_value * 10 + value;
                }
            }
            else if( inner_text.starts_with( "*" ) ){
                let value : i32 = inner_text[1..].parse().unwrap();

                current_value = current_value * value;
            }
            else if( inner_text.starts_with( "/" ) ){
                let value : i32 = inner_text[1..].parse().unwrap();

                current_value = current_value / value;
            }
            else if( inner_text.contains( "->" ) ){
                if let Some((left, right)) = inner_text.split_once("->")
                {
                    let mut current_value_as_string = current_value.to_string();
                    current_value_as_string = current_value_as_string.replace(left, right);
                    current_value = current_value_as_string.parse().unwrap();
                }
                else {
                    println!("No longer has ->");
                }
            }
            else if( inner_text == "oct" ){
                let oct = format!("{current_value:o}");
                current_value = oct.parse().unwrap();
            }
            else if( inner_text == "bksp" ){
                let mut current_value_as_string : String = current_value.to_string();
                current_value_as_string = current_value_as_string[0..current_value_as_string.len() - 1].to_owned();
                if( current_value_as_string.is_empty() )
                {
                    current_value_as_string = "0".parse().unwrap();
                }
                current_value = current_value_as_string.parse().unwrap();
            }
            else {
                println!("Unknown button pressed");
            }
        }

        if( result.contains_key( &current_value ) )
        {
            //println!("Already has this value");
            continue;
        }
        else {
            result.insert( current_value, combination.clone());
        }
    }

    return result;
}