use std::error::Error;

use itertools::Itertools;

type Grid = Vec<Vec<bool>>;

fn main() -> Result<(), Box<dyn Error>> {
    let input = aoc2026::input(3)?;
    let input = input.trim();

    let grid: Grid = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect_vec())
        .collect_vec();
    let height = grid.len();
    let width = grid.first().map_or(0, Vec::len);

    // Every square has exactly one edge with dx >= 1 and dy >= 0, so trying
    // each such edge from each corner finds every square once.
    let (mut part_1, mut part_2) = (0, 0);
    for y in 0..height {
        for x in 0..width {
            for dx in 1..(width - x).min(height - y) {
                for dy in 0..(x + 1).min(height - y - dx) {
                    if is_square(&grid, x, y, dx, dy) {
                        // part 1 only counts upright squares
                        if dy == 0 {
                            part_1 += 1;
                        }
                        part_2 += 1;
                    }
                }
            }
        }
    }
    println!("{part_1}");
    println!("{part_2}");

    Ok(())
}

/// Given a corner (x, y) and the step (dx, dy) to the next corner, return true
/// if all four corners of that square are trees. The other two corners come
/// from turning the step 90 degrees, which is (-dy, dx).
fn is_square(grid: &Grid, x: usize, y: usize, dx: usize, dy: usize) -> bool {
    grid[y][x] && grid[y + dy][x + dx] && grid[y + dy + dx][x + dx - dy] && grid[y + dx][x - dy]
}
