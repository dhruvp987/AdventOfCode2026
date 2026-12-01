/*
 * Advent of Code 2026 Day 1
 *
 * Find the three most and least common IDs in a list of IDs
 * and get their products.
 */

use std::fs::File;
use std::io::{BufRead, BufReader};

const INPUT_FILENAME: &str = "input.txt";

// IDs are three-digit numbers, so we can use an array to hold the occurances
// of IDs 100 - 999
const NUM_IDS: usize = 900;
const INDEX_OFFSET: usize = 100;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Count occurances of each ID
    let input_file = File::open(INPUT_FILENAME)?;
    let input_reader = BufReader::new(input_file);

    let mut counts = [0; NUM_IDS + 2];
    // Add an extra spot to store a count of -1,
    // needed for sorting the most common IDs
    counts[NUM_IDS] = -1;
    // Add an extra spot to store a count of i32::MAX,
    // needed for sorting the least common IDs
    counts[NUM_IDS + 1] = i32::MAX;

    for line in input_reader.lines() {
        let valid_line = line?;
        let id: usize = valid_line.parse()?;
        counts[id - INDEX_OFFSET] += 1;
    }

    // ---------- Get the top 3 common IDs ----------

    // Initialize the trackers with an index that has
    // a count of -1, so no ID is missed when sorting
    let mut first_index = NUM_IDS;
    let mut second_index = NUM_IDS;
    let mut third_index = NUM_IDS;

    for i in 0..NUM_IDS {
        if counts[i] > counts[first_index] {
            third_index = second_index;
            second_index = first_index;
            first_index = i;
        } else if counts[i] > counts[second_index] {
            third_index = second_index;
            second_index = i;
        } else if counts[i] > counts[third_index] {
            third_index = i;
        }
    }

    // Add INDEX_OFFSET to restore the original IDs
    let mut first = first_index + INDEX_OFFSET;
    let mut second = second_index + INDEX_OFFSET;
    let mut third = third_index + INDEX_OFFSET;

    let mut product = first * second * third;

    println!(
        "The most common ID is {} with {} occurances",
        first, counts[first_index]
    );
    println!(
        "The second most common ID is {} with {} occurances",
        second, counts[second_index]
    );
    println!(
        "The third most common ID is {} with {} occurances",
        third, counts[third_index]
    );
    println!("The product of the three most common IDs is {product}\n");

    // ---------- Get the top 3 least common IDs ----------

    // Initialize the trackers with an index that has
    // a count of i32::MAX, so no ID is missed when sorting
    first_index = NUM_IDS + 1;
    second_index = NUM_IDS + 1;
    third_index = NUM_IDS + 1;

    for i in 0..NUM_IDS {
        if counts[i] != 0 {
            if counts[i] < counts[first_index] {
                third_index = second_index;
                second_index = first_index;
                first_index = i;
            } else if counts[i] < counts[second_index] {
                third_index = second_index;
                second_index = i;
            } else if counts[i] < counts[third_index] {
                third_index = i;
            }
        }
    }

    // Add INDEX_OFFSET to restore the original IDs
    first = first_index + INDEX_OFFSET;
    second = second_index + INDEX_OFFSET;
    third = third_index + INDEX_OFFSET;

    product = first * second * third;

    println!(
        "The least common ID is {} with {} occurances",
        first, counts[first_index]
    );
    println!(
        "The second least common ID is {} with {} occurances",
        second, counts[second_index]
    );
    println!(
        "The third least common ID is {} with {} occurances",
        third, counts[third_index]
    );
    println!("The product of the three least common IDs is {product}");

    Ok(())
}
