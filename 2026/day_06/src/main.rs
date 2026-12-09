use std::{collections::{HashMap, VecDeque}, fs};


struct Node {
    id: u32,
    connections: Vec<u32>,
}


impl Node {


    fn new( id: u32 ) -> Self {
        Self {
            id: id,
            connections: Vec::new(),
        }
    }


}


fn parse_to_nodes( lines: &Vec<&str> ) -> HashMap<u32, Node> {
    let mut nodes: HashMap<u32, Node> = HashMap::new();

    for line in lines {
        let parts: Vec<&str> = line.split( "-" ).collect();

        let parent_id = parts[0].parse::<u32>().unwrap();
        nodes.entry( parent_id ).or_insert( Node::new( parent_id ) );

        let connections: Vec<&str> = parts[1].split( "," ).collect();
        let mut parent_con_ids = vec![];

        for connection in connections {
            let node_id = connection.parse::<u32>().unwrap();
            let node_con = nodes.entry( node_id ).or_insert( Node::new( node_id ) );
            node_con.connections.push( parent_id );

            parent_con_ids.push( node_id );
        }

        let parent = nodes.get_mut( &parent_id ).unwrap();

        for id in parent_con_ids {
            if !parent.connections.contains( &id ) {
                parent.connections.push( id );
            }
        }
    }

    nodes
}


fn find_corners( nodes: &HashMap<u32, Node> ) -> [u32; 4] {
    let mut corners = [0, 0, 0, 0];
    let mut i = 0;

    for node in nodes.values() {
        if node.connections.len() == 2 && !corners.contains( &node.id ) {
            corners[i] = node.id;
            i += 1;
        }
    }

    corners
}


fn get_reachable_of_nodes(
    nodes: &HashMap<u32, Node>,
    index: &u32,
    steps: u32,
) -> Vec<u32> {
    let mut queue: VecDeque<u32> = VecDeque::new();
    queue.push_back( *index );

    let nodes_to_check = ( steps + 2 ) * ( steps + 1 ) / 2;
    let mut nodes_left = nodes_to_check;

    let mut sublist: Vec<u32> = vec![];
    let mut visited: Vec<u32> = vec![*index];
    let mut node;

    while !queue.is_empty() {
        let id = queue.pop_front().unwrap();
        node = nodes.get( &id ).unwrap();

        if nodes_left <= steps + 1 {
            sublist.push( id );
            sublist.extend( queue );
            break;
        }
        else {
            for con in &node.connections {
                if !visited.contains( &con ) {
                    visited.push( *con );
                    queue.push_back( *con );
                }
            }
        }

        nodes_left -= 1;
    }

    sublist
}


fn main() {
    let content = fs::read_to_string( "input.txt" ).expect( "Failed to read file." );
    let lines: Vec<&str> = content.trim().split( "\n" ).collect();

    let nodes: HashMap<u32, Node> = parse_to_nodes( &lines );
    let size = ( nodes.len() as f32 ).sqrt() as u32;
    let steps = size - 1;
    let corners = find_corners( &nodes );
    let mut candidates: Vec<u32> = Vec::new();

    println!( "Num nodes: {}", nodes.len() );
    println!( "Side length: {} nodes", size );
    println!( "Steps to center: {}", steps );

    for corner in corners {
        let reach = get_reachable_of_nodes( &nodes, &corner, steps );
        println!( "Corner {} reaches {} nodes", corner, reach.len() );

        if candidates.is_empty() {
            candidates = reach;
        }
        else {
            let mut in_both: Vec<u32> = vec![];

            for id in reach {
                if candidates.contains( &id ) {
                    in_both.push( id );
                }
            }

            candidates = in_both;
            candidates.sort();
        }
    }

    println!( "(Part 1) The center is at {}", candidates[0] );
}
