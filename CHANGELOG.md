# Changelog

Notable changes, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Versions are not set by hand. A merged pull request labelled `major`, `minor`
or `patch` decides the next one, and the
[release workflow](.github/workflows/release.yml) cuts the release from it —
so the tag, the GitHub release, and the binaries all come from that label.
This file is the readable summary of what changed; the release notes on each
tag are the generated list of pull requests.

## [Unreleased]

### Added

- `workstats timesheet`: suggested hours per day and engagement, rounded the way
  a timesheet is (nearest, up, down, or balanced across the day, with a minimum
  entry, a drop threshold and a daily cap) and shown with the evidence beside
  each entry. Every hour is attributed once, to the engagement of the nearest
  prompt, commit or session edge, so concurrent agents add no hours, and the
  output states that it reconciles with the report's human time. `--detail
  issue|feature|branch|repo` breaks an engagement down further, and table, JSON,
  CSV, Markdown and HTML are supported, all labelled as estimates for review.
  See [Timesheet](docs/timesheet.md).
- Engagements in the config: which client or contract work bills to, matched by
  project, remote, remote glob, path, branch pattern or issue prefix, with a
  rate, a currency and a billable flag. They drive `timesheet` and
  `--group-by engagement`; amounts are summed per currency and never converted.
- A timesheet ledger: `timesheet add` and `rm` for hours entered by hand,
  `set` and `unset` to override an estimate (or suppress it with `0`), `entries`
  to list them, and `lock`, `unlock` and `locks` to freeze a period as
  submitted. A locked period keeps showing its snapshot, with one warning when
  the live computation has drifted from it, until you pass `--ignore-locks`. The ledger
  is `timesheet.json` beside the config file: atomically written, never
  rebuilt from history, and never overwritten when it cannot be read.
- `timesheet --export toggl|harvest|clockify|generic`: a CSV in the layout a
  time tracker imports, with project, client, task and tags from the
  engagement's `export` block and the `timesheet.person` name and email. Cells
  are defused against spreadsheet formulas like the report's CSV.
- Branch, issue and feature attribution. Sessions and commits now carry the Git
  branch they were on, read from the few fields that hold it (Claude, Codex and
  Copilot records, `record --branch`, and local Git ref names and branch
  switches), and `--group-by branch|issue|feature` groups by it. An issue key is
  cut from the branch name by configurable patterns (`ACME-123`, `#42`), a
  feature is the issue or the branch's slug, and work with no known branch is
  grouped as `—` rather than dropped. The integration branch is found from the
  `branches` config or the repository's own default. See
  [Branches and pull requests](docs/branches.md).
- `workstats branch` and `workstats pr`: the human time, agent wall and
  parallel time, tokens, list value and commits behind one branch or pull
  request, summed from the pieces of one report so they never exceed the window
  and never count parallel work on another branch. `--all` gives a row per
  local branch, `pr --number N` finds the branches through the sessions that
  mentioned the pull request (Claude `pr-link` and Copilot `session_refs`; the
  number and repository are kept, never a URL), and Markdown output defuses
  `#123` and `@name` so it can be pasted into a PR description.
- `workstats insights`: focus (work blocks, longest stretch, context switches),
  patterns (a weekday-by-hour heatmap with night and weekend shares),
  leverage (agent wall per human hour, tokens and list value per commit,
  sessions without commits) and models, over the last 28 days unless a window
  is given. It reads nothing a report does not. `insights.night` and
  `insights.weekend` in the config set what counts as night and weekend. See
  [Insights and digest](docs/insights.md).
- `workstats digest`: a weekly summary compared with the week before, with the
  top repositories and features and progress against goals, in table, JSON,
  Markdown and HTML.
- `workstats now`: today and the week so far in one line for a prompt or status
  bar. A fresh snapshot (`now.json` beside the index) is printed without
  scanning anything; `--template` (or `now.template`) shapes the line,
  `--max-age` and `--active-within` tune it, `--no-wait` prints the last result
  and refreshes in the background, and `--quiet-errors` keeps a prompt clean.
- Goals: a `goals` block in the config with `weekly_hours`, `daily_hours`,
  `max_weekly_hours` and list-value caps per subscription pool and period, each
  with a `warn_at` share. Progress appears in the digest, in `now`, and in the
  report, and `--no-goals` leaves it out. A period the window only partly covers
  is marked partial rather than prorated.
- A calendar heatmap of human time per day: `workstats calendar` draws a year
  grid in the terminal, and the same grid is in the HTML report, in Markdown
  reports with `--daily`, and in the explorer. It is drawn from the per-day
  figures the report already holds, so it adds no new reads. See
  [Calendar heatmap](docs/calendar.md).
- `--daily` adds human and agent figures for each local day to JSON output.
- `workstats export` and `workstats merge`: a bundle of this machine's
  structural evidence (no prompts, commit subjects, titles or absolute paths)
  that another machine can fold into a report, either with `workstats merge
  FILE...` or with `--import FILE` on any report command. Repositories are
  matched across machines by normalised remote, so the same repository on two
  machines is one row, and a repository with no shareable remote gets an opaque
  per-machine key. `machine.json` beside the config holds a random id and a
  label. Bundles are not encrypted. See [Merging machines](docs/merge.md).
- Opt-in descriptions. `--describe commits` adds the subject lines of your own
  commits and `--describe sessions[=PROVIDERS]` the titles your tools generated
  (Claude, Pi, OpenCode and Copilot by default; Codex only when named, because
  its titles are the first prompt) to timesheet entries and, with `branch` and
  `pr`, to a branch's description. They are read only when asked for, bounded
  and made safe, and never cached or put in a bundle.
  `timesheet --summarize-with CMD` hands a digest of names and counts to a
  command you choose and uses its first line as the description, with
  `--summarize-timeout` and `--digest` to preview exactly what would be sent.
- Archived Pi sessions. Sessions packed into a `.tar.zst`, `.tar.gz` or `.tgz`
  under the Pi session directory are read without unpacking them, so an older
  month no longer shrinks when its files are archived. A session that is both in
  place and archived counts once. See
  [Configuration](docs/configuration.md#inputs-and-index).
- `automated_prompts` in the config: how messages from your own scripts start, so
  they are not counted as prompts you typed in Pi. See
  [Configuration](docs/configuration.md#automated-prompts).
- `workstats record --branch NAME` stores the branch the work was on, so tools
  that are not read natively can still be grouped by branch, issue and feature.

### Changed

- The transcript cache is on parser version 5: it now holds branch names and
  pull-request numbers, so entries from earlier releases are rebuilt on first
  use.
- `branches`, `issues`, `engagements`, `timesheet`, `goals`, `insights` and
  `now` join `defaults` and `model_rates` as config blocks that are checked when
  used: a misspelt key or a wrong type stops the run naming it. See
  [Configuration](docs/configuration.md#blocks-for-the-newer-commands).
- The terminal views of `insights`, `digest`, `branch`, `pr`, `timesheet` and
  `calendar` are drawn by one shared renderer, as the Markdown and HTML views
  already were; their output is unchanged.

### Fixed

- Report rows that tied on every figure came out in a different order from one
  run to the next, because they were gathered in a hash map. Ties now fall back
  to the row's key, so the same report is the same on every run.
- `--no-git` no longer starts Git to look up branch names.

## 1.10.0 — 2026-09-30

### Added

- ISO 8601 week periods. `--period week` and `--group-by week` cut a report
  into Monday-to-Sunday weeks labelled `2026-W09`, and `--week` narrows the
  window to one (`--week 2026-W09`, `--week last`, `--week current`), the way
  `--month` and `--year` already do. Weeks follow the ISO week-numbering year,
  so 29 December 2025 is in `2026-W01`, and a week that does not exist
  (`2025-W53`) is an error. Weeks are cut on the local calendar, `workstats ui`
  cycles to them with `p`, and a month or year window keeps its partial edge
  weeks rather than padding them.

- `--format markdown` and `--format html`. Markdown prints GitHub-flavoured
  tables with the same sections and figures as the table view, escaping the
  characters Markdown acts on in repository names and paths. HTML prints one
  self-contained static page: inline CSS only, no scripts, fonts, images or
  links, a `Content-Security-Policy` of `default-src 'none'`, every value
  escaped, and light and dark themes from the reader's setting. Markdown also
  keeps `@scope/pkg` and `#123` from becoming mentions and issue links when
  pasted into a PR, and both formats replace the home directory with `~` in
  notes, warnings and `cwd`/`root` row labels. Both work for
  `workstats` and `workstats allocate`, print no update notice, and are refused
  with `--explain-human-time`, like CSV.

- A `defaults` block in the config file for the flags you retype on every run:
  `dir`, `depth`, `format`, `providers`, `group_by`, `gap_cap`, `human_idle` and
  `review_credit`. Precedence is flag, then environment variable, then config,
  then the built-in default, so a flag typed with its built-in value still wins.
  An unknown key or invalid value stops the run naming it, and `--format json`
  lists what was taken from the config under `inputs.config_defaults`, and the
  table, Markdown, HTML and `allocate` outputs note which defaults applied, and
  `allocate --format json` carries them as `config_defaults`. A
  calendar `group_by` yields to an explicit `--period`, and `model_rates`
  entries are validated one by one, so a misspelt field is an error naming the
  entry rather than the whole config being ignored with a warning.

- `--compare previous|YYYY-MM|YYYY-Www|YYYY` reports the selected window beside
  an earlier one. `previous` is the window of the same kind and length just
  before it; the others name a baseline outright, and it may not overlap the
  selected window. The comparison is headline-level (the human estimate, active
  days, prompts, sessions, commits and changed lines, agent-authored output,
  agent wall clock and parallel work, and each file area's share), each
  figure with its change, and a figure that was zero in the baseline shows `n/a`
  rather than a percentage. In `--format json` it is an added `comparison`
  object. `--compare` refuses CSV, `workstats ui` and `workstats allocate`,
  because their shapes cannot carry a second window. The selected window's
  report, including the Git checkouts it reads, is the one it would print
  without `--compare`, and so is the baseline's: each window is built by the
  same code path a run of that window alone uses, one after the other. The
  one addition is a single warning when the baseline raised warnings the
  selected window did not show, counted from the warnings whose text is kept
  (the first 100 of each run).

- The documentation moved out of the README into `docs/`: install, usage,
  configuration, how the estimate works, `allocate`, privacy, and development.
  The README is now the entry point and links to each.

- `workstats allocate` no longer requires `--project`. Naming one asks what it
  is owed; omitting it asks where the whole spend went, and answers with every
  project ranked by amount, one column per plan held. The rows reconcile
  exactly to what was billed, and `--top` bounds the list with the remainder
  stated rather than dropped.

- `workstats allocate` gained currency and tax handling. `--vat` adds the
  consumption tax checkout adds, because the advertised price and the amount
  that left the account differ wherever one applies, and the difference is real
  money that belongs in the split. `--currency` states which currency `--price`
  is in and formats amounts accordingly.

  No exchange rate is applied and nothing is converted. workstats makes no
  network calls outside `workstats update`, and a rate compiled into a binary
  goes stale silently — the worst failure mode for a number destined for an
  invoice. State what you were charged.

- `--sub PLAN=N@PRICE` prices one vendor separately from the rest. Two vendors
  billing the same buyer at different amounts is the normal case outside the
  US: one converts dollars through a card, the other sets a local price. A
  single global price could not express it, leaving the arithmetic to be
  finished by hand. The tax-inclusive unit price now appears on each row, so a
  mixed-vendor claim is auditable line by line.

- `workstats allocate` apportions flat-rate subscription spend to one project.
  Given the plans you hold (`--sub claude=2 --sub codex=4`) it reports what
  share of that spend a project accounts for, split per vendor and per month,
  with a per-model breakdown behind every share. Works with the existing
  `--month`, `--since` and `--until` window flags, and prints table, JSON or
  CSV.

  The split runs on measured quantities. `--basis` chooses between output
  tokens (the default), list-price value, agent wall clock, total tokens, and
  estimated human time; every run prints all five side by side so a share that
  depends on the metric is visible rather than asserted. Human time is marked
  as estimated, and is not the default: it is built from prompt counts and
  session edges, so orchestration-heavy work books more apparent attention per
  real hour than a single long session does.

  Models are weighed by published list rate, so a million Opus tokens and a
  million Haiku tokens are not treated as equal claims on a plan. List value is
  reported as a ceiling and as the weighting, never as an amount owed.

  Two things it refuses to do quietly. A month whose transcripts have been
  pruned is not a month of no work, so it is named and `--gap-policy` decides
  explicitly whether to exclude it, claim nothing for it, or impute that
  vendor's mean share. And a client that bills on its own seat — Copilot —
  forms its own pool instead of diluting the vendor pool it was never billed
  to.

- `--explain-human-time` prints an auditable signal and work-block ledger in
  table output and adds the same structured calculation to JSON. It records
  timestamp-selection decisions, block boundaries, requested and actual review
  credit, calendar/report clipping, and a reconciling total without exposing
  prompt text, session identifiers, paths, model names, or commit hashes.
  Normal JSON now always names the stable human-time algorithm and its timezone
  and boundary basis. CSV rejects the flag because its grouped-row shape cannot
  represent a one-to-many block ledger.
- `--agent-commits` reads commits a coding agent authored and reports them as
  output, never as human time. Once a branch has been fetched, that work is
  ordinary local Git history, and `--author` cannot see it because the agent is
  the author — so a second `git log` pass over the same repositories asks for
  the agent's commits instead of yours. **They add no human time, no work
  blocks, no setup/review credit, and no active human days**, and they are never
  folded into the commit, line, work-composition, or change-shape figures
  `--author` promises are yours: they get their own summary line, their own
  report section, their own `agent_commit_count` / `agent_additions` /
  `agent_deletions` fields in JSON and columns in CSV, and their own `git-agent`
  row under `--group-by provider`. A repository whose history is nothing but
  agent commits reports `Estimated human work  0h 00m`. The built-in identities
  — GitHub's Copilot coding agent, Copilot on github.com, and Claude — are
  matched on the tail of the e-mail address rather than on the numeric prefix,
  because GitHub has issued more than one id for the same Copilot account and
  anything keyed on the number finds part of an agent's work and silently misses
  the rest. `github-actions` and `dependabot` are deliberately not agents.
  `--agent-commits=REGEX` replaces the built-in identities rather than adding to
  them, and takes the same *basic* regular expression `--author` does.
- `--co-authors` reads the `Co-authored-by:` trailers on your own commits, so a
  commit you wrote with an agent can be described as such. It flags a commit
  already counted rather than adding one: the commit count, the changed lines,
  and the human estimate are identical with and without it. Copilot Autofix is
  counted separately from assisted development, because code scanning and
  writing code with an assistant are different activities. Only the trailer
  *values* are requested from Git; no other part of a commit message is read.
- `contrib/copilot-github-sync.sh` records the Copilot activity a clone cannot
  see — pull requests the coding agent opened and reviews it left — as
  `workstats record` events. It is a script rather than a flag on purpose:
  reading either means calling the GitHub API, and an HTTP client inside the
  binary would end both the "no network calls" and the "no credential discovery"
  guarantees. The call is made outside by your own authenticated `gh`, and what
  crosses back in is the content-free record the `record` subcommand already
  accepts — a provider, an identifier, a directory, a model name, and
  timestamps, with no titles, bodies, or review text. Every event is written
  with `--role subagent`, so nothing it records can become human time.
- Configurable file areas. The six built-in areas are now a registry rather
  than a fixed set: a `categories` block in the config file adds rules to
  `source`, `test`, `docs`, `config`, `assets`, or `other`, and any name the
  built-ins do not know creates a new area — `ai`, `planning`, `corpus`, or
  whatever the work actually is. New areas appear in the dashboard, in JSON
  `composition`, in CSV columns, and as change shapes. `category_mode` chooses
  `"extend"` (default; user rules are added to the built-in ones) or
  `"replace"` (the named area's built-in rules are discarded). Rules are plain
  strings, never regular expressions: directories, directory prefixes and
  suffixes, extensions, file names, name prefixes/suffixes/substrings, stems,
  stem suffixes, case-sensitive stem suffixes, and globs, plus `code_like` to
  opt an area into the `new code` / `revision` / `removal` shapes. Bounded like
  the source-root rules — at most 32 categories, 128 rules each, 128 bytes per
  rule (256 for a glob), lowercase names, no control characters.
- `workstats classify <PATH>...` prints the area each path lands in, which rule
  kind matched, and the exact rule literal, so a category config can be
  debugged without running a report. Supports `--config`, `--format json`, and
  `--format csv`.
- `workstats ui`: an interactive explorer over the same report the dashboard
  prints. It drills down from the overview through repository, month or day,
  file area, commit, and changed file to a diff; filters the current level as
  you type (`/`); fuzzy-searches repository names, file paths, and commits
  (`s`); sorts by any column; toggles month/day (`p`); and has a key-map
  overlay (`?`). Views can be saved and reopened (`w` / `v`); they live beside
  the config file as `views.json` (`WORKSTATS_VIEWS`), never in the cache, and
  hold only a drill-down path, sort, and filter. It requires an interactive
  terminal: with stdout redirected or under `TERM=dumb` it says so and exits
  instead of emitting escape codes, and `workstats ui --format json|csv` is
  refused before any scanning. `workstats` without `ui` is unchanged and does
  no extra work.
- The explorer's diff viewer is the first feature that reads the contents of a
  tracked file, and it is display-only: the patch is never cached, never
  written into a report, never stored in a saved view, and never sent anywhere.
  It lives in memory only while it is on screen. Diffs are truncated at roughly
  2 MiB, 20,000 lines, or 2,000 characters per line, and control and
  direction-override characters are replaced before drawing so a file cannot
  repaint the terminal.
- `--no-default-events` skips the event log written by `workstats record`.
- The Pi coding agent, as the provider `pi`. Pi keeps one JSONL transcript per
  session under `~/.pi/agent/sessions/--<encoded cwd>--/`, and the session
  header records the working directory as a resolved absolute path, so sessions
  are attributed exactly rather than by decoding a directory name. Token counts
  are read per assistant message; `cacheWrite1h` is a breakdown of `cacheWrite`
  and is deliberately not added to it, and `totalTokens` and `cost` are derived
  fields nothing here reads. `PI_CODING_AGENT_SESSION_DIR` and
  `PI_CODING_AGENT_DIR` are honoured the same way Pi honours them, so a
  relocated or containerised install is found instead of silently reporting no
  activity. `pi-agent`, `pi-coding-agent`, and `pi-cli` all name the same
  provider.

  Two things Pi's format makes ambiguous are resolved rather than guessed.
  A session created from another one records the parent's path, which covers
  both a delegated subagent and a `/fork` or `/clone`: delegated work is
  reported as agent activity and **never** as human time, matching how the
  OpenCode and Copilot adapters treat a session with a parent. A fork also
  *copies* the source session's entries into the new file keeping their original
  timestamps, so those duplicates are counted once — in the session that
  recorded them — and the run notes how many it set aside. And because Pi has a
  single `user` role that both typed prompts and machine-written turns arrive
  in, an extension's `[SYSTEM]` watchdog notice, a background-task or subagent
  notification, and a tool call in user position are not counted as prompts:
  they are written while the machine works and nobody is at the keyboard.
  A `!command` typed at Pi's own prompt is the other side of that coin: the
  model cannot produce one — it reaches the shell through the `bash` *tool*,
  which is logged as a tool result — so it is counted as direct keyboard
  evidence, in a foreground session, without the command ever being read.

  Message text is examined only far enough to recognise those markers — at most
  64 bytes of a user message, never a response, a shell command, or a tool
  result. Compacting a
  context and summarizing an abandoned branch are model calls Pi bills, so they
  count as agent activity and carry their tokens; neither is ever a prompt,
  because the summary is written by the model rather than typed by anyone, and
  the summary text is not read.
- GitHub Copilot Chat in VS Code, as the provider `copilot-vscode`. Every
  prompt in a chat session counts as human involvement at the moment it was
  sent, and a turn VS Code timed contributes the interval it actually took
  rather than the activity estimate. Sessions are attributed to the workspace
  folder they were opened in. `Code`, `Code - Insiders`, and `VSCodium` are read
  when they exist; any other install is reachable with `--history
  copilot-vscode=PATH`. Copilot reports a premium-request multiplier rather than
  token counts, so these sessions carry no tokens. `copilot-chat`,
  `vscode-copilot`, and `vs-code-copilot` all name the same provider. Copilot
  is now covered on both surfaces that leave a timestamped local record — the
  CLI and Copilot Chat; inline completions leave none.
- `--month` and `--year` narrow a report to one calendar month or year.
  `--month 2026-07` and `--year 2026` name one outright, and both also accept
  `current` (`this`) and `last` (`previous`), resolved against the local
  calendar. They are filters, like `--since`/`--until` — `--group-by` and
  `--period` remain the groupings — so they compose with those and refuse to be
  combined with each other or with the bounds.
- `brew install woksin/workstats/workstats` installs and updates `workstats`
  again. The tap now exists and every release publishes a formula to it. The
  fully qualified name is the form to use: Homebrew 5.1.15 and newer will not
  load a formula from a third-party tap until it is trusted, and naming the tap
  in full trusts that one formula rather than everything in it.
- `--author` is repeatable, and the config file takes an `authors` list (or a
  single string, for one identity; any other type is an error naming `authors`), for
  anyone who commits under more than one identity — a work address, a personal
  one, an old name. Git ORs them into one developer, so a report no longer
  undercounts you because a single pattern could only name one of them. The
  first source that names any wins and sources do not combine: `--author`
  flags, then `WORKSTATS_AUTHOR`, then the config file's `authors`, then the
  global Git identity (`user.email`, else `user.name`). JSON output gains `inputs.authors`, listing each identity;
  `inputs.author` joins them with `, `.
- `workstats allocate` warns when its built-in list rates are more than 90 days
  old, because vendors reprice and a weighting drawn from a stale table quietly
  misstates the `value` basis. Prices can now be corrected, or supplied for a
  model the table has never heard of, under `model_rates` in the config file.
  Keys are model-name prefixes matched the way the built-in table matches them,
  and any override beats the built-in entry. Output marks the rates that came
  from an override, and the stale-rate warning is left out when every priced
  model in the run used one, since nothing built-in was relied on.
- A provider whose history files were read but yielded no usable activity is
  now reported by name as possibly having changed format. A record that still
  parses as JSON but no longer carries the fields a parser looks for used to be
  dropped without a trace, so an upstream format change made a provider quietly
  report zero. Empty files, and providers where any file still yields, never
  trigger it.

### Changed

- CSV area columns are derived from the category registry, so they depend on
  the configuration: a new area adds `{area}_files` / `{area}_additions` /
  `{area}_deletions`, and a replaced one renames them. Their order now follows
  match order, which by default is `test_*`, `docs_*`, `config_*`, `assets_*`,
  `source_*`, `other_*` — previously `source` came first. Column names for the
  built-in areas are unchanged; read CSV by header name rather than by
  position.
- `--events` now *adds* logs to the default event log instead of replacing it.
  Passing any `--events` previously dropped everything `workstats record` had
  written. Paths are deduplicated by canonical path, so naming the default log
  explicitly cannot double-count it, and `--no-default-events` opts out.
- `--by-repo`, `--matrix`, `--by-dir`, and `--group-by` are now mutually
  exclusive. Combining two of them used to let one silently win.
- A `--dir` or `WORKSTATS_DIR` that does not name an existing directory is now
  an error saying which of the two was wrong, instead of an all-zero report and
  exit 0.
- Parse errors for `--gap-cap`, `--human-idle`, `--review-credit`, `--since`,
  `--until`, and `workstats record`'s three RFC 3339 flags now name the flag and
  echo the value that was rejected. Durations are bounded at `8784h` (366
  days).
- Diagnostic messages now appear under the table report (the first five, plus a
  count of the rest), so a mistyped `--history` or `--events` path is visible
  instead of producing a clean-looking report with data silently missing.
- Event records carrying prompt or response text are still rejected, but are
  now reported on their own line — `Privacy: N record(s) … skipped, as
  designed.` — rather than being counted as malformed input. A record carrying
  several such fields at once, which is the ordinary shape of an API-wrapper
  log writing both `response` and `output`, is reported the same way instead of
  as a JSON syntax error that was never there.
- The transcript index is rebuilt once on the first run after upgrading,
  because what it stores and how a cached time range is derived both changed.
- The transcript cache is now keyed on the workstats version as well, so an
  upgrade never serves a parse produced by older code. Entries from a previous
  release are rebuilt on first use rather than depending on a hand-bumped
  parser version.
- The README now states that submodules and clones nested inside a checkout are
  not scanned as repositories of their own; point `--dir` at the nested
  repository to include it.

### Fixed

- The `allocate` error for a stray `--group-by` named only `--month`, `--since`
  and `--until` as ways to pick the window. It now names every window flag:
  `--month`, `--year`, `--week`, or `--since`/`--until`.

- Repository rows now represent logical projects rather than checkout folder
  names. Linked Git worktrees are combined through their common Git directory,
  and separately named clones of the same fetch remote are combined through a
  locally normalized remote identity. Deleted delegated Pi worktrees are
  recovered from the parent transcript's bounded session header, but only when
  the child's own path no longer has a Git identity; no message content is
  read. Orphaned worktree pointers also recover their common Git directory.
  Live identities are retained in the transcript index so deleted foreground
  worktrees remain attributable on later runs; ambiguous directory reuse is
  left unresolved. Configurable `project_aliases` can combine distinct remotes
  or every repository below a path into one named product, while
  `--explain-repository-attribution` provides a path-free evidence ledger.
  Sessions, tokens, human involvement, and unique commits therefore land in one
  row; `--group-by cwd` remains available when checkout-level detail is wanted.
  Commit and file deduplication remains scoped to each natural repository, so
  distinct alias members that share a SHA or relative path stay distinct. No
  remote is contacted.
- `--review-credit` can no longer exceed `--human-idle`, which could make
  separately clustered human-time blocks overlap and count the overlap twice.
- Unfiltered reports now scan the locally available Git checkout associated
  with each retained AI session, even when it is outside `--dir`. Repository
  filters no longer change whether that session's authored commits are found.

- **The explorer's column headings read as headings again.** Every one of them
  carried its sort key as a bare leading digit — `1 Repository`, `2 Source
  root` — which reads as part of the title rather than as a key, and the column
  the rows were sorted by showed an arrow *instead of* its number, so the row of
  headings looked like `1 2 _ 4 5` and appeared to have lost one. The digits are
  gone from the table. `1`–`9` still sort by column; the `?` overlay now lists
  them beside the columns of the level actually on screen, which is something a
  fixed line of help text cannot do, because every level has a different table.
- Figures in `workstats ui` separate thousands the way the printed report does:
  `12,205`, not `12 205`. The explorer grouped with a space, so one count was
  spelled two ways depending on where it was read, and inside a table whose
  columns are themselves separated by spaces, a narrow column of `1 048` reads
  as two values rather than one.
- Explorer columns are as wide as what is in them. Widths were declared per
  column, with one column left to take whatever space remained, so `Repository`
  stretched across a wide terminal and pushed the `Source root` beside it half a
  screen from the name it belongs to, while a long path elsewhere was clipped on
  a terminal with room to spare. Each column is now measured from the rows it is
  given, and room that nothing needs is left empty instead of being spent on one
  column. A column that still does not fit is dropped rather than squeezed, as
  before, and the status bar names the sorted column when it has gone off
  screen.
- **A whole Copilot Chat session was being dropped for exceeding a stale size
  ceiling.** The VS Code chat parser refused any session over 16 MiB, a limit
  set when the largest session anyone had seen was 6.4 MB. Sessions grow with
  use: of the 26 on the machine this was measured on, the largest is now
  17.9 MB, so it was refused outright — 23 turns across three weeks and 49
  minutes of measured agent time, gone — with the next one down only 1.6 MB
  clear of the same fate. The ceiling is now 64 MiB, about 3.8× the largest
  real session rather than 0.9×, and a compile-time assertion keeps it in that
  relation to the largest observed size rather than to a number someone liked.
  Raising it costs nothing measurable: the parser reads into narrow structs
  rather than a `serde_json::Value`, so peak memory tracks the number of turns
  and not the file size — 0.16 MB for the 17.9 MB session, where a `Value` tree
  of the same file costs 50 MB — and a full run's peak memory is unchanged.
- **A resolved Copilot repository disagreement is no longer a warning.** When
  the Copilot CLI's session store names a repository the session's own working
  directory contradicts, the directory decides and the report is right. Nothing
  is lost and there is nothing the reader can act on — it is Copilot's metadata
  that is wrong, on a session that closed months ago — yet it printed as a
  `Warning:` on every run, forever, once per session. `Diagnostics` now has a
  second channel for facts the run resolved by itself: the table says
  `Note: N Copilot sessions had repository metadata that disagreed …` once, and
  `--format json` carries `diagnostics.notes` and `repository_conflicts` for
  anyone who wants to know which ones. Genuine problems — a skipped session, an
  unreadable file — are still warnings.
- **A clipped warning no longer loses the file name it is about.** Messages
  quoting a path were cut at 200 characters from the left, which on the VS Code
  `workspaceStorage` paths that actually overrun removed the file name and the
  reason after it and left a line naming neither. The middle is elided instead,
  so the leading directories and the file name both survive; the total stays
  bounded at 200 characters, and both halves still go through the same control
  character and bidi substitution as before.
- **Claude Code token totals were roughly doubled and are now correct.** Claude
  Code writes one transcript record per content block of a single API response
  — the text block, then one per tool call — and every one of them repeats the
  same identifiers and a byte-identical usage block, so one response was
  counted between 2 and 12 times. Measured across 40 real transcripts, 13,275
  records carrying usage described only 6,302 distinct responses — 63% of them
  written more than once — and the reported total was 2.08× the true figure.
  Responses are now counted once. **Anyone comparing against a report from an
  earlier version will see Claude token counts roughly halve; the new numbers
  are the right ones.** Time-based metrics were never affected.
- GitHub Copilot CLI token usage no longer disappears depending on the cache.
  Copilot reports usage in its end-of-session record, which can fall after the
  last activity signal — sometimes on the other side of a day boundary — so the
  same query answered with tokens on a cold run and zero on a warm one. Token
  timestamps are now part of the cached time range.
- GitHub Copilot CLI token usage is no longer dropped entirely when a session
  changes directory after its last activity event.
- A GitHub Copilot CLI subagent no longer overwrites the model recorded for the
  foreground session, which misattributed the work that followed it.
- A GitHub Copilot CLI session whose event log never recorded a working
  directory is now credited to the repository it actually ran in, read from the
  CLI's own session store, instead of landing under the transcript directory
  with an approximate location. A directory the event log did record still
  wins, and a session store naming a repository the directory contradicts is
  recorded rather than silently preferred.
- A single unreadable row in the OpenCode database no longer discards every
  OpenCode session. OpenCode stores `time_created` as a numeric column that
  SQLite may hold as a floating-point value, which aborted the whole read. Bad
  rows are now skipped, counted, and reported.
- Sessions in the open event format that share a session id across directories
  or roles are no longer collapsed into one, which could report a foreground
  session as a subagent.
- Codex no longer double-counts a re-emitted `token_count` event whose
  cumulative total has not moved — about 2% of Codex tokens in a real sample.
- Legacy Gemini CLI `.json` sessions parse about 90× faster (6.2 s → 0.07 s on
  a 19 MB file) and are size-guarded instead of read into memory unbounded.
- Cached Codex and Gemini entries now invalidate when the out-of-band metadata
  they depend on changes, instead of being answered from a stale index.
- Renamed and moved files are counted against the path they moved *to*.
  `git log --numstat` reports a rename as a single field such as
  `src/a.rs => tests/b.rs` or `{src => tests}/helper.rs`, and that whole string
  was being treated as the path — so a file moved into `tests/` was still
  booked as source, and the ignore globs, `--path`, and `--path-exclude` never
  matched it. One real repository had 758 such entries.
- Non-ASCII paths are classified and ignored correctly. Git quotes and
  octal-escapes them by default, which broke extension detection and every
  ignore glob: `src_æøå.rs` was reported as `other` rather than `source`, and
  `node_modules/pakke_æøå.js` was counted as authored work. The same holds for
  a path holding a quote, a backslash, or a control character, which Git quotes
  whatever that setting says — `node_modules/a"b.js` is ignored again.
- A file whose name genuinely contains ` => ` is no longer mistaken for a
  renamed file. Git spelled a rename the same way, so `node_modules/a => b.js`
  arrived as `b.js`: it lost the directory the vendor rule matches on and was
  counted as authored source. Names holding `{`, `}`, a tab, or a newline are
  read correctly for the same reason. A file moved *out* of an ignored
  directory now counts as authored work from the commit that moved it, rather
  than staying ignored because of where it used to live.
- A path that is not valid UTF-8 no longer costs a repository the rest of its
  history. One such path ended the read, so every commit behind it disappeared
  from the report — silently, and with no warning. Those paths are now reported
  in their closest printable spelling and the scan continues.
- A Git author whose address contains `+` — `person+work@example.com`, the
  common form of a plus-addressed identity — no longer reports an empty
  history. `git log --author` takes a *basic* regular expression, in which `+`
  is already a literal and a backslash is what turns it into an operator, so
  escaping it asked Git for "one or more `n`" and matched nothing that address
  had ever committed. The same held for `?`, `(`, `)`, `{`, `}`, and `|` in an
  author name such as `A (Team)`.
- A release whose binaries failed to upload can no longer sit at `Latest` with
  nothing to download. The release workflow now checks the finished release
  against the assets it was supposed to carry, marks it a prerelease and fails
  the run when any are missing or when `SHA256SUMS` does not cover every binary
  — so `Latest`, `releases/latest/download/…`, and `workstats update` keep
  pointing at the last complete release. Re-running the failed jobs attaches
  the rest and restores the release to `Latest` automatically.
- CSV no longer breaks negative numbers. Formula neutralisation prefixed an
  apostrophe to any cell starting with `-`, so a negative `net_lines` shipped as
  `'-1`. Cells that parse as numbers are now left alone; genuine formulas are
  still neutralised.
- `--repo` now filters Git commits by the same three labels it already used for
  AI sessions — repository name, working directory, and source root — so a
  filter naming a source root no longer returns AI sessions with no Git output
  beside them. A filter that matches only a session's own nested working
  directory keeps its commits too: the checkout inferred from that session is
  no longer re-filtered against the repository root, which does not contain
  what the nested directory matched.
- An absurd duration such as `--gap-cap 99999999999999999999h` is a clean
  command-line error instead of a panic.
- Tests kept in a sibling project (`Arc.Core.Specs/`, `Fundamentals.Tests/`) or
  in BDD behaviour folders (`for_Subject/when_something/given/`) are counted as
  tests instead of source. Directory matching was exact, so `Core.Specs` did
  not match `specs` and whole .NET suites were reported as production code. On
  one real month this moved 1,752 files and ~66k changed lines out of `source`,
  taking the test-to-source ratio from 0.20 to 1.36.
- Generated and vendor directories at the repository root — `node_modules/`,
  `dist/`, `build/`, `bin/`, `vendor/`, and the rest — are ignored again. Git
  reports repository-relative paths, so a top-level directory had nothing
  before the first slash and escaped every `*/directory/*` rule, inflating
  additions, deletions, file counts, and work composition. Only nested copies
  were being ignored. The same root anchoring now applies to
  `--path-exclude` patterns written in that shape.
- `--raw` no longer reads as though each model belonged to the provider above
  it. The per-model figures were indented under the per-provider list, but they
  have always been totals across every provider. Provider and model are now two
  separately headed lists at the same indent, and a model list cut short says
  how many more there are.
- The human-work sparkline covers the rows the table actually printed. With
  `--top`, it was drawn from the whole report, so the picture disagreed with the
  numbers under it. It also names its direction now: oldest to newest, while
  the table lists rows newest first.
- The count of hidden diagnostics is the number of warnings raised, not the
  number the report kept. Only the first hundred are stored, so a run with more
  than that understated how much it was not showing.
- A crafted repository name, path, or warning can no longer reorder the line it
  appears on. Direction-override characters are replaced along with control
  characters everywhere text is drawn: the table, `--raw`, the CSV, the
  warnings, and every panel of `workstats ui`. A warning clipped at 200
  characters now ends in `…` instead of stopping mid-sentence.
- `--format json` carries the name a repository actually has. Replacement used
  to happen once, in the grouping key, so all three formats named a row the same
  way — but a key is an identifier that `jq`, a spreadsheet, and this tool's own
  explorer join back to the checkout, and a substituted character silently
  breaks that join. Worse, the key was also the bucket, so two repositories
  differing only by a replaced character collapsed into one row and under-counted
  both. Safety now belongs to the formats a terminal draws — the table, `--raw`
  and the CSV, which is read with `cat` as often as by a spreadsheet — while
  JSON is left faithful, where RFC 8259 escaping already makes a control
  character inert.
- A session with no recorded model is spelled `(no model)` throughout the table
  and `--raw`, rather than `unknown`, `<synthetic>`, or a bare dash depending on
  which adapter it came from — three spellings that split one figure across
  three rows. `--format json` and `--format csv` still carry the raw values.
- A zero is written as `0.0` rather than `-0.0`. Rounding kept the sign of what
  it was given, so a total that reached zero from below — a history with no
  human time in it, most often — produced a `-0.0` in JSON and CSV that reads
  like a bug and that some consumers stringify as one. Every derived seconds and
  share field is normalised at the point it is rounded.
- Counts agree with the nouns beside them: `1 commit`, not `1 commits`. This
  covers the summary lines, the truncation notes under the table and the model
  lists, the diagnostics footer, and the row counter in `workstats ui`.
- A long model id in `--raw` no longer pushes the figure beside it out of line.
  Bedrock-style ids run past the width of the name column, which was padded to a
  minimum rather than clipped to a maximum; names are now shortened from the
  left, keeping the version on the end that tells two builds of one model apart.
- Git history is now read from every local branch, plus `HEAD` for a detached
  checkout, rather than only the branch that happens to be checked out. Work
  done on other branches was missing from reports until it was merged. A commit
  reachable from several branches is still counted once, and remote-tracking
  branches are not read, so a `git fetch` never changes a report.
- The report window is decided by when a commit was authored, not when it was
  last committed. Git's own `--since`/`--until` use the committer date, so a
  commit written in March and then rebased or amended in May fell out of a
  March report. workstats now hands Git a lower bound widened by 30 days to keep
  the history walk short and applies the exact window itself on the author date.

## 1.0.0 — 2026-08-18

### Removed

- **Breaking:** the `gitstats` alias and every remnant of it — the installed
  `gitstats` command, its Homebrew symlink, the legacy-entrypoint notice and
  `WORKSTATS_LEGACY_ENTRYPOINT`, and the `GITSTATS_DIR` / `GITSTATS_AUTHOR`
  environment fallbacks. Use `workstats`, `WORKSTATS_DIR`, and
  `WORKSTATS_AUTHOR` instead.

## 0.8.0 — 2026-08-18

### Added

- Work composition: changed Git lines bucketed into `source`, `test`, `docs`,
  `config`, `assets`, and `other` from the file path alone, with a
  test-lines-per-source-line ratio. Shown in the dashboard, per row in JSON,
  and as `{area}_files` / `{area}_additions` / `{area}_deletions` columns in
  CSV. It measures churn, not the size of the codebase.
- Change shapes: each commit described as `new code`, `revision`, `removal`,
  `tests`, `docs`, `config`, `assets`, or `mixed` from the area holding at
  least 60% of its changed lines and its addition/deletion balance. Commit
  messages and file contents are never read.
- A committed-output count pairing foreground AI sessions with authored
  commits in the same repository within one `--human-idle` window. Sessions in
  repositories Git did not scan are excluded from both sides, so the remainder
  genuinely reflects reading, review, and uncommitted work.

## 0.7.0 — 2026-08-17

### Added

- Token usage tracking (input, output, cache-read, cache-creation) for Claude
  Code, Codex, GitHub Copilot CLI, and Gemini CLI, grouped by the existing
  `root`, `repo`, `cwd`, `provider`, `model`, `day`, and `month` dimensions. A
  `Tokens` summary line, table column, and `--raw` provider/model breakdown,
  plus token fields in JSON and CSV output.
- `workstats update` and `workstats update --check` to explicitly check for
  and install newer releases from GitHub, verifying the download against the
  release's published `SHA256SUMS` before replacing the running binary.
- An opt-in, throttled (~daily) background update check with a one-line
  footer notice (`--check-updates`, `WORKSTATS_CHECK_UPDATES`, or
  `check_updates` in the config file; suppressible with `--no-update-check` /
  `WORKSTATS_NO_UPDATE_CHECK`). Normal runs remain fully local unless
  explicitly opted in.

### Changed

- Releases are now cut automatically from a merged pull request's `major` /
  `minor` / `patch` label instead of a manually pushed `v*` tag, and publish a
  Homebrew formula alongside the binaries.

## 0.6.1 — 2026-08-16

- Stopped treating dense autonomous foreground transcript output as continuous human presence.
- Replaced per-event activity signals with bounded foreground session start/end evidence.
- Made repository-filtered runs infer locally available Git checkouts from matching AI sessions.
- Added regression coverage for unattended agent output and Git roots outside `--dir`.

## 0.6.0 — 2026-08-15

- Made the human-work estimate supervision-inclusive instead of prompt-only.
- Added foreground agent activity and exact foreground interval edges as human-work signals.
- Increased the default continuity window to one hour and setup/review credit to 30 minutes.
- Added `--review-credit` while retaining `--isolated-credit` as a compatible alias.
- Continued to exclude subagents and globally deduplicate overlapping human time.

## 0.5.1 — 2026-08-15

- Removed the retired reference implementation, its project metadata, and its test suite.
- Moved the remaining behavioral checks into the native Rust test suite.
- Removed the obsolete `gitstats-legacy` installer payload; `gitstats` remains a native alias.

## 0.5.0 — 2026-08-15

- Added automatic local-history discovery with `workstats sources`.
- Added Gemini CLI, GitHub Copilot CLI, and OpenCode adapters.
- Added the content-free Workstats Events JSONL format for any CLI, IDE, or API wrapper.
- Added `workstats record` for safely appending provider-neutral activity and prompt signals.
- Replaced the closed provider enum with repeatable `--provider`, `--exclude-provider`,
  `--history PROVIDER=PATH`, and `--events FILE` options.
- Made the current directory the portable default Git scope and removed local-layout assumptions
  from repository and source-root labels.

## 0.4.0 — 2026-08-15

- Rebuilt the CLI in Rust with parallel, streaming transcript parsing.
- Added an incremental SQLite transcript index and range pruning.
- Added the human-work estimate, overlap-safe AI wall time, and agent concurrency.
- Added animated interactive progress with clean JSON and CSV output.
- Added native Windows, Linux, and macOS support and release automation.
