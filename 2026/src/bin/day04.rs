use std::error::Error;

use itertools::Itertools;

fn main() -> Result<(), Box<dyn Error>> {
    let input = aoc2026::input(4)?;
    let input = input.trim();

    let part_1: usize = input.lines().map(solve).sum();
    println!("{part_1}");

    let part_2: usize = solve(&input.replace("\n", ""));
    println!("{part_2}");

    Ok(())
}

/// The basic way to solve this to to work through the positions that are filled
/// in and validate that at their future positions dictated by the shorter
/// sequence.
///
/// n=3
/// ```
/// o??v???y start
/// 01234567 indicies
/// 01201201 cycle
///
/// step 1:
/// o??o??o? immidiate fail o/v.
/// ```
///
/// n=5
/// ```
/// o??v???y start
/// 01234567 indicies
/// 01234012
///
/// steps:
/// o????o?? ok
/// o??v?o?? ok
/// o?yv???y ok
///
/// all barcodes done
/// ```
fn solve(barcode: &str) -> usize {
    let known = barcode
        .chars()
        .enumerate()
        .filter(|&(_, c)| c != '?')
        .collect_vec();

    (1..=barcode.len())
        .find(|&len| fits(&known, len))
        .expect("puzzle cant be broken")
}

/// True if a solution of `len` solves the puzzle.
fn fits(known: &[(usize, char)], len: usize) -> bool {
    let mut slots = vec!['?'; len];
    known.iter().all(|&(i, letter)| {
        let slot = &mut slots[i % len];
        if *slot == '?' {
            *slot = letter;
        }
        *slot == letter
    })
}
