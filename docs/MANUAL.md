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

# Kanso User Manual & Architecture Guide

## 1. Purpose

**Kanso** provides a lightweight, offline-first project and task tracking system built for terminal workflows:

1. Zero external services or heavy web interfaces.
2. Seamless integration alongside `git`, `cargo`, `npm`, and terminal editors.
3. Dual storage model supporting both per-repository tracking (`.kanso.json`) and global multi-project management.

---

## 2. Storage Architecture

### Local Mode (Per Repository)

Running `kanso init`:

- Creates a `.kanso.json` file in the current directory.
- Any command executed inside that directory or any nested subdirectory traverses upward until `.kanso.json` is found.
- All tasks, subtasks, comments, timestamps, and version history are stored in `.kanso.json`.
- You can commit `.kanso.json` to share tasks with a team, or add it to `.gitignore` for personal tracking.

### Global Mode

When executed outside a directory tree containing `.kanso.json`:

- Kanso reads and writes to `~/.local/share/kanso/db.json` (following the XDG Base Directory specification).
- Use `kanso project add <name>`, `kanso project ls`, and `kanso project rm <name>` to organize multiple independent projects.

### Language Configuration

- Language preference (`en` or `es`) is persisted in `~/.config/kanso/config.json` via `kanso lang <en|es>`.
- Any command can temporarily override the configured language with `--lang <en|es>` or the `KANSO_LANG` environment variable.

---

## 3. Data Model & Lifecycle

### Tasks and Subtasks

- Tasks belong to a project and start in `TODO` status.
- Subtasks are created with `--parent <id>`, inherit the parent's project automatically, and are displayed indented under their parent in `kanso ls`.
- Deleting a parent task (`kanso rm <id>`) recursively deletes all descendant subtasks.

### Time Tracking

- `--est <duration>` sets an optional estimated time.
- `--spent <duration>` sets total time spent; `--add-spent <duration>` increments existing time spent via `kanso edit`.
- Supported duration formats: `30m`, `2h`, `1h30m`, `1.5h`, or plain integer minutes (e.g. `45`).

### Automatic Start & Finish Dates

- Moving a task to `doing` records `started_at` (if not already set) and clears `finished_at`.
- Moving a task to `done` records `finished_at`.
- Moving a task back to `todo` clears `finished_at`.
- Dates are hidden by default to keep output clean and can be viewed on demand with `--dates` or `--all`.

### Version History

- Every `kanso mv` and `kanso edit` operation saves an immutable `IssueSnapshot` (version number, timestamp, change summary, and previous field values) before applying changes.
- Inspect previous versions at any time with `kanso history <id>` or `kanso show <id> --history`.

---

## 4. Typical Workflow

```bash
# 1. Initialize a project
cd ~/projects/sales-service
kanso init "Sales Service"

# 2. Create backlog tasks and subtasks
kanso add "Design database schema" --prio high --est 2h
kanso add "Write user migrations" --parent 1 --est 45m
kanso add "Implement JWT authentication" -d "Access + refresh tokens" --est 3h

# 3. Inspect the Kanban board
kanso board

# 4. Start work, log time, and add notes
kanso mv 1 doing
kanso edit 1 --add-spent 45m
kanso comment 1 "Indexed foreign keys for faster joins"
kanso mv 1 done

# 5. Find a task by name when you do not remember its ID
kanso search "jwt"

# 6. Review full details including dates and version history
kanso show 1 --all

# 7. Export progress report to Markdown
kanso export -o PROJECT_STATUS.md
```
