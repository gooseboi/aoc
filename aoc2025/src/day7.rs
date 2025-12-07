use std::collections::HashMap;

#[derive(Eq, PartialEq, Debug, Clone, Copy)]
enum Cell {
    Start,
    Splitter,
    Empty,
    Beam,
}

fn print_board(board: &[Cell], stride: usize) {
    let height = board.len() / stride;
    for i in 0..height {
        for j in 0..stride {
            match board[i * stride + j] {
                Cell::Start => print!("S"),
                Cell::Splitter => print!("^"),
                Cell::Empty => print!("."),
                Cell::Beam => print!("|"),
            }
        }
        println!();
    }
}

fn part1(input: &str) -> u64 {
    let mut board = input
        .lines()
        .flat_map(|line| {
            line.chars().map(|c| match c {
                'S' => Cell::Start,
                '^' => Cell::Splitter,
                '.' => Cell::Empty,
                c => panic!("{}", c),
            })
        })
        .collect::<Vec<_>>();
    let stride = board.len() / input.lines().count();
    let height = board.len() / stride;
    let (start, _) = board
        .iter()
        .enumerate()
        .find(|(_, c)| **c == Cell::Start)
        .unwrap();
    board[start + stride] = Cell::Beam;

    loop {
        let mut new_board = board.clone();
        let mut did_move = false;

        for i in 0..height {
            for j in 0..stride {
                if board[i * stride + j] != Cell::Beam {
                    continue;
                }
                let below = (i + 1) * stride + j;
                if below >= board.len() {
                    continue;
                }

                match board[below] {
                    Cell::Splitter => {
                        assert_ne!(below % stride, 0);
                        assert_ne!(below % stride, stride - 1);
                        if board[below - 1] != Cell::Beam || board[below + 1] != Cell::Beam {
                            did_move = true;
                            new_board[below - 1] = Cell::Beam;
                            new_board[below + 1] = Cell::Beam;
                        }
                    }
                    Cell::Empty => {
                        did_move = true;
                        new_board[below] = Cell::Beam;
                    }

                    Cell::Start => unreachable!(),
                    Cell::Beam => {}
                }
            }
        }

        if !did_move {
            break;
        }
        board = new_board;
    }

    let mut sum = 0;
    for i in 1..height {
        for j in 0..stride {
            if board[i * stride + j] != Cell::Splitter {
                continue;
            }
            let above = (i - 1) * stride + j;
            if board[above] == Cell::Beam {
                sum += 1;
            }
        }
    }

    sum
}

fn paths(board: &[Cell], stride: usize, pos: usize, cache: &mut HashMap<usize, u64>) -> u64 {
    let mut pos = pos;

    loop {
        if let Some(p) = cache.get(&pos) {
            break *p;
        }

        if pos >= board.len() {
            cache.insert(pos, 1);
            break 1;
        }

        match board[pos] {
            Cell::Start | Cell::Empty => {
                pos += stride;
            }
            Cell::Splitter => {
                let res =
                    paths(board, stride, pos + 1, cache) + paths(board, stride, pos - 1, cache);
                cache.insert(pos, res);
                break res;
            }
            Cell::Beam => unreachable!(),
        }
    }
}

fn part2(input: &str) -> u64 {
    let board = input
        .lines()
        .flat_map(|line| {
            line.chars().map(|c| match c {
                'S' => Cell::Start,
                '^' => Cell::Splitter,
                '.' => Cell::Empty,
                c => panic!("{}", c),
            })
        })
        .collect::<Vec<_>>();
    let stride = board.len() / input.lines().count();
    let (start, _) = board
        .iter()
        .enumerate()
        .find(|(_, c)| **c == Cell::Start)
        .unwrap();

    paths(&board, stride, start, &mut HashMap::new())
}

fn main() {
    let example = std::fs::read_to_string("inputs/day7_example.txt").expect("failed reading file");
    let puzzle = std::fs::read_to_string("inputs/day7_puzzle.txt").expect("failed reading file");
    println!("part1 example: {}", part1(&example));
    println!("part1 puzzle: {}", part1(&puzzle));
    println!();
    println!("part2 example: {}", part2(&example));
    println!("part2 puzzle: {}", part2(&puzzle));
}
