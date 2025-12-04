fn part1(input: &str) -> u64 {
    let mut mat = vec![];
    let mut stride = None;
    for line in input.trim().lines() {
        let line = line.trim();
        stride = Some(stride.unwrap_or(line.len()));
        mat.extend(line.chars());
    }

    let stride = stride.unwrap();
    let mut sum = 0;
    for (index, curr) in mat.iter().enumerate() {
        if *curr != '@' {
            continue;
        }

        let mut diffs = vec![];

        diffs.push(index.checked_sub(stride));
        diffs.push(index.checked_add(stride));

        if index % stride != 0 {
            diffs.push(index.checked_sub(stride + 1));
            diffs.push(index.checked_sub(1));
            diffs.push(index.checked_add(stride - 1));
        }

        if index % stride != stride - 1 {
            diffs.push(index.checked_sub(stride - 1));
            diffs.push(index.checked_add(1));
            diffs.push(index.checked_add(stride + 1));
        }

        let adj_count: u64 = diffs
            .iter()
            .filter_map(|d| d.as_ref())
            .filter(|d| (0..mat.len()).contains(d))
            .map(|d| if mat[*d] == '@' { 1 } else { 0 })
            .sum();

        if adj_count < 4 {
            sum += 1;
        }
    }

    sum
}

fn main() {
    let example = std::fs::read_to_string("inputs/day4_example.txt").expect("failed reading file");
    let puzzle = std::fs::read_to_string("inputs/day4_puzzle.txt").expect("failed reading file");
    println!("part1 example: {}", part1(&example));
    println!("part1 puzzle: {}", part1(&puzzle));
    println!();
}
