use std::fs;

fn main() {
    let content = fs::read_to_string( "input.txt" ).expect( "Failed to read file." );
    let lines: Vec<&str> = content.trim().split( "\n" ).collect();

    let mut rows: Vec<Vec<usize>> = Vec::new();

    for line in lines {
        let mut row: Vec<usize> = Vec::new();

        for ( x, c ) in line.chars().enumerate() {
            if c == '#' {
                row.push( x );
            }
        }

        rows.push( row );
    }

    let mut square_counter = 0;
    let num_rows = rows.len();

    for y in 0..( num_rows - 1 ) {
        let row = &rows[y];
        let row_length = row.len();

        for ( i, x ) in row.iter().enumerate() {
            if i == row_length - 1 {
                break;
            }

            for j in ( i + 1 )..row_length {
                let next_x = row[j];
                let size = next_x - x;

                if y + size > num_rows - 1 {
                    continue;
                }

                let target_row = &rows[y + size];

                if target_row.contains( &x ) && target_row.contains( &next_x ) {
                    square_counter += 1;
                }
            }
        }
    }

    println!( "(Part 1) There are {} squares", square_counter );
}
