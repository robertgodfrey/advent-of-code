//! Advent of Code 2026
//! Day 2: Fulminating Farmland

use std::collections::HashMap;
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        println!("Invalid number of arguments. Usage: {} <file_name>", args[0]);
        process::exit(1);
    }

    let file_path = &args[1];
    let file_contents = fs::read_to_string(file_path).expect("Error reading file");

    let waypoint_positions = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    let mut last_pos = 0;
    let mut distance_traveled = 0;

    for char in file_contents.trim_end().chars() {
        let waypoint_pos = waypoint_positions[&char];

        if last_pos < waypoint_pos {
            distance_traveled += waypoint_pos - last_pos;
        } else if last_pos > waypoint_pos {
            distance_traveled += 6 - (last_pos - waypoint_pos);
        } else {
            distance_traveled += 6;
        }

        last_pos = waypoint_pos;
    }

    println!("Part 1: {}", distance_traveled);

    let mut waypoint_counts = HashMap::from([
        ('r', 0),
        ('o', 0),
        ('y', 0),
        ('g', 0),
        ('b', 0),
        ('v', 0),
    ]);

    let mut max_distance = 0;

    for char in file_contents.trim_end().chars() {
        *waypoint_counts.entry(char).or_insert(0) += 1;
    }

    max_distance += waypoint_counts[&'r'] * 6;
    max_distance += 5 + (waypoint_counts[&'o'] - 1) * 6;
    max_distance += 5 + (waypoint_counts[&'y'] - 1) * 6;
    max_distance += 5 + (waypoint_counts[&'g'] - 1) * 6;
    max_distance += 5 + (waypoint_counts[&'b'] - 1) * 6;
    max_distance += 5 + (waypoint_counts[&'v'] - 1) * 6;

    println!("Part 2: {}", max_distance);
}
