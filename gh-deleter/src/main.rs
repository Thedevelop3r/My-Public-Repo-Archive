use std::io::{self, Write};
use std::process::Command;

fn main() {
    loop {
        print!("\n\nEnter the GitHub repository URL (or owner/repo): ");
        io::stdout().flush().expect("Failed to flush stdout");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let repo = normalize_repo_input(&input);

        if repo.is_empty() {
            eprintln!("Error: No repository provided.");
            std::process::exit(1);
        }

        println!("Deleting repository: {} ...", repo);

        let status = Command::new("gh")
            .args(["repo", "delete", &repo, "--yes"])
            .status();

        match status {
            Ok(exit_status) if exit_status.success() => {
                println!("Successfully deleted '{}'.", repo);
            }
            Ok(exit_status) => {
                eprintln!("gh exited with error status: {}", exit_status);
                std::process::exit(1);
            }
            Err(e) => {
                eprintln!(
                    "Failed to execute 'gh'. Is GitHub CLI installed and in your PATH? Error: {}",
                    e
                );
                std::process::exit(1);
            }
        }
    }
}

/// Cleans up full HTTPS/SSH URLs or trailing slashes into what `gh` expects
fn normalize_repo_input(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/').trim_end_matches(".git");

    // Convert SSH format (git@github.com:owner/repo) to HTTPS format so `gh` accepts it cleanly
    if let Some(ssh_path) = trimmed.strip_prefix("git@github.com:") {
        return ssh_path.to_string();
    }

    trimmed.to_string()
}
