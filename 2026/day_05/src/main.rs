use std::{collections::HashSet, fs};


type Instruction<'a> = (&'a str, u32, u32);


fn apply( value: u32, op: &Instruction ) -> (u32, bool) {
    let mut result = value;

    match op.0 {
        "d" => result = result * 10 + op.1,
        "bksp" => {
            if result < 10 {
                result = 0;
            }
            else {
                let mut value_str = result.to_string();
                value_str = value_str.split_at( value_str.len() - 1 ).0.to_string();

                result = value_str.parse::<u32>().unwrap();
            }
        },
        "oct" => {
            result = format!( "{result:o}" ).parse::<u32>().unwrap();
        },
        "->" => {
            let value_str = result.to_string().replace(
                &op.1.to_string(),
                &op.2.to_string()
            );

            result = value_str.parse::<u32>().unwrap();
        },
        "*" => {
            result *= op.1;
        },
        "/" => {
            result /= op.1;
        },
        _ => (),
    }

    if result > 9999 {
        return (value, true);
    }

    (result, false)
}


fn check_next_inst(
    value: u32,
    instructions: &Vec<Instruction>,
    results: &mut HashSet<u32>,
    current_depth: u32,
    max_depth: u32
) {
    for i in 0..instructions.len() {
        let inst = instructions[i];
        let result = apply( value, &inst );

        if result.1 {
            break;
        }

        // Nothing changed, no need to go deeper into recursion
        if result.0 == value {
            continue;
        }

        results.insert( result.0 );

        if max_depth == 0 || current_depth < max_depth {
            check_next_inst( result.0, instructions, results, current_depth + 1, max_depth );
        }
    }
}


fn main() {
    let content = fs::read_to_string( "input.txt" ).expect( "Failed to read file." );
    let items: Vec<&str> = content.trim().split( " " ).collect();
    let mut instructions: Vec<Instruction> = Vec::new();

    for item in items {
        let c: char = item.chars().nth( 1 ).unwrap();

        if item.contains( "oct" ) {
            instructions.push( ( "oct", 0, 0 ) );
        }
        else if item.contains( "bksp" ) {
            instructions.push( ( "bksp", 0, 0 ) );
        }
        else if item.contains( "->" ) {
            let to = item.chars().nth( 4 ).unwrap();
            instructions.push( ( "->", c.to_digit( 10 ).unwrap(), to.to_digit( 10 ).unwrap() ) );
        }
        else if item.contains( "*" ) {
            let digit = item.chars().nth( 2 ).unwrap().to_digit( 10 ).unwrap();
            instructions.push( ( "*", digit, 0 ) );
        }
        else if item.contains( "/" ) {
            let digit = item.chars().nth( 2 ).unwrap().to_digit( 10 ).unwrap();
            instructions.push( ( "/", digit, 0 ) );
        }
        else if c.is_digit( 10 ) {
            let digit = c.to_digit( 10 ).unwrap();
            instructions.push( ( "d", digit, 0 ) );
        }
    }

    let mut results: HashSet<u32> = HashSet::new();
    check_next_inst( 0, &instructions, &mut results, 1, 3 );

    let total = results.iter().fold( 0, |acc, v| acc + v );
    println!( "(Part 1) Sum: {}", total );
}
