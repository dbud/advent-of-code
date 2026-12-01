use std::fmt::Display;
use std::path::Path;
use std::time::Instant;

use anyhow::Context;
use tracing_subscriber::EnvFilter;

pub fn read_input(manifest_dir: &str) -> anyhow::Result<String> {
    let path = Path::new(manifest_dir).join("input.txt");
    std::fs::read_to_string(&path).with_context(|| {
        format!(
            "reading {}, run `cargo xtask fetch <day>` first",
            path.display()
        )
    })
}

pub fn run<T, E>(manifest_dir: &str, solve: fn(&str) -> Result<T, E>) -> anyhow::Result<()>
where
    T: Display,
    E: std::error::Error + Send + Sync + 'static,
{
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();

    let input = read_input(manifest_dir)?;
    let start = Instant::now();
    let answer = solve(&input)?;
    eprintln!("solved in {:?}", start.elapsed());
    println!("{answer}");
    Ok(())
}
