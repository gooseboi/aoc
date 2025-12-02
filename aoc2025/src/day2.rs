fn part1(input: &str) -> u64 {
    let mut sum = 0;
    for pair in input.split(',') {
        let (n1, n2) = pair.split_once('-').unwrap();
        let n1: u64 = n1.trim().parse().unwrap();
        let n2: u64 = n2.trim().parse().unwrap();

        for num in n1..=n2 {
            let num_str = format!("{num}");
            if num_str.len() % 2 != 0 {
                continue;
            }

            let mid = num_str.len() / 2;
            let first = &num_str[..mid];
            let second = &num_str[mid..];
            if first == second {
                sum += num;
            }
        }
    }

    sum
}

fn part2(input: &str) -> u64 {
    let mut sum = 0;
    for pair in input.split(',') {
        let (n1, n2) = pair.split_once('-').unwrap();
        let n1: u64 = n1.trim().parse().unwrap();
        let n2: u64 = n2.trim().parse().unwrap();

        for num in n1..=n2 {
            let num_str = format!("{num}");

            let l = num_str.len();
            for divisor in 1..l {
                if l % divisor != 0 {
                    continue;
                }

                let mut prev = None;
                let mut all_match = true;
                let mut i = 0;
                while i + divisor <= l {
                    if !all_match {
                        break;
                    }

                    let slice = &num_str[i..][..divisor];
                    if let Some(prev) = prev {
                        if prev != slice {
                            all_match = false;
                        }
                    } else {
                        prev = Some(slice);
                    }
                    i += divisor;
                }

                if all_match {
                    sum += num;
                    break;
                }
            }
        }
    }

    sum
}

fn main() {
    let example = std::fs::read_to_string("inputs/day2_example.txt").expect("failed reading file");
    let puzzle = std::fs::read_to_string("inputs/day2_puzzle.txt").expect("failed reading file");
    println!("part1 example: {}", part1(&example));
    println!("part1 puzzle: {}", part1(&puzzle));
    println!();
    println!("part2 example: {}", part2(&example));
    println!("part2 puzzle: {}", part2(&puzzle));
}
