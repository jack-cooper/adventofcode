# `adventofcode`

A workspace for https://adventofcode.com/ problems.

The project is organised as a [Cargo workspace](https://doc.rust-lang.org/cargo/reference/workspaces.html),
with one crate per year under the [`years`](https://github.com/jack-cooper/adventofcode/blob/main/years/)
directory.

Shared helpers live in the workspace root project, under the top-level [`src`](https://github.com/jack-cooper/adventofcode/blob/main/src/) directory.

This library supports multiple inputs and outputs per day, so that a group of friends can all work
together and get answers simultaneously.

## Solutions

Each day can be run independently. Each solution is its own binary under its year folder, so the
regular cargo package and binary selection flags work to select a day, e.g.


2026, Day 1:
```sh
cargo run -p y2026 --bin d01
```

## Input

Solutions pull input from a folder matching the binary name, located under the `input` directory of
the same year's crate:
```
years/y2026
├── input
│   └── d01
│       ├── example.txt
│       ├── person1.txt
│       └── person2.txt
└── src
    └── bin
        └── d01.rs
```
Every file under the day's input directory will be picked up automatically.

## Output

Output is pretty printed into a table, with 4 columns:
- A name derived from the input's file name
- The part 1 result for the day
- The part 2 result for the day
- The first error that was returned

The `Error` column only ever displays at most one error. If part 1 returned an error, this will
always be the error for part 1. If both parts returned errors, the error for part 2 will be hidden
(though the `Part 2` column will still display `[ERR]`). If part 1 did not return an error, but part
2 did, this column will contain the error for part 2.
```
╔══════════════════════════════════════════════════╗
║                  2026 / Day 01                   ║
╠═════════════╦════════╦════════╦══════════════════╣
║ Participant ║ Part 1 ║ Part 2 ║      Error       ║
╠═════════════╬════════╬════════╬══════════════════╣
║   EXAMPLE   ║   42   ║  256   ║        -         ║
║   PERSON1   ║ [ERR]  ║ [ERR]  ║ Error for part 1 ║
║   PERSON2   ║  123   ║ [ERR]  ║ Error for part 2 ║
╚═════════════╩════════╩════════╩══════════════════╝
```