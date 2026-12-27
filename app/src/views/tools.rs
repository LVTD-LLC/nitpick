//! Free tools that run in the visitor's browser. Input never reaches the server.

use crate::AppState;
use maud::{Markup, html};

pub const CODEOWNERS_PATH: &str = "/tools/codeowners-validator";
/// Public tool pages, listed in the sitemap and IndexNow.
pub const PAGES: &[(&str, &str, &str)] = &[(
    CODEOWNERS_PATH,
    "CODEOWNERS validator and path tester",
    "Check a GitHub CODEOWNERS file for lines GitHub skips and rules that never apply, then see who owns each path. Runs in your browser.",
)];
pub const PATHS: [&str; 1] = [PAGES[0].0];

const EXAMPLE_FILE: &str = "\
# The last matching line wins.
*                     @acme/developers
*.sql                 @acme/database
/payments/            @acme/payments @octocat
/payments/generated/
/docs/api/            @acme/api
/docs/                @acme/writers
/deploy/              platform-team";
const EXAMPLE_PATHS: &str = "\
src/app.ts
payments/refunds.sql
payments/generated/client.ts
docs/api/auth.md
deploy/production.yml";

pub fn codeowners(state: &AppState) -> Markup {
    html! {
        article class="page blog tool" {
            header class="blog-heading" {
                h1 { "CODEOWNERS validator" }
                p class="lede" { "Find the lines GitHub will skip and the rules that never apply. Then see who owns each file." }
            }
            section class="tool-panel" aria-label="Checker" {
                noscript { p class="alert" { "The checker runs in your browser, so it needs JavaScript." } }
                div class="form" {
                    label for="codeowners-file" { "Your CODEOWNERS file" }
                    textarea id="codeowners-file" rows="9" wrap="off" spellcheck="false" autocapitalize="off" autocomplete="off" { (EXAMPLE_FILE) }
                    label for="codeowners-paths" { "File paths to test, one per line" }
                    textarea id="codeowners-paths" rows="5" wrap="off" spellcheck="false" autocapitalize="off" autocomplete="off" aria-describedby="codeowners-paths-hint" { (EXAMPLE_PATHS) }
                    p id="codeowners-paths-hint" class="hint" { "For a whole branch, paste the output of " code { "git diff --name-only main...HEAD" } "." }
                    div class="actions" {
                        button id="codeowners-clear" class="btn btn-sm" type="button" { "Clear" }
                        button id="codeowners-example" class="btn btn-sm" type="button" { "Show the example" }
                    }
                }
                h2 { "Result" }
                p id="codeowners-summary" role="status" { "Paste a CODEOWNERS file to check it." }
                ul id="codeowners-issues" class="tool-list" {}
                h3 { "Who owns each path" }
                ul id="codeowners-results" class="tool-list" {}
                p id="codeowners-note" class="hint" {}
                p class="hint" { "Your file and paths stay in this browser. We don’t receive them." }
            }
            div class="prose" {
                h2 id="owners" { "Check the owners on GitHub too" }
                p { strong { "This page can’t tell whether an owner exists or has write access." } " Only GitHub knows that, and it’s one of the two most common problems we found. Once the file is on GitHub, run this with the GitHub CLI:" }
                pre { code class="language-sh" { "gh api repos/OWNER/REPO/codeowners/errors --jq '.errors[].message'" } }
                p { "No output means GitHub has nothing to report. To check a branch before you merge it, add " code { "?ref=BRANCH" } " after " code { "errors" } " and put quotes around the address. You can also open the file on GitHub, which highlights the same errors." }
                p { "Every owner needs write access to the repository. A team also has to be visible, and it needs write access of its own, even if all its members already have it." }

                h2 { "What goes wrong in real files" }
                p { "On December 27, 2026, we collected the CODEOWNERS files of 470 active public repositories with more than 21,000 stars, along with GitHub’s own error report for each one." }
                table {
                    thead { tr { th { "Problem" } th { "Repositories with at least one" } } }
                    tbody {
                        tr { td { "An owner GitHub can’t find, or who lacks write access" } td { "105 of 470 (22%)" } }
                        tr { td { "A pattern that matches no file" } td { "98 of 443 (22%)" } }
                        tr { td { "A rule that a later line always overrides" } td { "At least 27 of 470 (6%)" } }
                        tr { td { "A line with invalid syntax" } td { "5 of 470 (1%)" } }
                    }
                }
                p { "So a file can be perfectly valid and still ask nobody for a review. In 75 repositories, at least one line had no owner that GitHub could use. People leave, teams get renamed, and the file stays the same." }
                p { "The second row covers 443 repositories because we left out those with no rules and those whose file list was too large to check. A pattern with no match isn’t always a mistake. It can protect a file that doesn’t exist yet." }

                h2 { "How to read the result" }
                ul {
                    li { strong { "GitHub skips this line." } " Fix it first. The files it was meant to cover fall back to an earlier rule, or to nobody." }
                    li { strong { "Never used." } " A later line matches everything this one does. Move the broader rule up." }
                    li { strong { "No owner, on purpose." } " The last matching line has a pattern and no owner. That’s how you exclude files." }
                    li { strong { "No rule matches." } " Nobody is asked to review this file. Add a " code { "*" } " rule at the top if you want a default." }
                }

                h2 { "The last matching line wins" }
                p { "Owners don’t add up across lines. In the example above, " code { "payments/refunds.sql" } " matches three rules: " code { "*" } ", " code { "*.sql" } " and " code { "/payments/" } ". Only the last one counts, so the database team isn’t asked." }
                p { "To ask both teams, add a line below it that names them together:" }
                pre { code { "/payments/**/*.sql    @acme/payments @acme/database" } }
                p { "If you require code owner reviews, an approval from " strong { "any one" } " of the owners on that line is enough. GitHub can’t require both teams through CODEOWNERS alone." }

                h2 { "How to exclude a file or folder" }
                p { "There’s no " code { "!" } " in CODEOWNERS. Put the path on its own line, below the broader rule, with no owner:" }
                pre { code { "/apps/          @acme/web\n/apps/generated/" } }
                p { "Watch out for this one. GitHub’s docs say " code { "!" } " doesn’t work, but its error report said nothing about the lines that start with it in the two public files we found that use it." }

                h2 { "CODEOWNERS patterns" }
                table {
                    thead { tr { th { "Pattern" } th { "What it matches" } } }
                    tbody {
                        tr { td { code { "*" } } td { "Every file" } }
                        tr { td { code { "*.js" } } td { "JavaScript files in any folder" } }
                        tr { td { code { "/docs/" } } td { "Everything inside the top-level docs folder" } }
                        tr { td { code { "docs/*" } } td { "Files directly in the top-level docs folder, not in its subfolders" } }
                        tr { td { code { "apps/" } } td { "Everything inside any folder called apps" } }
                        tr { td { code { "**/logs" } } td { "Anything called logs, at any depth, and what’s inside it" } }
                    }
                }
                p { "Paths are case sensitive. Ranges such as " code { "[a-z]" } " don’t work. The full rules are in " a href="https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners" { "GitHub’s guide to code owners" } "." }

                h2 { "How we tested this checker" }
                ul {
                    li { "We compared its syntax errors with GitHub’s report for the files of 522 public repositories. Apart from " code { "!" } " lines, which we flag and GitHub’s report doesn’t, both named the same lines every time." }
                    li { "We compared the owner it picks with " a href="https://github.com/hmarr/codeowners" { "hmarr/codeowners" } ", an open source command-line tool. They agreed on all 997,500 paths we tried, from 476 repositories." }
                }
                p { "It checks GitHub’s rules only. GitLab uses a different format, with sections and other extras." }

                h2 { "FAQ" }
                p { strong { "Where does the CODEOWNERS file go?" } }
                p { "In " code { ".github/" } ", the top folder or " code { "docs/" } ". GitHub looks in that order and uses the first one it finds. It reads the file from the branch you’re merging into, so a change to CODEOWNERS doesn’t affect the pull request that makes it." }
                p { strong { "Why wasn’t a code owner asked to review?" } }
                p { "Check three things: a later line may match the file, the owner may lack write access, or the pull request may still be a draft. GitHub doesn’t ask code owners to review drafts." }
                p { strong { "Can I check the file in CI?" } }
                p { "Yes. " a href="https://github.com/mszostok/codeowners-validator" { "codeowners-validator" } " is an open source GitHub Action that also looks for missing owners and patterns that match no file. Its code was last updated in May 2024." }

                h2 { "After the right people are asked" }
                p {
                    "CODEOWNERS picks the reviewers. The review still takes their time. "
                    @if cfg!(feature = "blog") {
                        "Two things that help: " a href="/blog/pull-request-size" { "keep pull requests small enough to read" }
                        ", and " a href="/blog/review-ai-generated-code" { "check AI-generated code before a person opens it" } "."
                    }
                }
                @if super::hosted_beta(state) {
                    p { "We make " a href="/" { "Nitpick" } ", an AI reviewer that gives each GitHub pull request a first read and a merge safety score from 1 to 5. The hosted beta is free and opens by invitation. " a href="/waitlist" { "Join the waitlist" } "." }
                }
            }
            script defer src=(state.asset_url("codeowners.js")) {}
        }
    }
}
