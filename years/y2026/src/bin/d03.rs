use adventofcode::{
    error::FestiveResult,
    solution::{Solution, Solvable},
};

struct Day3;

const TREE: char = '#';

fn main() -> FestiveResult {
    Day3::solve()
}

impl Solution for Day3 {
    const DAY: u8 = 3;

    fn part1(input: &str) -> FestiveResult<u64> {
        let mut trees: Vec<(usize, usize)> = vec![];
        let mut squares_count: u64 = 0;

        for (y, line) in input.trim().lines().enumerate() {
            for (x, position) in line.trim().chars().enumerate() {
                if position == TREE {
                    trees.push((y, x));
                }
            }
        }

        for (index, &(y, x)) in trees.iter().enumerate() {
            let other_trees = &trees[(index + 1)..];
            for &(other_y, other_x) in other_trees {
                if other_y != y {
                    break;
                }

                let side_length = other_x - x;
                let bottom_left = (y + side_length, x);
                let bottom_right = || (y + side_length, other_x);

                if other_trees
                    .binary_search(&bottom_left)
                    .and_then(|_| other_trees.binary_search(&bottom_right()))
                    .is_ok()
                {
                    squares_count += 1;
                }
            }
        }

        Ok(squares_count)
    }

    fn part2(_input: &str) -> FestiveResult<u64> {
        Ok(0)
    }
}
