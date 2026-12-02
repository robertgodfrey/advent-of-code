//! Advent of Code 2026
//! Day 1: Dusty Shed

use std::collections::HashMap;
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        println!("Invalid number of arguments. Usage: {} <file name>", &args[0]);
        process::exit(1);
    }

    let file_path = &args[1];
    let file_contents = fs::read_to_string(file_path).expect("Error reading file");

    let mut id_count_map = HashMap::new();

    for id_number in file_contents.lines() {
        let count = id_count_map.entry(String::from(id_number)).or_insert(0);
        *count += 1;
    }

    let mut sorted_ids: Vec<(&String, &i32)> = id_count_map.iter().collect();
    // sorted_ids.sort_by(|a, b| b.1.cmp(a.1));
    sorted_ids.sort_by_key(|a| a.1);

    let mut total = 1;

    for i in 0..3 {
        let parsed_id: i32 = sorted_ids[i].0.parse().unwrap();
        total *= parsed_id;
    }
    println!("{total:?}");
}
