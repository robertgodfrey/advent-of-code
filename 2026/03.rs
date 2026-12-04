//! Advent of Code 2026
//! Day 3: Foggy Forest
//!
//! ```cargo
//! [dependencies]
//! ordermap = "0.5"
//! ```

use ordermap::OrderSet;
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        println!("Invalid number of arguments. Usage: {} <file_path>", args[0]);
        process::exit(1);
    }

    let file_path = &args[1];
    let file_contents = fs::read_to_string(file_path).expect("Error reading file");

    let mut points: OrderSet<(usize, usize)> = OrderSet::new();

    for (row_index, line) in file_contents.lines().enumerate() {
        for (col_index, square) in line.chars().enumerate() {
            if square == '#' {
                points.insert((col_index, row_index));
            }
        }
    }

    let mut aligned_squares = 0;
    let mut total_squares = 0;

    for i in 0..points.len() { 
        for j in i + 1..points.len() {
            let x1 = &points[i].0;
            let y1 = &points[i].1;
            let x2 = &points[j].0;
            let y2 = &points[j].1;

            if x1 == x2 && y1 < y2 {
                let dist = y1.abs_diff(*y2);
                let tr = (*x1 + dist, *y1);
                let br = (*x1 + dist, *y2);

                if points.contains(&tr) && points.contains(&br) {
                    aligned_squares += 1;
                    total_squares += 1;
                }
            } else if y1 < y2 && x1 < x2 {
                let y_dist = y1.abs_diff(*y2);
                let x_dist = x1.abs_diff(*x2);

                let br = (x2 - y_dist, y2 + x_dist);
                let bl = (br.0 - x_dist, br.1 - y_dist);
                if points.contains(&br) && points.contains(&bl) {
                    total_squares += 1;
                }
            }
        }
    }

    println!("Part 1: {aligned_squares}");
    println!("Part 2: {total_squares}");
}
