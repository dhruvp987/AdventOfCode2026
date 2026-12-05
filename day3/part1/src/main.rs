/*
 * Advent of Code Day 3
 *
 * Count the number of squares in a map of trees.
 */

use std::fs::File;
use std::io::{BufRead, BufReader};

const INPUT_FILENAME: &str = "input.txt";

// ASCII code for '#', which symbolizes a tree in the input map
const TREE: u8 = 35;

fn squares_from_expansion(
    x: usize,
    y: usize,
    row_len: usize,
    col_len: usize,
    map: &Vec<Vec<u8>>,
) -> u32 {
    let mut squares = 0;

    let mut expansion = 1;

    while x + expansion < row_len && y + expansion < col_len {
        let top_right = map[y][x + expansion];
        let bottom_left = map[y + expansion][x];
        let bottom_right = map[y + expansion][x + expansion];

        if top_right == TREE && bottom_left == TREE && bottom_right == TREE {
            squares += 1;
        }

        expansion += 1;
    }

    squares
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input_file = File::open(INPUT_FILENAME)?;
    let input_reader = BufReader::new(input_file);

    let mut map = Vec::new();

    for line in input_reader.lines() {
        let valid_line = line?;
        map.push(valid_line.into_bytes());
    }

    let col_len = map.len();
    let row_len = map[0].len();

    let mut squares = 0;

    for y in 0..(col_len - 1) {
        for x in 0..(row_len - 1) {
            if map[y][x] == TREE {
                squares += squares_from_expansion(x, y, row_len, col_len, &map);
            }
        }
    }

    println!("There are {squares} squares in this map");

    Ok(())
}
