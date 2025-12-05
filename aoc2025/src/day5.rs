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

fn part2(input: &str) -> u64 {
    let mut fresh_ranges = vec![];
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            break;
        }

        let (n1, n2) = line.split_once('-').unwrap();
        let n1 = n1.parse::<u64>().unwrap();
        let n2 = n2.parse::<u64>().unwrap();
        fresh_ranges.push((n1, n2));
    }

    loop {
        let mut rs = None;
        'a: for (i, r1) in fresh_ranges.iter().enumerate() {
            for (j, r2) in fresh_ranges.iter().enumerate() {
                if i == j {
                    continue;
                }

                if r1.0 <= r2.1 && r1.1 >= r2.0 {
                    rs = Some((i, j));
                    break 'a;
                }
            }
        }
        let Some((i, j)) = rs else {
            break;
        };
        let r1 = fresh_ranges[i];
        let r2 = fresh_ranges[j];
        fresh_ranges.remove(i);
        if j > i {
            assert_eq!(fresh_ranges[j - 1], r2);
            fresh_ranges.remove(j - 1);
        } else {
            assert_eq!(fresh_ranges[j], r2);
            fresh_ranges.remove(j);
        }

        let start = r1.0.min(r2.0);
        let end = r1.1.max(r2.1);
        fresh_ranges.push((start, end));
    }

    fresh_ranges.iter().map(|r| r.1 - r.0 + 1).sum()
}

fn main() {
    let example = std::fs::read_to_string("inputs/day5_example.txt").expect("failed reading file");
    let puzzle = std::fs::read_to_string("inputs/day5_puzzle.txt").expect("failed reading file");
    println!("part1 example: {}", part1(&example));
    println!("part1 puzzle: {}", part1(&puzzle));
    println!();
    println!("part2 example: {}", part2(&example));
    println!("part2 puzzle: {}", part2(&puzzle));
}
