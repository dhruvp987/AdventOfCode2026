/*
 * Advent of Code 2026 Day 2 Part 1
 *
 * Find the distance a robot has to travel.
 */

use std::collections::HashMap;
use std::fs;

const INPUT_FILENAME: &str = "input.txt";

const MAX_WAYPOINT_INDEX: u32 = 6;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let program = fs::read_to_string(INPUT_FILENAME)?;

    let mut waypoint_indexes = HashMap::new();
    waypoint_indexes.insert('r', 1);
    waypoint_indexes.insert('o', 2);
    waypoint_indexes.insert('y', 3);
    waypoint_indexes.insert('g', 4);
    waypoint_indexes.insert('b', 5);
    waypoint_indexes.insert('v', MAX_WAYPOINT_INDEX);

    let mut distance_traveled = 0;
    let mut current_wpi = 1;

    for next_waypoint in program.chars() {
        let next_wpi = *(waypoint_indexes
            .get(&next_waypoint)
            .ok_or("Invalid waypoint")?);
        if next_wpi > current_wpi {
            distance_traveled += next_wpi - current_wpi;
        } else {
            distance_traveled += (MAX_WAYPOINT_INDEX - current_wpi) + next_wpi;
        }
        current_wpi = next_wpi;
    }

    println!("The robot travels a distance of {distance_traveled} waypoints");

    Ok(())
}
