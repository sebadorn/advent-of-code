use std::{collections::HashSet, fs};


#[derive(Eq, Hash, PartialEq)]
enum Tile {
    AboveToLeft,
    AboveToRight,
    BelowToLeft,
    BelowToRight,
    Damaged,
    Horizontal,
    Obstructed,
    Vertical,
}


type Grid = Vec<Vec<Tile>>;


fn parse_grid( lines: &Vec<&str> ) -> Grid {
    let mut grid = vec![];

    for line in lines {
        let mut row = vec![];

        for c in line.chars() {
            let tile = match c {
                '.' => Tile::Damaged,
                '#' => Tile::Obstructed,
                '|' => Tile::Vertical,
                '-' => Tile::Horizontal,
                'J' => Tile::AboveToLeft,
                'L' => Tile::AboveToRight,
                '7' => Tile::BelowToLeft,
                'F' => Tile::BelowToRight,
                _ => panic!( "Unknown tile: {c}" ),
            };
            row.push( tile );
        }

        grid.push( row );
    }

    grid
}


fn repair_grid( grid: &mut Grid ) -> bool {
    let mut changed = false;
    let grid_length =  grid.len();

    // Proceed from the outer layer deeper into the center
    let mut t = 0;

    while t < grid_length / 2 {
        let shorter_length = grid_length - t;

        // Start with the corners
        // top left
        {
            let corner_y = t;
            let corner_x = t;

            if repair_tile( grid, &corner_y, &corner_x, &grid_length ) {
                changed = true;
            }
        }
        // top right
        {
            let corner_y = t;
            let corner_x = shorter_length - 1;

            if repair_tile( grid, &corner_y, &corner_x, &grid_length ) {
                changed = true;
            }
        }
        // bottom left
        {
            let corner_y = shorter_length - 1;
            let corner_x = t;

            if repair_tile( grid, &corner_y, &corner_x, &grid_length ) {
                changed = true;
            }
        }
        // bottom right
        {
            let corner_y = shorter_length - 1;
            let corner_x = shorter_length - 1;

            if repair_tile( grid, &corner_y, &corner_x, &grid_length ) {
                changed = true;
            }
        }

        for y in t..shorter_length {
            if y == t || y == shorter_length - 1 {
                for x in t..shorter_length {
                    if repair_tile( grid, &y, &x, &grid_length ) {
                        changed = true;
                    }
                }
            }
            else {
                if
                    repair_tile( grid, &y, &t, &grid_length ) ||
                    repair_tile( grid, &y, &( &shorter_length - 1 ), &grid_length )
                {
                    changed = true;
                }
            }
        }

        t += 1;
    }

    changed
}


fn repair_tile( grid: &mut Grid, y: &usize, x: &usize, grid_length: &usize ) -> bool {
    let tile = &grid[*y][*x];

    if *tile != Tile::Damaged {
        return false;
    }

    let mut candidates = HashSet::from( [
        Tile::AboveToLeft,
        Tile::AboveToRight,
        Tile::BelowToLeft,
        Tile::BelowToRight,
        Tile::Horizontal,
        Tile::Vertical,
    ] );

    let tile_above = if *y == 0 { &Tile::Obstructed } else { &grid[*y - 1][*x] };
    let tile_below = if *y == grid_length - 1 { &Tile::Obstructed } else { &grid[*y + 1][*x] };
    let tile_left = if *x == 0 { &Tile::Obstructed } else { &grid[*y][*x - 1] };
    let tile_right = if *x == grid_length - 1 { &Tile::Obstructed } else { &grid[*y][*x + 1] };

    let can_go_up = !is_above_blocked( &tile_above );
    let can_go_down = !is_below_blocked( &tile_below );
    let can_go_left = !is_left_blocked( &tile_left );
    let can_go_right = !is_right_blocked( &tile_right );

    if !can_go_up {
        candidates.remove( &Tile::AboveToLeft );
        candidates.remove( &Tile::AboveToRight );
        candidates.remove( &Tile::Vertical );
    }

    if !can_go_down {
        candidates.remove( &Tile::BelowToLeft );
        candidates.remove( &Tile::BelowToRight );
        candidates.remove( &Tile::Vertical );
    }

    if !can_go_left {
        candidates.remove( &Tile::AboveToLeft );
        candidates.remove( &Tile::BelowToLeft );
        candidates.remove( &Tile::Horizontal );
    }

    if !can_go_right {
        candidates.remove( &Tile::AboveToRight );
        candidates.remove( &Tile::BelowToRight );
        candidates.remove( &Tile::Horizontal );
    }

    if candidates.len() == 1 {
        grid[*y][*x] = candidates.into_iter().next().unwrap();

        return true;
    }

    if candidates.len() > 1 {
        let must_go_up = tile_above == &Tile::Vertical || tile_above == &Tile::BelowToLeft || tile_above == &Tile::BelowToRight;
        let must_go_down = tile_below == &Tile::Vertical || tile_below == &Tile::AboveToLeft || tile_below == &Tile::AboveToRight;
        let must_go_left = tile_left == &Tile::Horizontal || tile_left == &Tile::AboveToRight || tile_left == &Tile::BelowToRight;
        let must_go_right = tile_right == &Tile::Horizontal || tile_right == &Tile::AboveToLeft || tile_right == &Tile::BelowToLeft;

        let mut value = Tile::Damaged;

        if must_go_up && must_go_down {
            value = Tile::Vertical;
        }
        else if must_go_up && must_go_left {
            value = Tile::AboveToLeft;
        }
        else if must_go_up && must_go_right {
            value = Tile::AboveToRight;
        }
        else if must_go_down && must_go_left {
            value = Tile::BelowToLeft;
        }
        else if must_go_down && must_go_right {
            value = Tile::BelowToRight;
        }
        else if must_go_left && must_go_right {
            value = Tile::Horizontal;
        }

        let has_changed = value != Tile::Damaged;

        grid[*y][*x] = value;

        return has_changed;
    }

    false
}


fn is_above_blocked( tile: &Tile ) -> bool {
    tile == &Tile::Obstructed ||
    tile == &Tile::AboveToLeft ||
    tile == &Tile::AboveToRight ||
    tile == &Tile::Horizontal
}


fn is_below_blocked( tile: &Tile ) -> bool {
    tile == &Tile::Obstructed ||
    tile == &Tile::BelowToLeft ||
    tile == &Tile::BelowToRight ||
    tile == &Tile::Horizontal
}


fn is_left_blocked( tile: &Tile ) -> bool {
    tile == &Tile::Obstructed ||
    tile == &Tile::AboveToLeft ||
    tile == &Tile::BelowToLeft ||
    tile == &Tile::Vertical
}


fn is_right_blocked( tile: &Tile ) -> bool {
    tile == &Tile::Obstructed ||
    tile == &Tile::AboveToRight ||
    tile == &Tile::BelowToRight ||
    tile == &Tile::Vertical
}


fn calculate_time( grid: &Grid ) -> usize {
    let mut sum = 0;

    for ( y, row ) in grid.iter().enumerate() {
        for ( x, tile ) in row.iter().enumerate() {
            let base = match tile {
                Tile::AboveToLeft => 13,
                Tile::AboveToRight => 11,
                Tile::BelowToLeft => 7,
                Tile::BelowToRight => 5,
                Tile::Horizontal => 3,
                Tile::Vertical => 2,
                Tile::Damaged => 0,
                Tile::Obstructed => 0,
            };

            sum += base * ( 1 + y + x * 1000 );
        }
    }

    sum
}


#[allow(unused)]
fn print_grid( grid: &Grid ) {
    for row in grid {
        let mut line = String::new();

        for cell in row {
            line += match cell {
                Tile::AboveToLeft => "J",
                Tile::AboveToRight => "L",
                Tile::BelowToLeft => "7",
                Tile::BelowToRight => "F",
                Tile::Damaged => ".",
                Tile::Horizontal => "-",
                Tile::Obstructed => "#",
                Tile::Vertical => "|",
            };
        }

        println!( "{line}" );
    }
}


fn main() {
    let content = fs::read_to_string( "input.txt" ).unwrap();
    let lines = content.trim().split( "\n" ).collect::<Vec<&str>>();

    let mut grid = parse_grid( &lines );
    while repair_grid( &mut grid ) {}
    // print_grid( &grid );

    println!( "(Part 1) {} microseconds", calculate_time( &grid ) );
}
