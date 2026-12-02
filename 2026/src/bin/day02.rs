use std::cmp::Reverse;
use std::error::Error;

use itertools::Itertools;

const POS_TO_DIST: [[usize; 6]; 6] = dist_lut();
const POS_TO_CHAR: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const CHAR_TO_POS: [usize; 122] = letter_lut();

fn main() -> Result<(), Box<dyn Error>> {
    let input = aoc2026::input(2)?;
    let input = input.trim();

    // part 1
    let part_1 = distance(input);
    println!("{part_1}");

    // part 2: farthest from r first, which also keeps each letter together
    let optimal: String = input
        .chars()
        .sorted_by_key(|&c| Reverse(POS_TO_DIST[0][CHAR_TO_POS[c as usize]]))
        .collect();
    let part_2 = distance(&optimal);
    println!("{part_2}");

    // it was only after finishing it you can do some math with modulo and
    // remove the lookup tables but i got too excited about them

    Ok(())
}

fn distance(input: &str) -> u64 {
    let mut dist = 0;
    let mut cur_c = 0;
    for c in input.chars() {
        let op = CHAR_TO_POS[c as usize];
        dist += POS_TO_DIST[cur_c][op] as u64;
        cur_c = op;
    }
    dist
}

const fn dist_lut() -> [[usize; 6]; 6] {
    let mut row = [6, 1, 2, 3, 4, 5];
    let mut lut = [[0; 6]; 6];
    let mut i = 0;
    while i < 6 {
        lut[i] = row;
        row.rotate_right(1);
        i += 1;
    }
    lut
}

const fn letter_lut() -> [usize; 122] {
    let mut positions = [0; 122];
    let mut spot = 0;
    while spot < POS_TO_CHAR.len() {
        positions[POS_TO_CHAR[spot] as usize] = spot;
        spot += 1;
    }
    positions
}
