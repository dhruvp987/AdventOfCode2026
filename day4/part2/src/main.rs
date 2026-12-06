/*
 * Advent of Code Day 4 Part 2
 *
 * Find the minimum number of printer instructions
 * needed to recreate a large barcode.
 */

use std::fs::File;
use std::io::{BufRead, BufReader};

const QUESTION_MARK: u8 = 63;

const INPUT_FILENAME: &str = "input.txt";

fn slides(window: &mut Vec<u8>, barcode: &Vec<u8>) -> bool {
    let window_len = window.len();
    let barcode_len = barcode.len();

    for i in (0..barcode_len).step_by(window_len) {
        for j in 0..window_len {
            if i + j >= barcode_len {
                return true;
            } else if window[j] == QUESTION_MARK {
                window[j] = barcode[i + j];
            } else if window[j] != barcode[i + j] && barcode[i + j] != QUESTION_MARK {
                return false;
            }
        }
    }

    return true;
}

fn min_insts(barcode: &Vec<u8>) -> usize {
    let mut window = Vec::new();

    let barcode_len = barcode.len();

    for i in 0..(barcode_len - 1) {
        // Reset the window
        for j in 0..i {
            window[j] = barcode[j];
        }

        // Expand the window
        window.push(barcode[i]);

        // Test if that window works by sliding it through the barcode
        if slides(&mut window, barcode) {
            return window.len();
        }
    }

    // Worst case scenario
    return barcode.len();
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input_file = File::open(INPUT_FILENAME)?;
    let input_reader = BufReader::new(input_file);

    let mut barcode = Vec::new();

    for line in input_reader.lines() {
        let mut barcode_part = line?.into_bytes();
        barcode.append(&mut barcode_part);
    }

    let total_insts = min_insts(&barcode);

    println!("{total_insts} instructions are needed to print the barcode.");

    Ok(())
}
