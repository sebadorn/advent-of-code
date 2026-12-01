use std::{collections::{HashMap}, fs};


fn main() {
    let content = fs::read_to_string( "input.txt" ).expect( "Failed to read file." );
    let lines: Vec<&str> = content.trim().split( "\n" ).collect();

    let mut most_common = HashMap::<i32, i32>::new();

    for line in lines {
        let id = line.parse::<i32>().unwrap();
        *most_common.entry( id ).or_insert( 0 ) += 1;
    }

    let mut sorted: Vec<(&i32, &i32)> = most_common.iter().collect();
    sorted.sort_by( |a, b| b.1.cmp( a.1 ) );

    let part1 = sorted.first_chunk::<3>().unwrap().iter().fold( 1, |acc, e| acc * e.0 );
    let part2 = sorted.last_chunk::<3>().unwrap().iter().fold( 1, |acc, e| acc * e.0 );

    println!( "(Part 1) {}", part1 );
    println!( "(Part 2) {}", part2 );
}
