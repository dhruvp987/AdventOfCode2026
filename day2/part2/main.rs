/*
 * Advent of Code 2026 Day 2 Part 2
 *
 * Find the max distance a robot can travel.
 */

use std::collections::HashMap;
use std::fs;

const INPUT_FILENAME: &str = "input.txt";

const NUM_WAYPOINTS: usize = 6;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let program = fs::read_to_string(INPUT_FILENAME)?;

    let mut waypoint_indexes = HashMap::new();
    waypoint_indexes.insert('r', 0);
    waypoint_indexes.insert('v', 1);
    waypoint_indexes.insert('b', 2);
    waypoint_indexes.insert('g', 3);
    waypoint_indexes.insert('y', 4);
    waypoint_indexes.insert('o', 5);

    let mut waypoint_counts = [0; NUM_WAYPOINTS];

    for waypoint in program.chars() {
        let index = *(waypoint_indexes.get(&waypoint).ok_or("Invalid waypoint")?);
        waypoint_counts[index] += 1;
    }

    let mut distance_traveled = 0;
    let mut last_index = 0;

    for i in 0..NUM_WAYPOINTS {
        if waypoint_counts[i] != 0 {
            distance_traveled +=
                (NUM_WAYPOINTS - (i - last_index)) + (6 * (waypoint_counts[i] - 1));
            last_index = i;
        }
    }

    println!("The robot can travel a max distance of {distance_traveled} waypoints");

    Ok(())
}
