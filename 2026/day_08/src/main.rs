use std::fs;


fn main() {
    let content = fs::read_to_string( "input.txt" ).expect( "Failed to read file." );
    let lines = content.trim().split( "\n" ).collect::<Vec<&str>>();

    let seed = lines[0].split( ": " ).last().unwrap();
    let mut start = lines[1].split( ": " ).last().unwrap().parse::<usize>().unwrap() - 1;
    let length = lines[2].split( ": " ).last().unwrap().parse::<usize>().unwrap();

    let mut word = String::from( seed );
    let mut i = 1;

    loop {
        if word.len() >= start + length {
            let end = start + length;
            word = String::from( &word[start..end] );
            break;
        }

        let subword = &word[0..i].chars().rev().collect::<String>();
        word = String::from( &word[1..] ) + subword;

        start -= 1;
        i += 1;
    }

    println!( "(Part 1) {}", word );
}
