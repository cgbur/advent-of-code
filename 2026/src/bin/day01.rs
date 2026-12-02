use std::error::Error;

use itertools::Itertools;

fn main() -> Result<(), Box<dyn Error>> {
    let input = aoc2026::input(1)?;
    let ids: Vec<u64> = input.lines().map(str::parse).try_collect()?;

    let counts = ids.iter().counts();
    let part1: u64 = counts
        .iter()
        .k_largest_by_key(3, |(_, count)| *count)
        .map(|(&key, _)| key)
        .product();
    let part2: u64 = counts
        .iter()
        .k_smallest_by_key(3, |(_, count)| *count)
        .map(|(&key, _)| key)
        .product();

    println!("{part1}");
    println!("{part2}");

    Ok(())
}
