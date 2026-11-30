use color_eyre::{
    eyre::{bail, WrapErr},
    Result,
};
use std::{fmt::Display, time::Instant};

pub trait AdventOfCodeSolver {
    type Part1: Display;
    type Part2: Display;
    fn part1(&self, input: &str) -> Result<Self::Part1>;
    fn part2(&self, input: &str) -> Result<Self::Part2>;
}

pub fn run(solver: &impl AdventOfCodeSolver) -> Result<()> {
    let mut args = std::env::args().skip(1);
    let filename = match args.next() {
        Some(filename) => filename,
        None => {
            let exe = std::env::current_exe().wrap_err("could not determine binary name")?;
            let day = exe.file_stem().unwrap_or_default().to_string_lossy();
            format!("inputs/{day}.txt")
        }
    };
    let (do_part1, do_part2) = match args.next().as_deref() {
        None => (true, true),
        Some("1" | "first") => (true, false),
        Some("2" | "second") => (false, true),
        Some(other) => bail!("unknown part '{other}', expected 1 or 2"),
    };
    let input = std::fs::read_to_string(&filename)
        .wrap_err_with(|| format!("could not read '{filename}'"))?;

    if do_part1 {
        let t = Instant::now();
        println!("Part 1: {}  ({:?})", solver.part1(&input)?, t.elapsed());
    }
    if do_part2 {
        let t = Instant::now();
        println!("Part 2: {}  ({:?})", solver.part2(&input)?, t.elapsed());
    }
    Ok(())
}
