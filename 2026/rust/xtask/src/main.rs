mod input;
mod scaffold;

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;

use anyhow::{Context, bail};
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(about = "Advent of Code 2026 tasks")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    #[command(about = "Create a day crate from the template and download its input")]
    New { day: Day },
    #[command(about = "Download the puzzle input of a day")]
    Fetch {
        day: Day,
        #[arg(long, help = "Download again even if input.txt exists")]
        force: bool,
    },
    #[command(about = "Run a part on the real input in release mode")]
    Solve { day: Day, part: Part },
    #[command(about = "Run the benchmarks of a day")]
    Bench { day: Day },
}

#[derive(Clone, Copy)]
struct Day(u8);

impl Day {
    fn number(self) -> u8 {
        self.0
    }
}

impl FromStr for Day {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let n: u8 = s
            .parse()
            .map_err(|_| format!("`{s}` is not a day number"))?;
        if (1..=12).contains(&n) {
            Ok(Day(n))
        } else {
            Err(format!("day must be between 1 and 12, got {n}"))
        }
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "day-{:02}", self.0)
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum Part {
    #[value(name = "1")]
    One,
    #[value(name = "2")]
    Two,
}

impl Part {
    fn bin(self) -> &'static str {
        match self {
            Part::One => "part1",
            Part::Two => "part2",
        }
    }
}

fn main() -> anyhow::Result<()> {
    let root = workspace_root();
    match Cli::parse().command {
        Cmd::New { day } => {
            scaffold::create(&root, day)?;
            input::fetch(&root, day, false)
        }
        Cmd::Fetch { day, force } => input::fetch(&root, day, force),
        Cmd::Solve { day, part } => cargo(
            &root,
            &[
                "run",
                "--release",
                "-p",
                &day.to_string(),
                "--bin",
                &format!("{day}-{}", part.bin()),
            ],
        ),
        Cmd::Bench { day } => cargo(&root, &["bench", "-p", &day.to_string()]),
    }
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is inside the workspace")
        .to_path_buf()
}

fn cargo(root: &Path, args: &[&str]) -> anyhow::Result<()> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .args(args)
        .current_dir(root)
        .status()
        .context("starting cargo")?;
    if !status.success() {
        bail!("`cargo {}` failed: {status}", args.join(" "));
    }
    Ok(())
}
