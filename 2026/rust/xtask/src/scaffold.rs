use std::fs;
use std::path::Path;

use anyhow::{Context, bail};

use crate::Day;

pub fn create(root: &Path, day: Day) -> anyhow::Result<()> {
    let template = root.join("daily-template");
    let target = root.join(day.to_string());
    if !template.is_dir() {
        bail!("template not found at {}", template.display());
    }
    if target.exists() {
        bail!("{} already exists", target.display());
    }

    let name = day.to_string();
    let ident = name.replace('-', "_");
    copy_dir(
        &template,
        &target,
        &[("{{name}}", &name), ("{{ident}}", &ident)],
    )?;
    println!("created {}", target.display());
    Ok(())
}

fn copy_dir(from: &Path, to: &Path, replacements: &[(&str, &str)]) -> anyhow::Result<()> {
    fs::create_dir_all(to).with_context(|| format!("creating {}", to.display()))?;
    let entries = fs::read_dir(from).with_context(|| format!("reading {}", from.display()))?;
    for entry in entries {
        let entry = entry?;
        let source = entry.path();
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&source, &dest, replacements)?;
            continue;
        }
        let mut text =
            fs::read_to_string(&source).with_context(|| format!("reading {}", source.display()))?;
        for (placeholder, value) in replacements {
            text = text.replace(placeholder, value);
        }
        fs::write(&dest, text).with_context(|| format!("writing {}", dest.display()))?;
    }
    Ok(())
}
