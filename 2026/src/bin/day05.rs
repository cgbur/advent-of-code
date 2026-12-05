use std::collections::HashSet;
use std::error::Error;

use itertools::Itertools;

fn main() -> Result<(), Box<dyn Error>> {
    let input = aoc2026::input(5)?;
    let ops = input.split_whitespace().map(parse).collect_vec();

    // part 1: 3 presses
    let mut reachable = HashSet::from([0]);
    for _ in 0..3 {
        let next = reachable
            .iter()
            .flat_map(|&n| ops.iter().map(move |op| apply(n, op)))
            .collect_vec();
        reachable.extend(next);
    }
    let part_1: i64 = reachable.iter().sum();
    println!("{part_1}");

    // part 2: any number of presses but >4 digits does nothing
    let mut reachable = HashSet::from([0]);
    let mut todo = vec![0];
    while let Some(n) = todo.pop() {
        for op in &ops {
            let next = apply(n, op);
            if next <= 9999 && reachable.insert(next) {
                todo.push(next);
            }
        }
    }
    let part_2: i64 = reachable.iter().sum();
    println!("{part_2}");

    Ok(())
}

fn apply(n: i64, op: &Op) -> i64 {
    match op {
        Op::Back => n / 10,
        Op::Oct => format!("{n:o}").parse().unwrap(),
        Op::Append(digit) => n * 10 + digit,
        Op::Mult(by) => n * by,
        Op::Div(by) => n / by,
        Op::Replace(from, to) => n
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap(),
    }
}

fn parse(op: &str) -> Op {
    fn digit(b: &u8) -> i64 {
        i64::from(b - b'0')
    }

    match op.as_bytes() {
        b"[bksp]" => Op::Back,
        b"[oct]" => Op::Oct,
        [b'[', b'*', n, b']'] => Op::Mult(digit(n)),
        [b'[', b'/', n, b']'] => Op::Div(digit(n)),
        [b'[', from, b'-', b'>', to, b']'] => Op::Replace(digit(from), digit(to)),
        [b'[', n, b']'] => Op::Append(digit(n)),
        _ => unreachable!("puzzle"),
    }
}

#[derive(Debug)]
enum Op {
    Back,
    Oct,
    Append(i64),
    Mult(i64),
    Div(i64),
    Replace(i64, i64),
}
