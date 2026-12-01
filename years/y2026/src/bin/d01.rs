use std::collections::HashMap;

use adventofcode::{
    error::FestiveResult,
    solution::{Solution, Solvable as _},
};

struct Day1;

#[derive(PartialEq)]
enum Extremity {
    Commonplace,
    Scarce,
}

fn main() -> FestiveResult {
    Day1::solve()
}

impl Solution for Day1 {
    const DAY: u8 = 1;

    fn part1(input: &str) -> FestiveResult<u64> {
        extreme_id_product(input, Extremity::Commonplace)
    }

    fn part2(input: &str) -> FestiveResult<u64> {
        extreme_id_product(input, Extremity::Scarce)
    }
}

fn extreme_id_product(input: &str, extreme: Extremity) -> FestiveResult<u64> {
    let mut id_counts: HashMap<&str, u64> = HashMap::new();

    for id in input.lines() {
        *id_counts.entry(id).or_default() += 1;
    }

    let mut id_counts: Vec<(&str, u64)> = id_counts.into_iter().collect();
    id_counts.sort_unstable_by_key(|(_, count)| *count);

    let range = if extreme == Extremity::Commonplace {
        (id_counts.len() - 3)..id_counts.len()
    } else {
        0..3
    };

    let extreme_container_ids: Result<Vec<u64>, _> = id_counts[range]
        .into_iter()
        .map(|(id, _)| id.parse())
        .collect();

    let extreme_container_ids = extreme_container_ids?;

    Ok(extreme_container_ids.into_iter().product())
}
