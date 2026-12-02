use std::{collections::HashMap, fs};


const NUM_WP_TYPES: u32 = 6;


fn get_prev_wp( current: &u32 ) -> u32 {
    if current == &1 { NUM_WP_TYPES } else { current - 1 }
}


fn get_wp_type( wp: &char ) -> u32 {
    match wp {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => 0
    }
}


fn get_wp_distance( current: &u32, next: &u32 ) -> u32 {
    let mut distance = NUM_WP_TYPES - current + next;

    if distance > NUM_WP_TYPES {
        distance %= NUM_WP_TYPES;
    }

    return distance;
}


fn main() {
    let content = fs::read_to_string( "input.txt" ).expect( "Failed to read file." );
    let waypoints = content.chars();

    let mut map = HashMap::<u32, i32>::new();
    let mut wp_current = get_wp_type( &'r' );
    let mut travelled = 0u32;

    for c in waypoints {
        let wp_next = get_wp_type( &c );

        if wp_next == 0 {
            continue;
        }

        *map.entry( wp_next ).or_insert( 0 ) += 1;
        travelled += get_wp_distance( &wp_current, &wp_next );

        wp_current = wp_next;
    }

    wp_current = get_wp_type( &'r' );
    let mut travelled_max = 0u32;

    while !map.is_empty() {
        let value;
        let wp_before = wp_current;
        let mut wp_check = wp_current;

        loop {
            if map.contains_key( &wp_check ) {
                value = map.get_mut( &wp_check );
                break;
            }

            wp_check = get_prev_wp( &wp_check );
        }

        wp_current = wp_check;
        travelled_max += get_wp_distance( &wp_before, &wp_current );

        if value == Some( &mut 1 ) {
            map.remove( &wp_current );
        }
        else {
            *value.unwrap() -= 1;
        }
    }

    println!( "(Part 1) {}", travelled );
    println!( "(Part 2) {}", travelled_max );
}
