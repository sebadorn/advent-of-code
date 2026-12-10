use std::{collections::HashMap, fs};


struct Location {
    name: String,
    coord_abs: Option<(i32, i32)>,
    coord_rel: Option<(i32, i32)>,
    rel_to: Option<String>,
    between: Option<(String, String)>,
}


impl Location {


    fn from( line: &str ) -> Self {
        let parts: Vec<&str> = line.split( " " ).collect();
        let mut coord_abs = None;
        let mut coord_rel = None;
        let mut rel_to = None;
        let mut between = None;

        if parts[2] == "at" {
            let coord_parts: Vec<&str> = parts[3].split( "," ).collect();

            coord_abs = Some( (
                coord_parts[0].parse::<i32>().unwrap(),
                coord_parts[1].parse::<i32>().unwrap(),
            ) );
        }
        else if parts[2] == "between" {
            between = Some( (
                parts[3].to_string(),
                parts[5].to_string()
            ) );
        }
        else if parts[3] == "from" {
            let coord_parts: Vec<&str> = parts[2].split( "," ).collect();

            coord_rel = Some( (
                coord_parts[0].parse::<i32>().unwrap(),
                coord_parts[1].parse::<i32>().unwrap(),
            ) );

            rel_to = Some( parts[4].to_string() );
        }

        Self {
            name: parts[0].to_string(),
            coord_abs,
            coord_rel: coord_rel,
            rel_to: rel_to,
            between: between,
        }
    }


}


fn parse_locations( lines: Vec<&str> ) -> HashMap<String, Location> {
    let mut map = HashMap::new();

    for line in lines {
        let loc = Location::from( line );
        map.insert( loc.name.clone(), loc );
    }

    map
}


fn get_needed( map: &HashMap<String, Location>, loc: &Location ) -> Vec<String> {
    let mut need: Vec<String> = vec![];

    if loc.rel_to != None {
        need.push( loc.rel_to.clone().unwrap() );
    }
    else if loc.between != None {
        let between = loc.between.clone().unwrap();
        need.push( between.0 );
        need.push( between.1 );
    }

    for loc_name in need.clone() {
        let need_loc = map.get( &loc_name ).unwrap();
        need.extend( get_needed( map, need_loc ) );
    }

    return need;
}


fn get_coords( map: &HashMap<String, Location>, loc_name: &String ) -> Option<(i32, i32)> {
    map.get( loc_name ).unwrap().coord_abs
}


fn solve( map: &HashMap<String, Location>, loc_name: &String ) -> Option<(i32, i32)> {
    let loc = map.get( loc_name ).unwrap();

    if loc.coord_abs != None {
        return loc.coord_abs;
    }

    if loc.rel_to != None {
        let rel_to = get_coords( map, &loc.rel_to.clone().unwrap() ).unwrap();
        let change = loc.coord_rel.unwrap();

        return Some( (
            rel_to.0 + change.0,
            rel_to.1 + change.1,
        ) );
    }

    if loc.between != None {
        let between = loc.between.clone().unwrap();
        let loc_a = get_coords( map, &between.0 ).unwrap();
        let loc_b = get_coords( map, &between.1 ).unwrap();

        return Some( (
            ( loc_a.0 + loc_b.0 ) / 2,
            ( loc_a.1 + loc_b.1 ) / 2,
        ) );
    }

    None
}


fn main() {
    let content = fs::read_to_string( "input.txt" ).expect( "Failed to read file." );
    let lines: Vec<&str> = content.trim().split( "\n" ).collect();

    let mut map = parse_locations( lines );
    let mut needed: Vec<String> = Vec::new();
    let shovel = map.get( &"SHOVEL".to_string() ).unwrap();
    needed.extend( get_needed( &map, shovel ) );

    while !needed.is_empty() {
        let loc_name = needed.pop().unwrap();
        let coords = solve( &map, &loc_name );
        let loc = map.get_mut( &loc_name ).unwrap();
        loc.coord_abs = coords;
    }

    let coord_shovel = solve( &map, &"SHOVEL".to_string() ).unwrap();
    println!( "(Part 1) SHOVEL is at {:?}", coord_shovel );
}
