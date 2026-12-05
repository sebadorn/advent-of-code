use std::{collections::HashSet, fs};


const WILDCARD: i8 = 0;
const RED: i8 = 1;
const ORANGE: i8 = 2;
const YELLOW: i8 = 3;
const GREEN: i8 = 4;
const BLUE: i8 = 5;
const VIOLET: i8 = 6;


struct Barcode {
    colors: Vec<i8>,
    length: usize,
}


impl Barcode {


    fn new( line: &str ) -> Self {
        let colors: Vec<i8> = line.chars().map( |c| {
            match c {
                'r' => RED,
                'o' => ORANGE,
                'y' => YELLOW,
                'g' => GREEN,
                'b' => BLUE,
                'v' => VIOLET,
                '?' => WILDCARD,
                _ => panic!( "Unexpected value: {}", c ),
            }
        } ).collect();

        Self {
            colors: colors,
            length: line.len(),
        }
    }


    fn calc_min_instructions( &mut self ) -> usize {
        if self.is_single_instruction() {
            return 1;
        }

        // Barcodes like "??" or "y?" are already handled by [is_single_instruction]
        if self.length == 2 {
            return 2;
        }

        let set = self.get_letters();
        let len_check = set.len();
   
        for i in len_check..self.length {
            let mut combo = vec![WILDCARD; i];
            combo.copy_from_slice( &self.colors[0..i] );

            if self.check_pattern( &mut combo ) {
                return i;
            }
        }

        self.length
    }


    fn check_pattern( &mut self, combo: &mut Vec<i8> ) -> bool {
        let pattern_len = combo.len();
        let mut p;

        for i in 0..self.length {
            let color = self.colors[i];
            let i_pattern = i % pattern_len;

            p = combo[i_pattern];

            // Pattern had a wildcard here, but now that we decided to match the
            // barcode, the "?" has to be replaced with the barcode color.
            if p == WILDCARD {
                combo[i_pattern] = color;
            }
            else if color != WILDCARD && p != color {
                return false;
            }
        }

        true
    }


    fn get_letters( &mut self ) -> HashSet<i8> {
        let mut set = HashSet::new();

        for c in &self.colors {
            if *c != WILDCARD {
                set.insert( *c );
            }
        }

        return set;
    }


    fn is_single_instruction( &mut self ) -> bool {
        if self.length == 1 {
            return true;
        }

        let mut last = self.colors[0];

        for i in 1..self.colors.len() {
            let c = self.colors[i];

            if last == WILDCARD {
                last = c;
            }
            else if c != WILDCARD && last != c {
                return false;
            }
        }

        return true;
    }


}


fn main() {
    let content = fs::read_to_string( "input.txt" ).expect( "Failed to read file." );
    let lines: Vec<&str> = content.trim().split( "\n" ).collect();

    let mut cost = 0;

    for barcode_str in &lines {
        let mut barcode = Barcode::new( barcode_str );
        cost += barcode.calc_min_instructions();
    }

    println!( "(Part 1) Number of instructions: {}", cost );

    let single_line = lines.join( "" );
    let mut barcode = Barcode::new( single_line.as_str() );
    let cost = barcode.calc_min_instructions();

    println!( "(Part 2) Number of instructions: {}", cost );
}
