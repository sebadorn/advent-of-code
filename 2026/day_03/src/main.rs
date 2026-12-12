use std::fs;


fn parse_rows( lines: &Vec<&str> ) -> Vec<Vec<usize>> {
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

    rows
}


fn count_squares( rows: &Vec<Vec<usize>> ) -> u32 {
    let mut counter = 0;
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
                    counter += 1;
                }
            }
        }
    }

    counter
}


fn find_candidates_2nd( rows: &Vec<Vec<usize>>, y: &usize, x: &usize ) -> Vec<(usize, usize)> {
    let mut list = vec![];

    for j in *y..rows.len() {
        let row = rows[j].clone();

        for next_x in row {
            if next_x > *x {
                list.push( ( next_x, j ) );
            }
        }
    }

    list
}


fn count_with_rotated_squares( rows: &Vec<Vec<usize>> ) -> u32 {
    let mut counter = 0;
    let num_rows = rows.len();

    for y in 0..( num_rows - 1 ) {
        let row = &rows[y];

        // First corner to start checking from
        for x in row {
            // Find second corner in area to right and bottom
            // (including same row, but not column)
            let candidates_2nd = find_candidates_2nd( rows, &y, &x );

            for c in candidates_2nd {
                let size_x = c.0 - x;
                let size_y = c.1 - y;

                // Find third corner in area to left and bottom (including
                // same column, but not row) matching the square size
                let check_row_3rd = c.1 + size_x;

                if check_row_3rd >= num_rows || c.0 < size_y {
                    continue;
                }

                let target_row_3rd = &rows[check_row_3rd];
                let x_3rd = c.0 - size_y;

                if target_row_3rd.contains( &x_3rd ) {
                    // Find fourth corner in area to left and top
                    // (including same row, but not column)
                    if check_row_3rd < size_y || x_3rd < size_x {
                        continue;
                    }

                    let target_row_4th = &rows[check_row_3rd - size_y];
                    let x_4th = x_3rd - size_x;

                    if target_row_4th.contains( &x_4th ) {
                        counter += 1;
                    }
                }
            }
        }
    }

    counter
}


fn main() {
    let content = fs::read_to_string( "input.txt" ).expect( "Failed to read file." );
    let lines: Vec<&str> = content.trim().split( "\n" ).collect();
    let rows = parse_rows( &lines );

    let num_squares = count_squares( &rows );
    println!( "(Part 1) There are {} squares", num_squares );

    let num_rot_squares = count_with_rotated_squares( &rows );
    println!( "(Part 2) Including rotated squares, there are {} squares", num_rot_squares );
}
