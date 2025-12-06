fn part1(input: &str) -> u64 {
    let mut nums: Vec<Vec<_>> = vec![];
    let mut syms: Vec<_> = vec![];
    for line in input.trim().lines() {
        let line = line.trim();
        if matches!(&line[0..1], "*" | "+") {
            syms = line.split_whitespace().collect();
        } else {
            nums.push(
                line.split_whitespace()
                    .map(|n| n.parse::<u64>().unwrap())
                    .collect(),
            );
        }
    }

    let mut sum = 0;
    for col in 0..nums[0].len() {
        let op = syms[col];
        let mut res = match op {
            "*" => 1,
            "+" => 0,
            _ => panic!("bruh"),
        };
        for row in &nums {
            let n = row[col];
            match op {
                "*" => res *= n,
                "+" => res += n,
                _ => panic!("bruh"),
            };
        }
        sum += res;
    }

    sum
}

fn part2(input: &str) -> u64 {
    let lines = input.lines().collect::<Vec<_>>();

    let col_count = lines[0].len();
    let row_count = lines.len();
    let num_lines = &lines[0..(row_count - 1)];
    let op_line = lines[row_count - 1];

    let mut sum = 0;
    let mut col_result = vec![];
    for col in (0..col_count).rev() {
        let mut n: u64 = 0;
        let mut line_empty = true;
        for line in num_lines {
            let c = &line[col..][..1];
            if c == " " {
                continue;
            }
            line_empty = false;

            n *= 10;
            n += c.parse::<u64>().unwrap();
        }
        if line_empty {
            continue;
        }

        col_result.push(n);

        let op = &op_line[col..][..1];
        match op {
            "*" => {
                sum += col_result.iter().product::<u64>();
                col_result.clear();
            }
            "+" => {
                sum += col_result.iter().sum::<u64>();
                col_result.clear();
            }
            " " => {}
            _ => panic!("{}", op),
        }
    }

    sum
}

fn main() {
    let example = std::fs::read_to_string("inputs/day6_example.txt").expect("failed reading file");
    let puzzle = std::fs::read_to_string("inputs/day6_puzzle.txt").expect("failed reading file");
    println!("part1 example: {}", part1(&example));
    println!("part1 puzzle: {}", part1(&puzzle));
    println!();
    println!("part2 example: {}", part2(&example));
    println!("part2 puzzle: {}", part2(&puzzle));
}
