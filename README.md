# Advent of Code in Rust

Learning Rust by completing all Advent of Code problems.

**LLMs are NOT used for solving the problems**; they're only used for backporting solutions from Python from the previous years, and to work on tooling (like the table you see below) or mundane tasks (parse a graph in this format to `HashMap<usize, ...>`).

Each cell is colored by the day's slowest part. A release run (`cargo run --release`, optionally with `--year`/`--day`) updates the cells of the days it ran.

<!-- TABLE:START -->

🟩 `< 10 ms` &nbsp; 🟧 `< 100 ms` &nbsp; 🟥 `>= 100 ms` &nbsp; ⬛ unsolved &nbsp; | &nbsp; **257/274** days solved

| Year | 01 | 02 | 03 | 04 | 05 | 06 | 07 | 08 | 09 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 |
|------|----|----|----|----|----|----|----|----|----|----|----|----|----|----|----|----|----|----|----|----|----|----|----|----|----|
| 2015 | 🟩 | 🟩 | 🟩 | 🟧 | 🟩 | 🟧 | 🟩 | 🟩 | 🟧 | 🟧 | 🟩 | 🟩 | 🟧 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟥 | 🟩 | 🟧 | 🟩 | 🟩 | 🟧 |
| 2016 | 🟩 | 🟩 | 🟩 | 🟩 | 🟥 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟥 | 🟧 | 🟩 | 🟥 | 🟩 | 🟧 | 🟧 | 🟥 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 |
| 2017 | 🟩 | 🟩 | 🟩 | 🟩 | 🟧 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟧 | 🟩 | 🟥 | 🟧 | 🟥 | 🟩 | 🟩 | 🟩 | 🟩 | 🟧 | 🟩 | 🟧 | 🟧 |
| 2018 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟧 | 🟩 | 🟧 | 🟩 | 🟩 | 🟥 | 🟥 | 🟩 | 🟩 | 🟧 | 🟧 | 🟩 | ⬛ | 🟧 | 🟧 | ⬛ | 🟩 |
| 2019 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟥 | ⬛ | 🟩 | 🟧 | 🟥 | 🟩 | 🟥 | 🟧 | ⬛ | ⬛ | 🟩 | ⬛ | ⬛ | ⬛ |
| 2020 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟧 | 🟩 | 🟧 | 🟩 | 🟩 | 🟩 | 🟥 | 🟩 | 🟥 | 🟩 | 🟧 | 🟥 | 🟩 | 🟥 | 🟥 | 🟧 | 🟩 |
| 2021 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟧 | 🟩 | 🟩 | 🟧 | 🟩 | 🟩 | 🟧 | 🟥 | 🟧 | 🟥 | ⬛ | 🟥 | ⬛ | 🟧 |
| 2022 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟧 | 🟩 | 🟩 | 🟥 | 🟥 | 🟧 | 🟩 | 🟥 | 🟧 | 🟩 | ⬛ | 🟥 | 🟥 | 🟩 |
| 2023 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟧 | 🟧 | 🟩 | 🟧 | 🟩 | 🟧 | 🟧 | 🟩 | 🟩 | ⬛ | ⬛ | 🟩 | 🟥 | ⬛ | ⬛ |
| 2024 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟧 | 🟧 | 🟧 | 🟩 |
| 2025 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟧 | 🟩 | 🟧 | 🟩 | 🟩 |   |   |   |   |   |   |   |   |   |   |   |   |   |
| 2026 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟩 | 🟥 | 🟩 | 🟧 | 🟥 | ⬛ | ⬛ |   |   |   |   |   |   |   |   |   |   |   |   |   |

<!-- TABLE:END -->
