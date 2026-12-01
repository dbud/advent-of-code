use std::collections::HashMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, bail};

use crate::Day;

const YEAR: u16 = 2026;

pub fn fetch(root: &Path, day: Day, force: bool) -> anyhow::Result<()> {
    let dir = root.join(day.to_string());
    if !dir.is_dir() {
        bail!(
            "{day} does not exist, run `cargo xtask new {}` first",
            day.number()
        );
    }
    let path = dir.join("input.txt");
    if path.exists() && !force {
        println!("{} already exists, skipping", path.display());
        return Ok(());
    }

    let env = read_env(&root.join(".env"))?;
    let var = |name: &str| env.get(name).filter(|value| !value.is_empty());
    let session = var("AOC_SESSION").context("AOC_SESSION is not set in .env")?;

    let url = format!("https://adventofcode.com/{YEAR}/day/{}/input", day.number());
    let mut request = ureq::get(&url).header("Cookie", format!("session={session}"));
    if let Some(user_agent) = var("AOC_USER_AGENT") {
        request = request.header("User-Agent", user_agent);
    }
    let body = request
        .call()
        .with_context(|| format!("downloading {url}"))?
        .body_mut()
        .read_to_string()
        .context("reading response body")?;

    fs::write(&path, body).with_context(|| format!("writing {}", path.display()))?;
    println!("wrote {}", path.display());
    Ok(())
}

fn read_env(path: &Path) -> anyhow::Result<HashMap<String, String>> {
    dotenvy::from_path_iter(path)
        .with_context(|| format!("reading {}", path.display()))?
        .map(|entry| entry.context("parsing .env"))
        .collect()
}
