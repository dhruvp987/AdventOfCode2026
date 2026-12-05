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

fn squares_from_rotations(
    x: usize,
    y: usize,
    expansion: usize,
    row_len: usize,
    col_len: usize,
    map: &Vec<Vec<u8>>,
) -> Result<u32, Box<dyn std::error::Error>> {
    let mut squares = 0;

    // Need to convert unsigned ints to signed ints for rotation math
    // (specifically subtractions), then convert back to unsigned ints
    // so Rust's Vec can accept the calculated values as indexes
    let signed_x = i32::try_from(x)?;
    let signed_y = i32::try_from(y)?;
    let signed_expansion = i32::try_from(expansion)?;
    let signed_row_len = i32::try_from(row_len)?;
    let signed_col_len = i32::try_from(col_len)?;

    for rotation in 1..expansion {
        let signed_rotation = i32::try_from(rotation)?;

        let signed_top_right_x = signed_x + signed_expansion - signed_rotation;
        let signed_top_right_y = signed_y + signed_rotation;

        let signed_bottom_left_x = signed_x - signed_rotation;
        let signed_bottom_left_y = signed_y + signed_expansion - signed_rotation;

        let signed_bottom_right_x = signed_top_right_x - signed_rotation;
        let signed_bottom_right_y = signed_top_right_y + signed_expansion - signed_rotation;

        if signed_top_right_x < signed_row_len
            && signed_top_right_x >= 0
            && signed_bottom_left_x < signed_row_len
            && signed_bottom_left_x >= 0
            && signed_bottom_right_x < signed_row_len
            && signed_bottom_right_x >= 0
            && signed_top_right_y < signed_col_len
            && signed_top_right_y >= 0
            && signed_bottom_left_y < signed_col_len
            && signed_bottom_left_y >= 0
            && signed_bottom_right_y < signed_col_len
            && signed_bottom_right_y >= 0
        {
            let top_right_x = signed_top_right_x as usize;
            let top_right_y = signed_top_right_y as usize;

            let bottom_left_x = signed_bottom_left_x as usize;
            let bottom_left_y = signed_bottom_left_y as usize;

            let bottom_right_x = signed_bottom_right_x as usize;
            let bottom_right_y = signed_bottom_right_y as usize;

            let top_right = map[top_right_y][top_right_x];
            let bottom_left = map[bottom_left_y][bottom_left_x];
            let bottom_right = map[bottom_right_y][bottom_right_x];

            if top_right == TREE && bottom_left == TREE && bottom_right == TREE {
                squares += 1;
            }
        }
    }

    Ok(squares)
}

fn squares_from_expansion(
    x: usize,
    y: usize,
    row_len: usize,
    col_len: usize,
    map: &Vec<Vec<u8>>,
) -> Result<u32, Box<dyn std::error::Error>> {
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

    Ok(squares)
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
                squares += squares_from_expansion(x, y, row_len, col_len, &map)?;

                for expansion in 2..row_len {
                    squares += squares_from_rotations(x, y, expansion, row_len, col_len, &map)?;
                }
            }
        }
    }

    println!("There are {squares} squares in this map");

    Ok(())
}
