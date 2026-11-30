use aoc2026::{AdventOfCodeSolver, run};
use color_eyre::Result;

struct Solver;

impl AdventOfCodeSolver for Solver {
    type Part1 = usize;
    type Part2 = usize;

    fn part1(&self, input: &str) -> Result<Self::Part1> {
        todo!()
    }

    fn part2(&self, input: &str) -> Result<Self::Part2> {
        todo!()
    }
}

fn main() -> Result<()> {
    color_eyre::install()?;
    run(&Solver)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
    ";

    #[test]
    fn part1() -> Result<()> {
        assert_eq!(Solver.part1(EXAMPLE)?, 0);
        Ok(())
    }

    #[test]
    fn part2() -> Result<()> {
        assert_eq!(Solver.part2(EXAMPLE)?, 0);
        Ok(())
    }
}
