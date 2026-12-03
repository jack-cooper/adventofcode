use std::{collections::BTreeMap, env, fs, path::PathBuf};

use anyhow::anyhow;

use crate::error::FestiveResult;

const COLUMN_PADDING: usize = 3;

pub trait Solution {
    const DAY: u8;

    fn part1(input: &str) -> FestiveResult<u64>;
    fn part2(input: &str) -> FestiveResult<u64>;
}

pub trait Solvable: Solution {
    fn solve() -> anyhow::Result<()> {
        let year = env::var("CARGO_PKG_NAME")?.replace("y", "");
        let day_header = format!("{year} / Day {:0>2}", Self::DAY);

        let headers = ["Participant", "Part 1", "Part 2", "Error"];
        let mut column_widths = headers.map(str::len);

        let mut all_answers = BTreeMap::new();

        let input_dir_path = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?)
            .join(format!("input/d{:0>2}", Self::DAY));
        for entry in fs::read_dir(&input_dir_path)? {
            let entry = entry?;

            let participant = match entry.file_name().into_string() {
                Ok(file_name) => match file_name.split('.').next() {
                    Some(participant) => {
                        let max_len = "Participant".len();
                        if participant.len() > max_len {
                            let name: String = participant.chars().take(max_len - 3).collect();
                            name + "..."
                        } else {
                            participant.to_uppercase()
                        }
                    }
                    None => String::from("???"),
                },
                Err(_) => String::from("???"),
            };

            let answers = match fs::read_to_string(entry.path()) {
                Ok(input) if input.is_empty() => {
                    (Err(anyhow!("Empty input")), Err(anyhow!("Empty input")))
                }
                Ok(input) => (Self::part1(&input), Self::part2(&input)),
                Err(_) => (Err(anyhow!("Missing input")), Err(anyhow!("Missing input"))),
            };

            all_answers.insert(participant, answers);
        }

        for (part1_answer, part2_answer) in all_answers.values() {
            match part1_answer {
                &Ok(answer) => {
                    column_widths[1] = column_widths[1].max(number_len(answer));

                    if let Err(err) = part2_answer {
                        column_widths[3] = column_widths[3].max(err.to_string().len());
                    }
                }
                Err(err) => column_widths[3] = column_widths[3].max(err.to_string().len()),
            };

            if let &Ok(answer) = part2_answer {
                column_widths[2] = column_widths[2].max(number_len(answer));
            };
        }

        let table_width =
            column_widths.into_iter().sum::<usize>() + COLUMN_PADDING * column_widths.len() - 1;

        let participant_column_width = column_widths[0];
        let part1_column_width = column_widths[1];
        let part2_column_width = column_widths[2];
        let error_column_width = column_widths[3];

        println!(
            "╔═{:═^participant_column_width$}═══{:═^part1_column_width$}═══{:═^part2_column_width$}═══{:═^error_column_width$}═╗",
            "", "", "", ""
        );

        println!("║{:^table_width$}║", day_header);

        println!(
            "╠═{:═^participant_column_width$}═╦═{:═^part1_column_width$}═╦═{:═^part2_column_width$}═╦═{:═^error_column_width$}═╣",
            "", "", "", "",
        );

        println!(
            "║ {} ║ {:^part1_column_width$} ║ {:^part2_column_width$} ║ {:^error_column_width$} ║",
            headers[0], headers[1], headers[2], headers[3],
        );

        println!(
            "╠═{:═^participant_column_width$}═╬═{:═^part1_column_width$}═╬═{:═^part2_column_width$}═╬═{:═^error_column_width$}═╣",
            "", "", "", ""
        );

        for (participant, (answer1, answer2)) in all_answers {
            let mut part1_column_width = part1_column_width;

            let part1 = match answer1 {
                Ok(answer) => answer.to_string(),
                Err(_) => {
                    part1_column_width += 11;
                    String::from("\x1b[1;31m[ERR]\x1b[0m")
                }
            };

            let mut part2_column_width = part2_column_width;

            let part2 = match answer2 {
                Ok(answer) => answer.to_string(),
                Err(_) => {
                    part2_column_width += 11;

                    String::from("\x1b[1;31m[ERR]\x1b[0m")
                }
            };

            let mut error_column_width = error_column_width;
            let err = match answer1.and(answer2) {
                Ok(_) => String::from("-"),
                Err(err) => {
                    error_column_width += 11;
                    format!("\x1b[0;31m{}\x1b[0m", err)
                }
            };

            println!(
                "║ {:^participant_column_width$} ║ {:^part1_column_width$} ║ {:^part2_column_width$} ║ {:^error_column_width$} ║",
                participant, part1, part2, err
            );
        }

        println!(
            "╚═{:═^participant_column_width$}═╩═{:═^part1_column_width$}═╩═{:═^part2_column_width$}═╩═{:═^error_column_width$}═╝",
            "", "", "", ""
        );

        Ok(())
    }
}

impl<T: Solution> Solvable for T {}

fn number_len(number: u64) -> usize {
    match number {
        0 => 1,
        1.. => (number.ilog10() + 1) as usize,
    }
}
