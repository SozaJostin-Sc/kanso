```text
                           . . .-:
                       .  .-+*****++==-:-:.
                 ..:..-=*#%@@@@@@@@%@@@%##***=.
                 .::+%@#+=*#**+++++*#%@@@@@%%@%+.
                 .+%@%**+=:           .=*%@@@@@@%-
            .+-:-#@@@#=.                 .+%@@@@@@=
            *%+*%@@++.                     :#@@@@@@=
           -@%@@@@=-                        .#@@@@@%:
           *@@@@@%.                          -@@@@@@+
          :#@@@@@@-                           %@@@@@#
          :#@@@@@%-                          .@@@@@@*
          .*@@@@@@*.                         +@@@@@@-
           =@@@@@@%#-                       =@@@@@@#.
            +@@@@@%*-..                   .+@@@@@@%-
             =%@@@@@%+-.                .=#%@@@%@#:
              .*@@@@@@@@%##*+:        .-*#%%@%%%+.
                :+%@@@@@@@@@@@+.    .:==#%#*##=.
                   -*%@@@@@@@@#     .:==--==:
                      :=****+=       .:::.

##     ##       ##        ###      ##    .#####.      .######.
##   ##        ####       ## ##    ##   ##     '#    ##      ##
## ##         ##  ##      ##  ##   ##    '#####.    ##        ##
####         ##    ##     ##   ##  ##         '##   ##        ##
##   ##     ##########    ##    ## ##   #.     ##    ##      ##
##     ##  ##        ##   ##      ###    '#####'      '######'
```

**Kanso** is a fast, minimalist terminal project and task manager written in **Rust**. It is designed to live directly in your command-line workflow—either scoped locally per repository (`.kanso.json`) or globally across your system.

---

## Highlights

| Capability | Description |
| :--- | :--- |
| **Native Speed** | Compiled Rust binary with instant startup and zero runtime dependencies. |
| **Local & Global Scope** | Per-project `.kanso.json` with upward directory discovery (like `git`), or global storage at `~/.local/share/kanso/db.json`. |
| **Subtasks** | Nest subtasks under any parent task (`--parent`) with indented list views and cascade deletion. |
| **Time Tracking** | Optional estimated (`--est`) and dedicated (`--spent`, `--add-spent`) time tracking (`30m`, `2h`, `1h30m`, `1.5h`). |
| **Automatic Timestamps** | Records `started_at` on `doing` and `finished_at` on `done`; hidden by default and viewable on demand (`--dates`). |
| **Version History** | Every status transition or edit saves a snapshot of the previous state (`kanso history <id>`). |
| **Comments** | Attach and review timestamped comments on any task (`kanso comment`). |
| **Fast Search** | Case-insensitive search across task titles and descriptions (`kanso search` / `kanso find`). |
| **Kanban & Markdown** | Terminal Kanban board (`TODO` / `DOING` / `DONE`) and clean Markdown export (`kanso export`). |
| **Bilingual UI (i18n)** | Full support for English (`en`) and Spanish (`es`), configurable globally or per command. |

---

## Installation

### Quick Install (Recommended)

Run the included installer script to compile the release binary and install `kanso` into `~/.local/bin`:

```bash
./install.sh
```

Custom installation directory or uninstall:

```bash
./install.sh --prefix /usr/local/bin
./install.sh --uninstall
```

### Manual Build from Source

```bash
cargo build --release
cp target/release/kanso ~/.local/bin/kanso
```

Verify installation from any directory:

```bash
kanso --help
```

---

## Quick Start

### 1. Initialize a Project

```bash
cd /path/to/your-project
kanso init "My Project"
```

This creates `.kanso.json` in the project root. Running `kanso` from any nested subdirectory automatically resolves the root `.kanso.json`. If no name is provided, the current directory name is used.

### 2. Create Tasks and Subtasks

```bash
# Create a task with priority and optional time estimates
kanso add "Set up PostgreSQL schema" --prio high --est 2h

# Create a subtask under task #1 (inherits project automatically)
kanso add "Write migration scripts" --parent 1 --est 45m --spent 15m

# Create a task with a description
kanso add "Implement JWT auth" -d "Support access and refresh tokens"
```

### 3. Edit Tasks and Log Time

Every edit records a snapshot of the previous version in the task history:

```bash
kanso edit 1 --title "Set up PostgreSQL & indexes" --add-spent 30m
kanso edit 1 --est 3h --spent 1h15m --prio high
```

### 4. Kanban Board & Status Transitions

Moving a task to `doing` records its start timestamp; moving it to `done` records its finish timestamp:

```bash
kanso mv 1 doing
kanso board
kanso mv 1 done
```

Example board output:

```text
=== BOARD: My Project ===
┌────────────────────────────┬────────────────────────────┬────────────────────────────┐
│          TODO (1)          │         DOING (1)          │          DONE (1)          │
├────────────────────────────┼────────────────────────────┼────────────────────────────┤
│! #2 Write migration scrip… │• #3 Implement JWT auth     │! #1 Set up PostgreSQL & … │
└────────────────────────────┴────────────────────────────┴────────────────────────────┘
```

### 5. List and Search Tasks

```bash
# List all tasks (subtasks are indented under their parent)
kanso ls

# Include optional start/finish timestamps
kanso ls --dates

# Filter by status or project
kanso ls -s doing
kanso ls -p "My Project"

# Search by title or description (alias: find)
kanso search "jwt"
kanso find "migration" -s todo --dates
```

### 6. Inspect Details, Dates, History, and Comments

```bash
kanso show 1
kanso show 1 --dates       # Include start and finish timestamps
kanso show 1 --history     # Include previous versions
kanso show 1 --all         # Include both timestamps and history

# View history directly
kanso history 1

# Add or list comments
kanso comment 1 "Ready for code review"
kanso comment 1
```

### 7. Delete Tasks

```bash
kanso rm 1
```

Deleting a parent task cascades to its subtasks.

### 8. Export to Markdown

```bash
# Export project summary
kanso export

# Export a single task with subtasks, timestamps, and comments
kanso export 1 -o docs/task-1.md
```

### 9. Language Settings (`en` / `es`)

```bash
# Check current language
kanso lang

# Set default language globally
kanso lang en
kanso lang es

# Override language for a single command
kanso --lang en board
```

---

## Global Mode (Multi-Project)

When executed outside a directory containing `.kanso.json`, Kanso uses `~/.local/share/kanso/db.json`:

```bash
kanso project ls
kanso project add backend-api
kanso add "Build REST endpoints" --project backend-api
kanso board --project backend-api
```

---

## Command Reference

| Command | Description |
| :--- | :--- |
| `kanso init [name]` | Initialize a local `.kanso.json` in the current directory |
| `kanso add <title> [--parent id] [--est 2h] [--spent 30m]` | Create a task or subtask |
| `kanso edit <id> [--title] [--desc] [--prio] [--est] [--spent] [--add-spent]` | Edit a task and store previous version in history |
| `kanso mv <id> <todo\|doing\|done>` | Change task status (updates timestamps and history) |
| `kanso ls [-s status] [-p project] [--dates]` | List tasks and indented subtasks |
| `kanso search <query> [-s status] [-p project] [--dates]` | Search tasks by title or description (alias: `find`) |
| `kanso show <id> [--dates] [--history] [--all]` | Display task details, subtasks, and comments |
| `kanso comment <id> ["text"]` | Add or list comments on a task |
| `kanso history <id>` | View version history of a task |
| `kanso board [-p project]` | Display terminal Kanban board |
| `kanso export [id] [-o output.md]` | Export board or task to Markdown |
| `kanso project [ls\|add\|rm]` | Manage global projects |
| `kanso lang [en\|es]` | View or switch interface language |
| `kanso rm <id>` | Delete a task and its subtasks |
| `kanso --help` | Display help in the active language |

---

## Development & Testing

For architecture details and workflow examples, see [docs/MANUAL.md](docs/MANUAL.md).

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## License

MIT
