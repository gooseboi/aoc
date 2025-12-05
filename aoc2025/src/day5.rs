use std::collections::HashSet;

fn part1(input: &str) -> u64 {
    let mut fresh_ranges = vec![];
    let mut iter = input.lines();
    for line in iter.by_ref() {
        let line = line.trim();
        if line.is_empty() {
            break;
        }

        let (n1, n2) = line.split_once('-').unwrap();
        let n1 = n1.parse::<u64>().unwrap();
        let n2 = n2.parse::<u64>().unwrap();
        fresh_ranges.push(n1..=n2);
    }

    let mut sum = 0;
    for line in iter {
        let line = line.trim();
        let n = line.parse::<u64>().unwrap();
        if fresh_ranges.iter().any(|r| r.contains(&n)) {
            sum += 1;
        }
    }

    sum
}

fn main() {
    let example = std::fs::read_to_string("inputs/day5_example.txt").expect("failed reading file");
    let puzzle = std::fs::read_to_string("inputs/day5_puzzle.txt").expect("failed reading file");
    println!("part1 example: {}", part1(&example));
    println!("part1 puzzle: {}", part1(&puzzle));
    println!();
}
