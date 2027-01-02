//! Free tools that run in the visitor's browser. Input never reaches the server.

use crate::AppState;
use maud::{Markup, html};

pub const CODEOWNERS_PATH: &str = "/tools/codeowners-validator";
pub const TRIGGERS_PATH: &str = "/tools/github-actions-trigger-checker";
pub const HUB_PATH: &str = "/tools";
/// The list of tools, then each tool. All are in the sitemap and IndexNow.
pub const PAGES: &[(&str, &str, &str)] = &[
    (
        HUB_PATH,
        "Free tools for GitHub pull requests",
        "Free checkers for GitHub Actions triggers and CODEOWNERS files. They run in your browser.",
    ),
    (
        CODEOWNERS_PATH,
        "CODEOWNERS validator and path tester",
        "Check a GitHub CODEOWNERS file for lines GitHub skips and rules that never apply, then see who owns each path. Runs in your browser.",
    ),
    (
        TRIGGERS_PATH,
        "GitHub Actions not triggering? Check your workflow",
        "Paste a GitHub Actions workflow and the files you changed. See whether it runs on your pull request or push, and which line decides.",
    ),
];
pub const PATHS: [&str; 3] = [HUB_PATH, CODEOWNERS_PATH, TRIGGERS_PATH];

pub fn hub() -> Markup {
    html! {
        section class="page blog" {
            header class="blog-heading" {
                h1 { "Free tools for GitHub pull requests" }
                p class="lede" { "Small checkers from the team behind Nitpick. What you paste stays in your browser." }
            }
            @for &(path, title, description) in PAGES[1..].iter().rev() {
                article class="blog-entry" {
                    h2 { a href=(path) { (title) } }
                    p class="muted" { (description) }
                    a class="blog-read" href=(path) aria-label={ "Open " (title) } { "Open the checker →" }
                }
            }
        }
    }
}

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
                        ", and " a href="/blog/review-ai-generated-code" { "check AI-generated code before a person opens it" } ". "
                    }
                    "If your checks don’t start, try the " a href=(TRIGGERS_PATH) { "GitHub Actions trigger checker" } "."
                }
                @if super::hosted_beta(state) {
                    p { "We make " a href="/" { "Nitpick" } ", an AI reviewer that gives each GitHub pull request a first read and a merge safety score from 1 to 5. The hosted beta is free and opens by invitation. " a href="/waitlist" { "Join the waitlist" } "." }
                }
            }
            script defer src=(state.asset_url("codeowners.js")) {}
        }
    }
}

const EXAMPLE_WORKFLOW: &str = "\
name: Tests
on:
  pull_request:
    branches: [main]
    paths:
      - 'src/*.js'
      - '!src/vendor/**'
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v6
      - run: npm test";
const EXAMPLE_CHANGES: &str = "\
src/checkout/cart.js
src/vendor/chart.js
README.md";
/// What the visitor did, as the activity name the checker uses.
const ACTIVITIES: [(&str, &str); 8] = [
    ("opened", "Opened a pull request"),
    ("synchronize", "Pushed new commits to a pull request"),
    ("reopened", "Reopened a pull request"),
    ("ready_for_review", "Marked a draft as ready for review"),
    ("labeled", "Added a label to a pull request"),
    ("edited", "Edited the title, description or target branch"),
    ("closed", "Merged or closed a pull request"),
    ("push", "Pushed a branch (the push event)"),
];

pub fn triggers(state: &AppState) -> Markup {
    html! {
        article class="page blog tool" {
            header class="blog-heading" {
                h1 { "GitHub Actions not triggering? Check your workflow" }
                p class="lede" { "Paste your workflow and the files you changed. The checker shows whether GitHub starts it, and which line decides." }
            }
            section class="tool-panel" aria-label="Checker" {
                noscript { p class="alert" { "The checker runs in your browser, so it needs JavaScript." } }
                div class="form" {
                    label for="trigger-file" { "Your workflow file" }
                    textarea id="trigger-file" rows="13" wrap="off" spellcheck="false" autocapitalize="off" autocomplete="off" { (EXAMPLE_WORKFLOW) }
                    label for="trigger-activity" { "What you did" }
                    select id="trigger-activity" autocomplete="off" {
                        @for (value, label) in ACTIVITIES { option value=(value) { (label) } }
                    }
                    label id="trigger-branch-label" for="trigger-branch" { "Branch the pull request targets" }
                    input id="trigger-branch" type="text" value="main" spellcheck="false" autocapitalize="off" autocomplete="off" aria-describedby="trigger-branch-hint";
                    p id="trigger-branch-hint" class="hint" { "In a GitHub stack, use the branch the whole stack merges into." }
                    label for="trigger-paths" { "Changed files, one per line" }
                    textarea id="trigger-paths" rows="4" wrap="off" spellcheck="false" autocapitalize="off" autocomplete="off" aria-describedby="trigger-paths-hint" { (EXAMPLE_CHANGES) }
                    p id="trigger-paths-hint" class="hint" { "For a pull request, paste the output of " code { "git diff --name-only main...HEAD" } ". For a push, list only the files that push changed." }
                    div class="actions" {
                        button id="trigger-clear" class="btn btn-sm" type="button" { "Clear" }
                        button id="trigger-example" class="btn btn-sm" type="button" { "Show the example" }
                    }
                }
                h2 { "Result" }
                p id="trigger-summary" role="status" { "Paste a workflow file to check it." }
                ul id="trigger-reasons" class="tool-list" {}
                div id="trigger-files" hidden {
                    h3 { "Your changed files" }
                    ul id="trigger-results" class="tool-list" {}
                    p id="trigger-note" class="hint" {}
                }
                p class="hint" { "Your workflow and file names stay in this browser. We don’t receive them." }
            }
            div class="prose" {
                h2 { "If the filters match and nothing ran" }
                p { "The checker reads your file. It can’t see your repository, so look at these next:" }
                ul {
                    li { strong { "A merge conflict." } " " code { "pull_request" } " workflows don’t run until you resolve it. " code { "pull_request_target" } " workflows still do." }
                    li { strong { "A skip instruction." } " GitHub skips " code { "push" } " and " code { "pull_request" } " workflows when the last commit message contains " code { "[skip ci]" } ", " code { "[ci skip]" } ", " code { "[no ci]" } ", " code { "[skip actions]" } " or " code { "[actions skip]" } "." }
                    li { strong { "A run waiting for approval." } " This can happen with a first-time contributor’s pull request from a fork, or one that a workflow opened with " code { "GITHUB_TOKEN" } "." }
                    li { strong { "A commit pushed by a workflow." } " A push made with " code { "GITHUB_TOKEN" } " doesn’t start " code { "push" } " workflows." }
                    li { strong { "A disabled workflow." } " Open it in the Actions tab and look for " strong { "Enable workflow" } "." }
                    li { strong { "The wrong copy of the file." } " For " code { "pull_request_target" } ", GitHub reads the workflow on your default branch. Edits in your pull request do nothing until you merge them." }
                    li { strong { "A very large change." } " Path filters only look at the first 3,000 changed files." }
                }
                p { "A draft isn’t the reason. In our test, opening a draft started workflows like any other pull request." }

                h2 { "Mistakes that stop the whole file" }
                p { "GitHub rejects the workflow if you make one of these. In our tests, it then recorded a failed run in the Actions tab, named after the file’s path, such as " code { ".github/workflows/tests.yml" } "." }
                ul {
                    li { "A pattern that starts with " code { "*" } " and has no quotes around it. GitHub’s docs say the same about " code { "!" } }
                    li { code { "paths" } " and " code { "paths-ignore" } " under the same event, or " code { "branches" } " and " code { "branches-ignore" } }
                    li { "The same setting twice" }
                    li { "An event that doesn’t exist, such as " code { "pull_requests" } }
                }

                h2 { "Mistakes GitHub doesn’t report" }
                p { "These are harder to find. We tried each one, and GitHub showed no error." }
                table {
                    thead { tr { th { "In the workflow" } th { "What happened in our tests" } } }
                    tbody {
                        tr { td { code { "path:" } " instead of " code { "paths:" } } td { "GitHub ignored the filter and ran the workflow anyway" } }
                        tr { td { code { "types: [updated]" } } td { "Didn’t run when we opened a pull request. New commits are called " code { "synchronize" } } }
                        tr { td { code { "types: [Opened]" } } td { "Didn’t run. Types are lowercase" } }
                        tr { td { code { "Pull_Request:" } } td { "Didn’t run. Events are lowercase too" } }
                        tr { td { "Only " code { "!" } " patterns under " code { "paths" } } td { "Didn’t run. Use " code { "paths-ignore" } " instead" } }
                        tr { td { code { "tags:" } " as the only filter under " code { "pull_request" } } td { "Didn’t run" } }
                        tr { td { code { "types:" } " under " code { "push" } } td { "Didn’t run" } }
                    }
                }

                h2 { "Path patterns that don’t do what they seem to" }
                table {
                    thead { tr { th { "Pattern" } th { "What it matched in our tests" } } }
                    tbody {
                        tr { td { code { "/docs/**" } " or " code { "./docs/**" } } td { "Nothing. Write " code { "docs/**" } } }
                        tr { td { code { "docs/" } } td { "Nothing. Write " code { "docs/**" } } }
                        tr { td { code { "*.js" } } td { "Files in the top folder only. Use " code { "**/*.js" } " for every folder" } }
                        tr { td { code { "*.{js,ts}" } } td { "Only a file with those exact characters in its name. Write one line for each extension" } }
                        tr { td { code { "file?.txt" } } td { code { "file.txt" } ", not " code { "file1.txt" } ". The " code { "?" } " makes the character before it optional" } }
                        tr { td { code { "**/test.yml" } } td { code { "test.yml" } " in any folder, and also " code { "latest.yml" } } }
                    }
                }
                p { "The last one surprised us. GitHub’s docs describe " code { "**/" } " as “anywhere in the repository”, but the slash turned out to be optional. " code { "**/docs/**" } " matched " code { "mydocs/x.txt" } " as well." }
                p { "An extra run does little harm. With " code { "paths-ignore" } " or " code { "!" } ", though, a change can go untested. To match only the exact name, use two lines: " code { "test.yml" } " and " code { "**/*/test.yml" } ". The checker points out files that match this way." }

                h2 { "How often this happens" }
                p { "On January 2, 2027, we read the workflows of public repositories that had at least 21,000 stars at the end of December. Of these, 1,589 run something on pull requests." }
                ul {
                    li { strong { "Half filter by path." } " 794 of the 1,589 have a path filter on at least one pull request workflow." }
                    li { strong { "17% have a path that matches nothing." } " We could check every file name in 780 of those 794. In 134, at least one " code { "paths" } " line matched no file. Some are there for files that don’t exist yet. Others point to something that was moved or renamed." }
                    li { strong { "17% have a workflow that skips new commits." } " In 264 of the 1,589, a workflow lists " code { "opened" } " under " code { "types" } " but leaves out " code { "synchronize" } ". That’s fine for adding labels, and 212 of them do it under " code { "pull_request_target" } ", which GitHub suggests for labels and comments. For tests, it means later commits don’t get checked." }
                    li { strong { "The optional slash affects real projects." } " 255 of the 780 use " code { "**/" } " in these filters. In 28, a pattern matched at least one file only because the slash is optional." }
                }

                h2 { "When a skipped workflow blocks the merge" }
                p { "If a branch or path filter skips a workflow that contains a required check, the check stays " strong { "Pending" } " and the pull request can’t merge." }
                p { "Take the filter off the workflow and put the condition on the job with " code { "if" } ". A job skipped that way " a href="https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-jobs-with-conditions" { "reports success" } ", so the pull request can merge. An action such as " a href="https://github.com/dorny/paths-filter" { "dorny/paths-filter" } " can tell the job which files changed. Put it in a job of its own and make that job a required check too. If it fails, the job after it is skipped, and that also counts as success." }

                h2 { "How we tested this checker" }
                ul {
                    li { "We put 194 small workflows in a private repository and opened 70 pull requests against them. That gave 6,582 results to compare. The checker gave the same answer as GitHub on 6,504 and a wrong answer on none. For the other 78, from two patterns that start with " code { "?" } " or " code { "+" } ", it says it can’t tell." }
                    li { "We compared it with 1,730 real results for workflows with path filters, from 322 pull requests in 115 public repositories. It matched 1,721. In the other nine, the workflow was disabled, or had been added or edited after the run." }
                }
                p { "We tested pull requests far more than pushes. The checker uses the same rules for " code { "push" } ", as " a href="https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#onpushpull_requestpull_request_targetpathspaths-ignore" { "GitHub’s workflow reference" } " describes. It doesn’t check tags, job conditions or other events." }

                h2 { "FAQ" }
                p { strong { "Does every changed file have to match?" } }
                p { "No. One file that matches " code { "paths" } " is enough to start the workflow. With " code { "paths-ignore" } ", one file outside the list is enough." }
                p { strong { "Do both filters have to match?" } }
                p { "Yes. With " code { "branches" } " and " code { "paths" } " under the same event, the workflow only runs when both match." }
                p { strong { "Why doesn’t my scheduled workflow run?" } }
                p { "GitHub only runs schedules from the default branch. In a public repository, it also turns them off after 60 days without activity. This checker doesn’t cover schedules." }

                h2 { "Once your checks run" }
                p {
                    "A passing workflow tells you the tests passed. Someone still has to read the change. "
                    @if cfg!(feature = "blog") {
                        "If you split work into a chain of pull requests, see "
                        a href="/blog/github-stacked-pull-requests" { "how GitHub stacks change your CI" } ". "
                    }
                    "To check who gets asked for a review, use our " a href=(CODEOWNERS_PATH) { "CODEOWNERS validator" } "."
                }
                @if super::hosted_beta(state) {
                    p { "We make " a href="/" { "Nitpick" } ", an AI reviewer that gives each GitHub pull request a first read and a merge safety score from 1 to 5. The hosted beta is free and opens by invitation. " a href="/waitlist" { "Join the waitlist" } "." }
                }
            }
            script defer src=(state.asset_url("triggers.js")) {}
        }
    }
}
