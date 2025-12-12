use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use walkdir::WalkDir;

#[derive(Parser)]
#[command(author, version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan git projects and export to JSON
    Scan {
        #[arg(long, default_value = "~/hdev/workspaces")]
        root: String,

        #[arg(long, default_value = "5")]
        depth: usize,

        #[arg(long, default_value = "repos.json")]
        output: String,
    },

    /// Clone git projects from JSON
    Clone {
        #[arg(long, default_value = "repos.json")]
        input: String,

        #[arg(long, default_value = "~/codespace")]
        target: String,
    },
}

#[derive(Debug, Serialize, Deserialize)]
struct Repo {
    path: String,
    origin: String,
    branch: String,
}

fn expand_tilde(path: &str) -> PathBuf {
    if let Some(stripped) = path.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(stripped);
        }
    }
    PathBuf::from(path)
}

fn git(cmd: &[&str], dir: &Path) -> Option<String> {
    let output = Command::new("git")
        .args(cmd)
        .current_dir(dir)
        .output()
        .ok()?;

    if output.status.success() {
        Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        None
    }
}

fn scan(root: PathBuf, depth: usize, output: &str) -> anyhow::Result<()> {
    let mut repos = Vec::new();

    println!("🔍 Scanning: {}", root.display());

    for entry in WalkDir::new(&root)
        .max_depth(depth)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_name() == ".git")
    {
        let repo_dir = entry.path().parent().unwrap();

        println!("📁 {}", repo_dir.display());

        let origin = match git(&["remote", "get-url", "origin"], repo_dir) {
            Some(v) => v,
            None => {
                println!("   ⚠️  No origin, skipped");
                continue;
            }
        };

        let branch = git(&["branch", "--show-current"], repo_dir)
            .filter(|b| !b.is_empty())
            .unwrap_or_else(|| "detached".to_string());

        let rel_path = repo_dir
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .to_string();

        println!("   ✅ Exported ({})", branch);

        repos.push(Repo {
            path: rel_path,
            origin,
            branch,
        });
    }

    let json = serde_json::to_string_pretty(&repos)?;
    fs::write(output, json)?;

    println!("--------------------------------------");
    println!("🎯 Scan completed");
    println!("📦 Repos exported: {}", repos.len());
    println!("📄 Output: {}", output);

    Ok(())
}

fn clone(input: &str, target: PathBuf) -> anyhow::Result<()> {
    let data = fs::read_to_string(input)?;
    let repos: Vec<Repo> = serde_json::from_str(&data)?;

    println!("⬇️  Cloning to {}", target.display());
    println!("📦 Total repos: {}", repos.len());
    println!("--------------------------------------");

    for (i, repo) in repos.iter().enumerate() {
        let dest = target.join(&repo.path);

        println!("[{}/{}] 📦 {}", i + 1, repos.len(), repo.path);

        if dest.join(".git").exists() {
            println!("   ⏭️  Already exists");
            continue;
        }

        fs::create_dir_all(dest.parent().unwrap())?;

        let status = Command::new("git")
            .args(["clone", &repo.origin, dest.to_str().unwrap()])
            .status()?;

        if !status.success() {
            println!("   ❌ Clone failed");
            continue;
        }

        if repo.branch != "detached" {
            let _ = Command::new("git")
                .args(["checkout", &repo.branch])
                .current_dir(&dest)
                .status();
        }

        println!("   ✅ Done ({})", repo.branch);
    }

    Ok(())
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Scan {
            root,
            depth,
            output,
        } => scan(expand_tilde(&root), depth, &output)?,

        Commands::Clone { input, target } => clone(&input, expand_tilde(&target))?,
    }

    Ok(())
}
