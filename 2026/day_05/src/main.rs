use std::{collections::{HashSet}, fs, time::Instant};


type Instruction<'a> = (&'a str, u32, u32);


fn apply( value: &u32, op: &Instruction ) -> u32 {
    let mut result = *value;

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
            // dec and oct are identical for positive values < 8
            if result >= 8 {
                result = format!( "{result:o}" ).parse::<u32>().unwrap();
            }
        },
        "->" => {
            if result == op.1 {
                result = op.2;
            }
            else {
                let value_str = result.to_string().replace(
                    &op.1.to_string(),
                    &op.2.to_string()
                );

                result = value_str.parse::<u32>().unwrap();
            }
        },
        "*" => {
            result *= op.1;
        },
        "/" => {
            result /= op.1;
        },
        _ => (),
    }

    if result < 10_000 { result } else { 0 }
}


fn check_depth(
    value_path: &Vec<u32>,
    instructions: &Vec<Instruction>,
    results: &mut HashSet<u32>,
) -> HashSet<u32> {
    let last_value = value_path.last().unwrap();
    let mut check_next = HashSet::new();

    for i in 0..instructions.len() {
        let inst = instructions[i];
        let result = apply( last_value, &inst );

        // Nothing changed, no need to go deeper into recursion
        if result == *last_value {
            continue;
        }

        check_next.insert( result );

        results.insert( result );
    }

    return check_next;
}


fn check_next_inst(
    value_path: &Vec<u32>,
    instructions: &Vec<Instruction>,
    results: &mut HashSet<u32>,
    current_depth: u32,
    max_depth: &u32,
) {
    let check_next = check_depth( value_path, instructions, results );

    if current_depth < *max_depth {
        for next in check_next {
            let mut new_path = value_path.clone();
            new_path.push( next );

            check_next_inst( &new_path, instructions, results, current_depth + 1, max_depth );
        }
    }
}


fn check_part2( instructions: &Vec<Instruction>, results: &mut HashSet<u32> ) {
    let mut stack: Vec<u32> = vec![0];

    while !stack.is_empty() {
        let value = stack.pop().unwrap();
        results.insert( value );

        for op in instructions {
            let result = apply( &value, &op );

            if !results.contains( &result ) && !stack.contains( &result ) {
                stack.push( result );
            }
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

    let mut start = Instant::now();
    let mut results: HashSet<u32> = HashSet::new();
    check_next_inst( &vec![0], &instructions, &mut results, 1, &3 );

    let total = results.iter().fold( 0, |acc, v| acc + v );
    println!( "(Part 1) Sum: {} ({} ms)", total, start.elapsed().as_millis() );

    start = Instant::now();
    let mut results_part2: HashSet<u32> = HashSet::new();
    check_part2( &instructions, &mut results_part2 );

    let total_part2 = results_part2.iter().fold( 0, |acc, v| acc + v );
    println!( "(Part 2) Sum: {} ({} ms)", total_part2, start.elapsed().as_millis() );
}
