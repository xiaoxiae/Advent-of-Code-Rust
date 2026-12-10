mod util;

// Shared Intcode VM for AoC 2019 (used by y19 days 2,5,7,9,11,13,15,17,19,21).
mod y19_intcode;

// Every .rs file in a year folder is a module; days add themselves via `crate::register!`.
mod y15 {
    automod::dir!(pub "src/y15");
}
mod y16 {
    automod::dir!(pub "src/y16");
}
mod y17 {
    automod::dir!(pub "src/y17");
}
mod y18 {
    automod::dir!(pub "src/y18");
}
mod y19 {
    automod::dir!(pub "src/y19");
}
mod y20 {
    automod::dir!(pub "src/y20");
}
mod y21 {
    automod::dir!(pub "src/y21");
}
mod y22 {
    automod::dir!(pub "src/y22");
}
mod y23 {
    automod::dir!(pub "src/y23");
}
mod y24 {
    automod::dir!(pub "src/y24");
}
mod y25 {
    automod::dir!(pub "src/y25");
}
mod y26 {
    automod::dir!(pub "src/y26");
}

use crate::util::Day;
use clap::Parser;
use colored::Colorize;
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A part that takes longer than this is abandoned and counts as unsolved.
const TIMEOUT: Duration = Duration::from_secs(60000);

/// Stack size of the solver threads; same as the usual main thread default.
const STACK_SIZE: usize = 8 * 1024 * 1024;

#[derive(Serialize)]
struct TimingResult {
    day: usize,
    times: HashMap<String, (String, f64)>,
    year: usize,
}

/// Gets the actual length of a string by stripping the ANSI escape codes.
fn get_length_without_colors(input: &str) -> usize {
    let ansi_regex = Regex::new(r"\x1b\[[0-9;]*m").unwrap();
    let clean_input = ansi_regex.replace_all(input, "");
    clean_input.len()
}

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value_t = 0)]
    year: usize,

    #[arg(short, long, default_value_t = 0)]
    day: usize,
}

const TABLE_START: &str = "<!-- TABLE:START -->";
const TABLE_END: &str = "<!-- TABLE:END -->";

/// Returns the README with the cells of the days in `results` updated; other cells are kept.
fn render_readme(readme: &str, results: &[TimingResult]) -> String {
    let start = readme.find(TABLE_START).expect("No table start in README") + TABLE_START.len();
    let end = readme.find(TABLE_END).expect("No table end in README");

    // year -> its 25 cells, as they currently are in the README
    let mut rows: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for line in readme[start..end].lines().filter(|l| l.starts_with("| 20")) {
        let mut cells = line
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().to_string());
        let year = cells.next().unwrap()[2..].parse().unwrap();
        rows.insert(year, cells.collect());
    }

    for result in results {
        // 25 days through 2024, 12 from 2025 onward
        let day_count = if result.year >= 25 { 12 } else { 25 };
        let cells = rows.entry(result.year).or_insert_with(|| {
            (1..=25)
                .map(|day| if day <= day_count { "⬛" } else { "" }.to_string())
                .collect()
        });

        // a day is solved only with both parts, except the last, whose part 2 is the free star
        let solved = result.times.contains_key("1")
            && (result.day == day_count || result.times.contains_key("2"));

        // colored by the slowest part; part 3s are for fun
        let slowest_ms = result
            .times
            .iter()
            .filter(|(part, _)| *part != "3")
            .map(|(_, &(_, seconds))| seconds * 1000.0)
            .reduce(f64::max)
            .filter(|_| solved);

        cells[result.day - 1] = match slowest_ms {
            None => "⬛",
            Some(ms) if ms < 10.0 => "🟩",
            Some(ms) if ms < 100.0 => "🟧",
            Some(_) => "🟥",
        }
        .to_string();
    }

    // days that don't exist in a year (12 per year from 2025 onward) have empty cells
    let total = rows
        .values()
        .flatten()
        .filter(|cell| !cell.is_empty())
        .count();
    let solved = rows
        .values()
        .flatten()
        .filter(|cell| ["🟩", "🟧", "🟥"].contains(&cell.as_str()))
        .count();

    let mut table = format!(
        "🟩 `< 10 ms` &nbsp; 🟧 `< 100 ms` &nbsp; 🟥 `>= 100 ms` &nbsp; ⬛ unsolved &nbsp; | &nbsp; **{}/{}** days solved\n\n",
        solved, total
    );
    table += &format!(
        "| Year | {} |\n",
        (1..=25)
            .map(|day| format!("{:02}", day))
            .collect::<Vec<_>>()
            .join(" | ")
    );
    table += &format!("|------|{}|\n", ["----"; 25].join("|"));
    for (year, cells) in &rows {
        let cells: Vec<&str> = cells
            .iter()
            .map(|cell| if cell.is_empty() { " " } else { cell })
            .collect();
        table += &format!("| 20{} | {} |\n", year, cells.join(" | "));
    }

    format!("{}\n\n{}\n{}", &readme[..start], table, &readme[end..])
}

/// All registered days as (solver, "y<N>", "d<M>"), ordered by year and day.
fn days() -> Vec<(Box<dyn Day>, &'static str, &'static str)> {
    let mut days: Vec<_> = inventory::iter::<util::DayEntry>
        .into_iter()
        .map(|entry| {
            let mut parts = entry.module.rsplit("::");
            let day_name = parts.next().unwrap();
            let year_name = parts.next().unwrap();
            ((entry.make)(), year_name, day_name)
        })
        .collect();

    days.sort_by_key(|&(_, year_name, day_name)| {
        (
            year_name[1..].parse::<usize>().unwrap(),
            day_name[1..].parse::<usize>().unwrap(),
        )
    });

    days
}

fn main() {
    let args = Args::parse();

    let days: Vec<(Box<dyn Day>, &str, &str)> = days();

    let mut timing_results = Vec::new();

    let mut last_year = 0;
    let mut last_stars = 0;

    let mut total_time: f64 = 0.0;
    let mut total_valid_stars: usize = 0;

    let mut year_times: HashMap<usize, (usize, f64)> = HashMap::new();

    for (day_object, year_name, day_name) in days {
        let year = year_name[1..].parse::<usize>().unwrap();
        let day = day_name[1..].parse::<usize>().unwrap();

        if args.year != 0 && args.year - 2000 != year && args.year != year {
            continue;
        }

        if args.day != 0 && args.day != day {
            continue;
        }

        if year != last_year {
            println!(
                "{0}\n{1}\n{0}\n",
                "---====---".bright_black(),
                format!("   20{}   ", year).bold(),
            );

            last_year = year;
            last_stars = total_valid_stars;
        }

        let input_file = format!("data/y{}/d{}/input.in", year, day);
        let input = std::fs::read_to_string(&input_file)
            .expect(&format!("Failed to read input file: {}", input_file));

        let mut day_stars = 0;
        let mut results = TimingResult {
            day: day,
            year: year,
            times: Default::default(),
        };

        // TODO: can this be done nicer, i.e. by iterating over the functions?
        let day_object: Arc<dyn Day> = Arc::from(day_object);
        let mut timed_out = Vec::new();

        for part in 1..=3 {
            // day 25 part 2 is always special, since it only requires you to do the previous 49 challenges
            let input = if part == 2 && day == 25 {
                (total_valid_stars - last_stars).to_string()
            } else {
                input.clone()
            };
            let day_object = day_object.clone();

            // solve in a separate thread, so that it can be abandoned when it takes too long
            let (sender, receiver) = mpsc::channel();
            std::thread::Builder::new()
                .stack_size(STACK_SIZE)
                .spawn(move || {
                    let start = Instant::now();

                    let result = if part == 1 {
                        day_object.solve_part1(&input)
                    } else if part == 2 {
                        day_object.solve_part2(&input)
                    } else {
                        day_object.solve_part3(&input)
                    };

                    let _ = sender.send((result, start.elapsed()));
                })
                .expect("Failed to spawn solver thread");

            let (result, duration) = match receiver.recv_timeout(TIMEOUT) {
                Ok(solved) => solved,
                Err(RecvTimeoutError::Timeout) => {
                    timed_out.push(part);
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("20{} day {} part {} panicked", year, day, part)
                }
            };

            match result {
                Some(value) => {
                    day_stars += 1;

                    if part <= 2 {
                        total_valid_stars += 1;
                    }

                    results
                        .times
                        .insert(part.to_string(), (value, duration.as_secs_f64()));
                }
                None => {}
            }
        }

        if day_stars > 0 {
            year_times
                .entry(year)
                .and_modify(|(count, time)| {
                    *count += day_stars.min(2); // no part 3s
                    *time += results
                        .times
                        .values()
                        .filter(|&&(ref _res, t)| t > 0.0)
                        .map(|&(_, t)| t)
                        .sum::<f64>();
                })
                .or_insert((
                    day_stars.min(2), // no part 3s
                    results
                        .times
                        .values()
                        .filter(|&&(ref _res, t)| t > 0.0)
                        .map(|&(_, t)| t)
                        .sum(),
                ));
        }

        println!(
            "{0} {1} {2} {0}",
            "-".repeat(3).bright_black(),
            format!("Day {}", day).bold(),
            "*".repeat(day_stars).bright_yellow().bold(),
        );

        let mut sorted_keys: Vec<String> = results.times.keys().cloned().collect();
        sorted_keys.sort();

        for part in sorted_keys {
            if let Some((result, seconds)) = results.times.get(&part) {
                // skip part 3s, since those are for fun
                if part == "3" {
                    println!(
                        "{}",
                        format!(
                            "Part {}: {} (took {})",
                            part,
                            result,
                            format!("{:.2?}", Duration::from_secs_f64(*seconds))
                        )
                        .bright_black(),
                    );
                } else {
                    let time_string = format!("{:.2?}", Duration::from_secs_f64(*seconds));

                    total_time += seconds;
                    println!(
                        "Part {}: {} (took {})",
                        part.bold(),
                        result.bright_blue(),
                        match seconds {
                            &s if s * 1000.0 < 1.0 => time_string.green(),
                            &s if s * 1000.0 < 10.0 => time_string.yellow(),
                            _ => time_string.red(),
                        },
                    );
                }
            }
        }

        for part in timed_out {
            println!(
                "Part {}: {}",
                part.to_string().bold(),
                format!("timed out (> {:?})", TIMEOUT).red(),
            );
        }

        println!();

        timing_results.push(results);
    }

    println!(
        "{0}\n{1}\n{0}\n",
        "---=======---".bright_black(),
        format!("   Summary   ").bold(),
    );

    if total_time != 0.0 {
        let mut sorted_keys: Vec<usize> = year_times.keys().cloned().collect::<Vec<_>>();
        sorted_keys.sort();

        for key in sorted_keys {
            if let Some(&(count, total)) = year_times.get(&key) {
                println!(
                    "20{}: {} ({})",
                    key,
                    format!("{}", count).bright_yellow().bold(),
                    format!("{:.2?}", Duration::from_secs_f64(total)).yellow()
                );
            }
        }

        let out = format!(
            " all: {} ({})",
            total_valid_stars.to_string().bright_yellow().bold(),
            format!("{:.2?}", Duration::from_secs_f64(total_time)).yellow()
        );

        println!(
            "{}\n{}",
            "-".repeat(get_length_without_colors(&out)).bright_black(),
            out
        );
    }

    let json_file = "timing_results.json";
    let json_data = serde_json::to_string_pretty(&timing_results)
        .expect("Failed to serialize timing results to JSON");
    let mut file = std::fs::File::create(json_file).expect("Failed to create JSON file");
    file.write_all(json_data.as_bytes())
        .expect("Failed to write JSON data to file");

    // debug timings are not representative, so only release runs update the README
    if !cfg!(debug_assertions) {
        let readme = std::fs::read_to_string("README.md").expect("Failed to read README");
        std::fs::write("README.md", render_readme(&readme, &timing_results))
            .expect("Failed to write README");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::option::Option;

    fn find_samples(dir: &str) -> Vec<(String, String)> {
        let mut samples = vec![];

        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries {
                if let Ok(entry) = entry {
                    let path = entry.path();
                    if let Some(file_name) = path.file_name().and_then(|s| s.to_str()) {
                        if file_name.starts_with("sample") && file_name.ends_with(".in") {
                            let base_name = &file_name[..file_name.len() - 3];
                            let input_file = path.clone();
                            let output_file = path.with_file_name(format!("{}.out", base_name));

                            if output_file.exists() {
                                samples.push((
                                    input_file.to_str().unwrap().to_string(),
                                    output_file.to_str().unwrap().to_string(),
                                ));
                            }
                        }
                    }
                }
            }
        }

        samples
    }

    fn timing(year: usize, day: usize, seconds: &[f64]) -> TimingResult {
        TimingResult {
            day,
            year,
            times: seconds
                .iter()
                .enumerate()
                .map(|(i, &s)| ((i + 1).to_string(), (String::new(), s)))
                .collect(),
        }
    }

    #[test]
    fn render_readme_without_results_is_unchanged() {
        let readme = include_str!("../README.md");

        assert_eq!(render_readme(readme, &[]), readme);
    }

    #[test]
    fn render_readme_updates_only_run_days() {
        let row = |year: usize, first: &str| {
            format!("| 20{} | {} |{}\n", year, first, " ⬛ |".repeat(24))
        };
        let readme = |solved: usize, total: usize, rows: &str| {
            format!(
                "intro\n\n{}\n\n🟩 `< 10 ms` &nbsp; 🟧 `< 100 ms` &nbsp; 🟥 `>= 100 ms` &nbsp; ⬛ unsolved &nbsp; | &nbsp; **{}/{}** days solved\n\n| Year | {} |\n|------|{}|\n{}\n{}\noutro\n",
                TABLE_START,
                solved,
                total,
                (1..=25).map(|d| format!("{:02}", d)).collect::<Vec<_>>().join(" | "),
                ["----"; 25].join("|"),
                rows,
                TABLE_END,
            )
        };

        let before = readme(1, 50, &(row(15, "🟩") + &row(16, "⬛")));

        // slowest part decides the color; a day with no solved part is unsolved
        let results = [timing(16, 1, &[0.001, 0.5]), timing(15, 1, &[])];
        let after = readme(1, 50, &(row(15, "⬛") + &row(16, "🟥")));
        assert_eq!(render_readme(&before, &results), after);

        // a day with only part 1 is unsolved
        let after = readme(0, 50, &(row(15, "⬛") + &row(16, "⬛")));
        assert_eq!(render_readme(&before, &[timing(15, 1, &[0.001])]), after);

        // except the last day, whose part 2 is the free star
        let last = format!("| 2015 | 🟩 |{} 🟩 |\n", " ⬛ |".repeat(23));
        let after = readme(2, 50, &(last + &row(16, "⬛")));
        assert_eq!(render_readme(&before, &[timing(15, 25, &[0.001])]), after);

        // a new year gets its own row, with only its 12 days
        let new_year = format!("| 2026 | 🟧 |{}{}\n", " ⬛ |".repeat(11), "   |".repeat(13));
        let after = readme(2, 62, &(row(15, "🟩") + &row(16, "⬛") + &new_year));
        assert_eq!(render_readme(&before, &[timing(26, 1, &[0.05, 0.001])]), after);
    }

    #[test]
    fn test_all_days() {
        let days: Vec<(Box<dyn Day>, &str, &str)> = days();

        for (day_object, year_name, day_name) in days {
            let year = year_name[1..].parse::<usize>().unwrap();
            let day = day_name[1..].parse::<usize>().unwrap();

            for part in ["part1", "part2"] {
                let samples = find_samples(format!("data/y{}/d{}/{}", year, day, part).as_str());

                for (input_file, output_file) in &samples {
                    let input = fs::read_to_string(input_file)
                        .expect(&format!("Failed to read input file: {}", input_file));

                    let expected_output = fs::read_to_string(output_file)
                        .expect(&format!("Failed to read output file: {}", output_file))
                        .trim()
                        .to_string(); // Convert to String

                    if part == "part1" {
                        assert_eq!(
                            day_object.solve_part1(&input),
                            Option::from(expected_output),
                            "{}, {} failed",
                            day_name,
                            part,
                        );
                    } else {
                        assert_eq!(
                            day_object.solve_part2(&input),
                            Option::from(expected_output),
                            "{}, {} failed",
                            day_name,
                            part,
                        );
                    }
                }
            }
        }
    }
}
