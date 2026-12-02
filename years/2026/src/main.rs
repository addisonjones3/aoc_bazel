use clap::Parser;
use hack::{Args, run};
use rust_2026::SOLVERS;

fn main() -> anyhow::Result<()> {
    let answer = run(Args::parse(), 2026, SOLVERS)?;
    println!("{:?}", answer);
    Ok(())
}
