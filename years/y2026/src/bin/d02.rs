use std::collections::HashMap;

use adventofcode::{
    error::{FestiveError, FestiveResult},
    festively_depart,
    solution::{Solution, Solvable},
};

struct Day2;

fn main() -> FestiveResult {
    Day2::solve()
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = FestiveError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        let waypoint = match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => festively_depart!("I've never seen that colour before!"),
        };

        Ok(waypoint)
    }
}

impl Waypoint {
    fn distance_from(self, other: Self) -> u64 {
        let mut difference = self as i64 - other as i64;

        if difference < 1 {
            difference += 6;
        }

        difference as u64
    }
}

impl Solution for Day2 {
    const DAY: u8 = 2;

    fn part1(input: &str) -> FestiveResult<u64> {
        let waypoints: Result<Vec<Waypoint>, _> = std::iter::once('r')
            .chain(input.trim().chars())
            .map(Waypoint::try_from)
            .collect();

        let mut distance = 0;

        for consecutive_destinations in waypoints?.windows(2) {
            let &[from, to] = consecutive_destinations else {
                festively_depart!("Activate `windows` - go to settings to activate.");
            };

            distance += to.distance_from(from);
        }

        Ok(distance)
    }

    fn part2(input: &str) -> FestiveResult<u64> {
        let mut counts: HashMap<Waypoint, u64> = HashMap::new();

        for waypoint in std::iter::once('r')
            .chain(input.trim().chars())
            .map(Waypoint::try_from)
        {
            let waypoint = waypoint?;

            *counts.entry(waypoint).or_default() += 1;
        }

        for count in counts.values_mut() {
            *count -= 1;
        }

        let mut distance = 0;
        let mut last_waypoint = Waypoint::Red;

        for waypoint in [
            Waypoint::Red,
            Waypoint::Violet,
            Waypoint::Blue,
            Waypoint::Green,
            Waypoint::Yellow,
            Waypoint::Orange,
        ]
        .into_iter()
        .filter(|waypoint| counts.contains_key(waypoint))
        {
            if waypoint != Waypoint::Red {
                distance += waypoint.distance_from(last_waypoint);
                last_waypoint = waypoint;
            }

            if let Some(&count) = counts.get(&waypoint) {
                distance += count * 6;
            }
        }

        Ok(distance)
    }
}
