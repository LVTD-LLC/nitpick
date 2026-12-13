mod hosted;
mod runner;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "nitpick", version, about = "Review GitHub pull requests or local changes")]
enum Command {
    /// Review one open pull request. Prints JSON unless --post is set.
    Pr {
        #[arg(value_name = "OWNER/REPO")]
        repo: String,
        number: u64,
        #[arg(long)]
        post: bool,
        #[arg(long, value_name = "PROVIDER/MODEL")]
        pi: Option<String>,
    },
    /// Send tracked changes to Nitpick. Set NITPICK_TOKEN first.
    Hosted {
        #[arg(long)]
        base: Option<String>,
    },
}

fn main() -> std::process::ExitCode {
    let outcome = match Command::parse() {
        Command::Pr { repo, number, post, pi } => runner::run(repo, number, post, pi),
        Command::Hosted { base } => hosted::run(base),
    };
    match outcome {
        Ok(code) => (code as u8).into(),
        Err(error) => {
            eprintln!("{error:#}");
            2.into()
        }
    }
}

#[test]
fn posting_requires_explicit_opt_in() {
    assert!(matches!(
        Command::try_parse_from(["nitpick", "pr", "org/repo", "42"]),
        Ok(Command::Pr { post: false, .. })
    ));
    assert!(Command::try_parse_from(["nitpick", "hosted", "--post"]).is_err());
}
