mod i18n;
mod models;
mod storage;

use chrono::{DateTime, Utc};
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use colored::*;
use i18n::Texts;
use models::{Comment, Database, Issue, Lang, Priority, Status};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

const LOGO: &str = r#"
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
"#;

#[derive(Parser)]
#[command(
    name = "kanso",
    about = "Gestor minimalista de proyectos y tareas para la terminal",
    before_help = LOGO,
    arg_required_else_help = true
)]
struct Cli {
    /// Interface language (es | en)
    #[arg(long, global = true, value_enum)]
    lang: Option<Lang>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a local Kanso project in the current directory
    Init {
        /// Project name (defaults to the current folder name)
        name: Option<String>,
    },
    /// Manage projects
    Project {
        #[command(subcommand)]
        action: ProjectAction,
    },
    /// Create a new task or subtask
    Add {
        /// Task title
        title: String,
        /// Target project
        #[arg(short, long)]
        project: Option<String>,
        /// Parent task ID (to create a subtask)
        #[arg(short = 'P', long)]
        parent: Option<u32>,
        /// Priority (low, med, high)
        #[arg(long, value_enum, default_value_t = Priority::Med)]
        prio: Priority,
        /// Optional detailed description
        #[arg(short, long)]
        desc: Option<String>,
        /// Optional estimated time (e.g. 30m, 2h, 1h30m)
        #[arg(long)]
        est: Option<String>,
        /// Optional time spent (e.g. 15m, 1h)
        #[arg(long)]
        spent: Option<String>,
    },
    /// List tasks
    Ls {
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long, value_enum)]
        status: Option<Status>,
        /// Show start and finish dates
        #[arg(long)]
        dates: bool,
    },
    /// Show task details
    Show {
        id: u32,
        /// Show start and finish dates
        #[arg(long)]
        dates: bool,
        /// Show version history
        #[arg(long)]
        history: bool,
        /// Show all information (dates + history)
        #[arg(short, long)]
        all: bool,
    },
    /// Edit an existing task (saves previous version to history)
    Edit {
        id: u32,
        /// New title
        #[arg(short, long)]
        title: Option<String>,
        /// New description
        #[arg(short, long)]
        desc: Option<String>,
        /// New priority
        #[arg(long, value_enum)]
        prio: Option<Priority>,
        /// New estimated time (e.g. 2h, 45m)
        #[arg(long)]
        est: Option<String>,
        /// New total time spent (e.g. 1h30m)
        #[arg(long)]
        spent: Option<String>,
        /// Add time spent to existing value (e.g. 30m)
        #[arg(long = "add-spent")]
        add_spent: Option<String>,
    },
    /// Change task status
    Mv {
        id: u32,
        #[arg(value_enum)]
        status: Status,
    },
    /// Delete a task
    Rm { id: u32 },
    /// View interactive Kanban board in terminal
    Board {
        #[arg(short, long)]
        project: Option<String>,
    },
    /// Search tasks by name or description
    #[command(visible_alias = "find")]
    Search {
        /// Search query (case-insensitive)
        query: String,
        /// Filter by project
        #[arg(short, long)]
        project: Option<String>,
        /// Filter by status
        #[arg(short, long, value_enum)]
        status: Option<Status>,
        /// Show start and finish dates
        #[arg(long)]
        dates: bool,
    },
    /// Add or list comments on a task
    Comment {
        id: u32,
        /// Comment text (lists existing comments if omitted)
        text: Option<String>,
    },
    /// View version history of a task
    History { id: u32 },
    /// Export a task or project to Markdown (.md)
    Export {
        /// Issue ID to export (exports project summary if omitted)
        id: Option<u32>,
        /// Filter by project (when ID is omitted)
        #[arg(short, long)]
        project: Option<String>,
        /// Output file path (.md)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// View or change interface language (es | en)
    Lang {
        /// Target language (es | en)
        lang: Option<Lang>,
    },
}

#[derive(Subcommand)]
enum ProjectAction {
    Add { name: String },
    Ls,
    Rm { name: String },
}

fn detect_initial_lang() -> Lang {
    let args: Vec<String> = env::args().collect();
    for (idx, arg) in args.iter().enumerate() {
        if arg == "--lang" {
            if let Some(val) = args.get(idx + 1) {
                if val.eq_ignore_ascii_case("en") {
                    return Lang::En;
                } else if val.eq_ignore_ascii_case("es") {
                    return Lang::Es;
                }
            }
        } else if let Some(val) = arg.strip_prefix("--lang=") {
            if val.eq_ignore_ascii_case("en") {
                return Lang::En;
            } else if val.eq_ignore_ascii_case("es") {
                return Lang::Es;
            }
        }
    }

    if let Ok(env_lang) = env::var("KANSO_LANG") {
        if env_lang.eq_ignore_ascii_case("en") {
            return Lang::En;
        } else if env_lang.eq_ignore_ascii_case("es") {
            return Lang::Es;
        }
    }

    storage::load_config().lang
}

fn build_localized_command(txt: &'static Texts) -> clap::Command {
    Cli::command()
        .about(txt.cli_about)
        .mut_subcommand("init", |s| s.about(txt.cmd_init_about))
        .mut_subcommand("project", |s| s.about(txt.cmd_project_about))
        .mut_subcommand("add", |s| s.about(txt.cmd_add_about))
        .mut_subcommand("ls", |s| s.about(txt.cmd_ls_about))
        .mut_subcommand("show", |s| s.about(txt.cmd_show_about))
        .mut_subcommand("edit", |s| s.about(txt.cmd_edit_about))
        .mut_subcommand("mv", |s| s.about(txt.cmd_mv_about))
        .mut_subcommand("rm", |s| s.about(txt.cmd_rm_about))
        .mut_subcommand("board", |s| s.about(txt.cmd_board_about))
        .mut_subcommand("search", |s| s.about(txt.cmd_search_about))
        .mut_subcommand("comment", |s| s.about(txt.cmd_comment_about))
        .mut_subcommand("history", |s| s.about(txt.cmd_history_about))
        .mut_subcommand("export", |s| s.about(txt.cmd_export_about))
        .mut_subcommand("lang", |s| s.about(txt.cmd_lang_about))
}

fn parse_duration_minutes(input: &str) -> Result<u32, String> {
    let s = input.trim().to_lowercase();
    if s.is_empty() {
        return Err(input.to_string());
    }

    if let Ok(mins) = s.parse::<u32>() {
        return Ok(mins);
    }

    if let Some(h_part) = s.strip_suffix('h') {
        if let Ok(hours) = h_part.parse::<f64>() {
            if hours >= 0.0 {
                return Ok((hours * 60.0).round() as u32);
            }
        }
    }

    let mut total_mins: u32 = 0;
    let mut num_buf = String::new();
    let mut matched_unit = false;

    for ch in s.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            num_buf.push(ch);
        } else if ch == 'h' || ch == 'm' {
            if num_buf.is_empty() {
                return Err(input.to_string());
            }
            let val: f64 = num_buf.parse().map_err(|_| input.to_string())?;
            if val < 0.0 {
                return Err(input.to_string());
            }
            if ch == 'h' {
                total_mins = total_mins.saturating_add((val * 60.0).round() as u32);
            } else {
                total_mins = total_mins.saturating_add(val.round() as u32);
            }
            num_buf.clear();
            matched_unit = true;
        } else if !ch.is_whitespace() {
            return Err(input.to_string());
        }
    }

    if !num_buf.is_empty() || !matched_unit {
        return Err(input.to_string());
    }

    Ok(total_mins)
}

fn format_duration(mins: u32) -> String {
    let h = mins / 60;
    let m = mins % 60;
    if h > 0 && m > 0 {
        format!("{}h {}m", h, m)
    } else if h > 0 {
        format!("{}h", h)
    } else {
        format!("{}m", m)
    }
}

fn format_dt(dt: DateTime<Utc>) -> String {
    dt.format("%Y-%m-%d %H:%M UTC").to_string()
}

fn get_active_project_name(db: &Database, explicit: Option<String>) -> String {
    if let Some(p) = explicit {
        return p;
    }
    if storage::is_local_project() {
        if let Some(first) = db.projects.first() {
            return first.clone();
        }
    }
    "general".to_string()
}

fn handle_init(name: Option<String>, txt: &Texts) {
    let current_dir = match env::current_dir() {
        Ok(d) => d,
        Err(e) => {
            eprintln!(
                "{} {}: {}",
                txt.error_prefix.red().bold(),
                txt.err_cur_dir,
                e
            );
            process::exit(1);
        }
    };

    let kanso_file = current_dir.join(".kanso.json");
    if kanso_file.exists() {
        eprintln!(
            "{} {} {}",
            txt.notice_prefix.yellow().bold(),
            txt.init_already_exists,
            kanso_file.display()
        );
        return;
    }

    let project_name = name.unwrap_or_else(|| {
        current_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("proyecto")
            .to_string()
    });

    let db = Database {
        next_id: 1,
        projects: vec![project_name.clone()],
        issues: Vec::new(),
    };

    let json = serde_json::to_string_pretty(&db).expect("Failed to serialize local db");
    if let Err(e) = fs::write(&kanso_file, json) {
        eprintln!(
            "{} {}: {}",
            txt.error_prefix.red().bold(),
            txt.err_write_file,
            e
        );
        process::exit(1);
    }

    println!("{} {}", "✔".green().bold(), txt.init_success);
    println!("  • {}: {}", txt.init_name_label, project_name.bold());
    println!(
        "  • {}: {}",
        txt.init_file_label,
        kanso_file.display().to_string().cyan()
    );
    println!(
        "\n{} {} {} {}",
        txt.init_hint_1,
        "kanso add \"...\"".bold(),
        txt.init_hint_2,
        "kanso board".bold()
    );
}

fn main() {
    let initial_lang = detect_initial_lang();
    let initial_txt = i18n::t(initial_lang);
    let matches = build_localized_command(initial_txt).get_matches();
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());

    let active_lang = cli.lang.unwrap_or(initial_lang);
    let txt = i18n::t(active_lang);

    let Some(command) = cli.command else {
        return;
    };

    match command {
        Commands::Init { name } => {
            println!("{}", LOGO);
            handle_init(name, txt);
            return;
        }
        Commands::Lang { lang } => {
            handle_lang(lang, active_lang, txt);
            return;
        }
        _ => {}
    }

    let mut db = storage::load_db().unwrap_or_else(|e| {
        eprintln!("{} {}", txt.err_load_db.red().bold(), e);
        process::exit(1);
    });

    let modified = match command {
        Commands::Init { .. } | Commands::Lang { .. } => unreachable!(),
        Commands::Project { action } => handle_project(&mut db, action, txt),
        Commands::Add {
            title,
            project,
            parent,
            prio,
            desc,
            est,
            spent,
        } => {
            let est_mins = parse_optional_duration(est, txt);
            let spent_mins = parse_optional_duration(spent, txt);
            handle_add(
                &mut db, title, project, parent, prio, desc, est_mins, spent_mins, txt,
            )
        }
        Commands::Ls {
            project,
            status,
            dates,
        } => {
            let target_proj = if project.is_none() && storage::is_local_project() {
                db.projects.first().cloned()
            } else {
                project
            };
            handle_ls(&db, target_proj, status, dates, txt);
            false
        }
        Commands::Show {
            id,
            dates,
            history,
            all,
        } => {
            handle_show(&db, id, dates || all, history || all, txt);
            false
        }
        Commands::Edit {
            id,
            title,
            desc,
            prio,
            est,
            spent,
            add_spent,
        } => {
            let est_mins = parse_optional_duration(est, txt);
            let spent_mins = parse_optional_duration(spent, txt);
            let add_spent_mins = parse_optional_duration(add_spent, txt);
            handle_edit(
                &mut db,
                id,
                title,
                desc,
                prio,
                est_mins,
                spent_mins,
                add_spent_mins,
                txt,
            )
        }
        Commands::Mv { id, status } => handle_mv(&mut db, id, status, txt),
        Commands::Rm { id } => handle_rm(&mut db, id, txt),
        Commands::Board { project } => {
            let target_proj = if project.is_none() && storage::is_local_project() {
                db.projects.first().cloned()
            } else {
                project
            };
            handle_board(&db, target_proj, txt);
            false
        }
        Commands::Search {
            query,
            project,
            status,
            dates,
        } => {
            let target_proj = if project.is_none() && storage::is_local_project() {
                db.projects.first().cloned()
            } else {
                project
            };
            handle_search(&db, &query, target_proj, status, dates, txt);
            false
        }
        Commands::Comment { id, text } => handle_comment(&mut db, id, text, txt),
        Commands::History { id } => {
            handle_history(&db, id, txt);
            false
        }
        Commands::Export {
            id,
            project,
            output,
        } => {
            let target_proj = if project.is_none() && storage::is_local_project() {
                db.projects.first().cloned()
            } else {
                project
            };
            handle_export(&db, id, target_proj, output, txt);
            false
        }
    };

    if modified {
        if let Err(e) = storage::save_db(&db) {
            eprintln!("{} {}", txt.err_save_db.red().bold(), e);
            process::exit(1);
        }
    }
}

fn parse_optional_duration(val: Option<String>, txt: &Texts) -> Option<u32> {
    val.map(|raw| {
        parse_duration_minutes(&raw).unwrap_or_else(|bad| {
            eprintln!(
                "{} {} '{}'",
                txt.error_prefix.red().bold(),
                txt.err_invalid_duration,
                bad
            );
            process::exit(1);
        })
    })
}

fn handle_lang(new_lang: Option<Lang>, current_lang: Lang, txt: &Texts) {
    match new_lang {
        Some(l) => {
            let mut cfg = storage::load_config();
            cfg.lang = l;
            if let Err(e) = storage::save_config(&cfg) {
                eprintln!("{} {}", txt.error_prefix.red().bold(), e);
                process::exit(1);
            }
            let new_txt = i18n::t(l);
            println!("{} {}", "✔".green(), new_txt.lang_updated);
        }
        None => {
            let code = match current_lang {
                Lang::Es => "es (Español)",
                Lang::En => "en (English)",
            };
            println!("{} {}", txt.lang_current.bold(), code.cyan());
        }
    }
}

fn handle_project(db: &mut Database, action: ProjectAction, txt: &Texts) -> bool {
    match action {
        ProjectAction::Add { name } => {
            if db.projects.contains(&name) {
                println!("{}", txt.proj_exists.replacen("{}", &name, 1));
                return false;
            }
            db.projects.push(name.clone());
            println!(
                "{} {}",
                "✔".green(),
                txt.proj_created.replacen("{}", &name.bold().to_string(), 1)
            );
            true
        }
        ProjectAction::Ls => {
            println!("{}", txt.proj_header.bold().underline());
            for p in &db.projects {
                let count = db
                    .issues
                    .iter()
                    .filter(|i| i.project == *p && i.status != Status::Done)
                    .count();
                println!("• {} ({} {})", p.cyan(), count, txt.proj_open_suffix);
            }
            false
        }
        ProjectAction::Rm { name } => {
            if name == "general" {
                println!("{}", txt.proj_cant_delete_general.yellow());
                return false;
            }
            if let Some(pos) = db.projects.iter().position(|p| p == &name) {
                db.projects.remove(pos);
                for issue in &mut db.issues {
                    if issue.project == name {
                        issue.project = "general".to_string();
                    }
                }
                println!(
                    "{} {}",
                    "✔".green(),
                    txt.proj_deleted.replacen("{}", &name, 1)
                );
                true
            } else {
                println!("{}", txt.proj_not_found.replacen("{}", &name, 1));
                false
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_add(
    db: &mut Database,
    title: String,
    project: Option<String>,
    parent_id: Option<u32>,
    prio: Priority,
    desc: Option<String>,
    est_mins: Option<u32>,
    spent_mins: Option<u32>,
    txt: &Texts,
) -> bool {
    let target_proj = if let Some(pid) = parent_id {
        let Some(parent_issue) = db.issues.iter().find(|i| i.id == pid) else {
            eprintln!(
                "{} {}",
                txt.error_prefix.red().bold(),
                txt.parent_not_found.replacen("{}", &pid.to_string(), 1)
            );
            return false;
        };
        project.unwrap_or_else(|| parent_issue.project.clone())
    } else {
        get_active_project_name(db, project)
    };

    if !db.projects.contains(&target_proj) {
        db.projects.push(target_proj.clone());
    }

    let issue = Issue {
        id: db.next_id,
        project: target_proj.clone(),
        parent_id,
        title: title.clone(),
        description: desc,
        status: Status::Todo,
        priority: prio,
        created_at: Utc::now(),
        started_at: None,
        finished_at: None,
        estimated_minutes: est_mins,
        spent_minutes: spent_mins,
        comments: Vec::new(),
        history: Vec::new(),
    };

    if let Some(pid) = parent_id {
        let msg = txt
            .created_subtask
            .replacen("{}", &issue.id.to_string(), 1)
            .replacen("{}", &issue.title.bold().to_string(), 1)
            .replacen("{}", &pid.to_string(), 1)
            .replacen("{}", &issue.project.cyan().to_string(), 1);
        println!("{} {}", "✔".green(), msg);
    } else {
        let msg = txt
            .created_task
            .replacen("{}", &issue.id.to_string(), 1)
            .replacen("{}", &issue.title.bold().to_string(), 1)
            .replacen("{}", &issue.project.cyan().to_string(), 1);
        println!("{} {}", "✔".green(), msg);
    }

    db.issues.push(issue);
    db.next_id += 1;
    true
}

fn format_issue_line(i: &Issue, indent: bool, show_dates: bool, show_parent_tag: bool) -> String {
    let tag = match i.priority {
        Priority::High => " HIGH ".on_red().white().bold(),
        Priority::Med => " MED  ".on_yellow().black(),
        Priority::Low => " LOW  ".on_blue().white(),
    };

    let st = match i.status {
        Status::Todo => "TODO".normal(),
        Status::Doing => "DOING".yellow().bold(),
        Status::Done => "DONE".green(),
    };

    let prefix = if indent { "  ↳ " } else { "" };

    let mut extras = Vec::new();
    if show_parent_tag {
        if let Some(pid) = i.parent_id {
            extras.push(format!("sub:#{}", pid).dimmed().to_string());
        }
    }
    if let Some(est) = i.estimated_minutes {
        extras.push(format!("est:{}", format_duration(est)).dimmed().to_string());
    }
    if let Some(spent) = i.spent_minutes {
        extras.push(
            format!("spent:{}", format_duration(spent))
                .cyan()
                .to_string(),
        );
    }
    if !i.comments.is_empty() {
        extras.push(format!("💬{}", i.comments.len()).dimmed().to_string());
    }
    if show_dates {
        if let Some(s) = i.started_at {
            extras.push(
                format!("▶ {}", s.format("%Y-%m-%d %H:%M"))
                    .dimmed()
                    .to_string(),
            );
        }
        if let Some(f) = i.finished_at {
            extras.push(
                format!("■ {}", f.format("%Y-%m-%d %H:%M"))
                    .green()
                    .to_string(),
            );
        }
    }

    let extra_str = if extras.is_empty() {
        String::new()
    } else {
        format!("  [{}]", extras.join(" | "))
    };

    format!(
        "{}#{:<3} [{}] {:<6} {:<10} {}{}",
        prefix,
        i.id,
        st,
        tag,
        i.project.cyan(),
        i.title.bold(),
        extra_str
    )
}

fn handle_ls(
    db: &Database,
    project: Option<String>,
    status: Option<Status>,
    show_dates: bool,
    txt: &Texts,
) {
    let filtered: Vec<&Issue> = db
        .issues
        .iter()
        .filter(|i| {
            if let Some(p) = &project {
                if &i.project != p {
                    return false;
                }
            }
            if let Some(s) = status {
                if i.status != s {
                    return false;
                }
            }
            true
        })
        .collect();

    if filtered.is_empty() {
        println!("{}", txt.no_matching_tasks.dimmed());
        return;
    }

    let visible_ids: Vec<u32> = filtered.iter().map(|i| i.id).collect();
    let mut printed_ids = Vec::new();

    for i in &filtered {
        if i.parent_id.is_none() || !i.parent_id.is_some_and(|pid| visible_ids.contains(&pid)) {
            let show_parent_tag = i.parent_id.is_some();
            println!(
                "{}",
                format_issue_line(i, false, show_dates, show_parent_tag)
            );
            printed_ids.push(i.id);

            for sub in filtered.iter().filter(|s| s.parent_id == Some(i.id)) {
                println!("{}", format_issue_line(sub, true, show_dates, false));
                printed_ids.push(sub.id);
            }
        }
    }
}

fn handle_search(
    db: &Database,
    query: &str,
    project: Option<String>,
    status: Option<Status>,
    show_dates: bool,
    txt: &Texts,
) {
    let q = query.trim().to_lowercase();
    let matches: Vec<&Issue> = db
        .issues
        .iter()
        .filter(|i| {
            if let Some(p) = &project {
                if &i.project != p {
                    return false;
                }
            }
            if let Some(s) = status {
                if i.status != s {
                    return false;
                }
            }
            let in_title = i.title.to_lowercase().contains(&q);
            let in_desc = i
                .description
                .as_deref()
                .is_some_and(|d| d.to_lowercase().contains(&q));
            in_title || in_desc
        })
        .collect();

    if matches.is_empty() {
        println!(
            "{}",
            txt.search_no_results.replacen("{}", query, 1).dimmed()
        );
        return;
    }

    let header = txt.search_results_header.replacen("{}", query, 1).replacen(
        "{}",
        &matches.len().to_string(),
        1,
    );
    println!("\n{}", header.bold().magenta());
    for i in matches {
        println!(
            "{}",
            format_issue_line(i, false, show_dates, i.parent_id.is_some())
        );
    }
    println!();
}

fn handle_show(db: &Database, id: u32, show_dates: bool, show_history: bool, txt: &Texts) {
    let Some(i) = db.issues.iter().find(|i| i.id == id) else {
        println!("{}", txt.task_not_found.replacen("{}", &id.to_string(), 1));
        return;
    };

    println!(
        "\n{}",
        txt.task_header
            .replacen("{}", &i.id.to_string(), 1)
            .bold()
            .magenta()
    );
    println!("{}: {}", txt.label_title.bold(), i.title);
    println!("{}: {}", txt.label_project.bold(), i.project.cyan());
    if let Some(pid) = i.parent_id {
        let parent_title = db
            .issues
            .iter()
            .find(|p| p.id == pid)
            .map(|p| p.title.as_str())
            .unwrap_or("");
        println!("{}: #{} ({})", txt.label_parent.bold(), pid, parent_title);
    }
    println!("{}: {}", txt.label_status.bold(), i.status);
    println!("{}: {}", txt.label_priority.bold(), i.priority);
    println!("{}: {}", txt.label_created.bold(), format_dt(i.created_at));

    if show_dates {
        let started = i
            .started_at
            .map(format_dt)
            .unwrap_or_else(|| txt.label_not_started.dimmed().to_string());
        let finished = i
            .finished_at
            .map(format_dt)
            .unwrap_or_else(|| txt.label_not_finished.dimmed().to_string());
        println!("{}: {}", txt.label_started.bold(), started);
        println!("{}: {}", txt.label_finished.bold(), finished);
    }

    if let Some(est) = i.estimated_minutes {
        println!("{}: {}", txt.label_est_time.bold(), format_duration(est));
    }
    if let Some(spent) = i.spent_minutes {
        println!(
            "{}: {}",
            txt.label_spent_time.bold(),
            format_duration(spent).cyan()
        );
    }

    if let Some(desc) = &i.description {
        println!("{}:\n{}", txt.label_description.bold(), desc);
    }

    let subtasks: Vec<&Issue> = db
        .issues
        .iter()
        .filter(|s| s.parent_id == Some(i.id))
        .collect();
    if !subtasks.is_empty() {
        println!("\n{}:", txt.label_subtasks.bold());
        for sub in subtasks {
            println!("{}", format_issue_line(sub, true, show_dates, false));
        }
    }

    if !i.comments.is_empty() {
        println!("\n{} ({}):", txt.label_comments.bold(), i.comments.len());
        for c in &i.comments {
            println!("  • [{}] {}", format_dt(c.created_at).dimmed(), c.text);
        }
    }

    if !i.history.is_empty() {
        println!("\n{}: {}", txt.label_history_count.bold(), i.history.len());
        if show_history {
            print_history_entries(i, txt);
        }
    }

    println!();
}

#[allow(clippy::too_many_arguments)]
fn handle_edit(
    db: &mut Database,
    id: u32,
    title: Option<String>,
    desc: Option<String>,
    prio: Option<Priority>,
    est_mins: Option<u32>,
    spent_mins: Option<u32>,
    add_spent_mins: Option<u32>,
    txt: &Texts,
) -> bool {
    let Some(i) = db.issues.iter_mut().find(|i| i.id == id) else {
        println!("{}", txt.task_not_found.replacen("{}", &id.to_string(), 1));
        return false;
    };

    let mut changes = Vec::new();
    if title.is_some() {
        changes.push("title");
    }
    if desc.is_some() {
        changes.push("description");
    }
    if prio.is_some() {
        changes.push("priority");
    }
    if est_mins.is_some() {
        changes.push("estimated_time");
    }
    if spent_mins.is_some() || add_spent_mins.is_some() {
        changes.push("spent_time");
    }

    if changes.is_empty() {
        println!(
            "{}",
            txt.nothing_to_update.replacen("{}", &id.to_string(), 1)
        );
        return false;
    }

    i.record_snapshot(format!("edit: {}", changes.join(", ")));

    if let Some(t) = title {
        i.title = t;
    }
    if let Some(d) = desc {
        i.description = Some(d);
    }
    if let Some(p) = prio {
        i.priority = p;
    }
    if let Some(e) = est_mins {
        i.estimated_minutes = Some(e);
    }
    if let Some(s) = spent_mins {
        i.spent_minutes = Some(s);
    }
    if let Some(add_s) = add_spent_mins {
        i.spent_minutes = Some(i.spent_minutes.unwrap_or(0).saturating_add(add_s));
    }

    println!(
        "{} {}",
        "✔".green(),
        txt.task_updated.replacen("{}", &id.to_string(), 1)
    );
    true
}

fn handle_mv(db: &mut Database, id: u32, status: Status, txt: &Texts) -> bool {
    let Some(i) = db.issues.iter_mut().find(|i| i.id == id) else {
        println!("{}", txt.task_not_found.replacen("{}", &id.to_string(), 1));
        return false;
    };

    let old_status = i.status;
    if old_status == status {
        println!(
            "{} {}",
            "✔".green(),
            txt.task_moved.replacen("{}", &id.to_string(), 1).replacen(
                "{}",
                &status.to_string(),
                1
            )
        );
        return false;
    }

    i.record_snapshot(format!("status: {} -> {}", old_status, status));
    i.status = status;

    let now = Utc::now();
    match status {
        Status::Doing => {
            if i.started_at.is_none() {
                i.started_at = Some(now);
            }
            i.finished_at = None;
        }
        Status::Done => {
            i.finished_at = Some(now);
        }
        Status::Todo => {
            i.finished_at = None;
        }
    }

    println!(
        "{} {}",
        "✔".green(),
        txt.task_moved
            .replacen("{}", &id.to_string(), 1)
            .replacen("{}", &status.to_string(), 1)
    );
    true
}

fn collect_descendant_ids(issues: &[Issue], root_id: u32) -> Vec<u32> {
    let mut result = vec![root_id];
    let mut idx = 0;
    while idx < result.len() {
        let curr = result[idx];
        for issue in issues {
            if issue.parent_id == Some(curr) && !result.contains(&issue.id) {
                result.push(issue.id);
            }
        }
        idx += 1;
    }
    result
}

fn handle_rm(db: &mut Database, id: u32, txt: &Texts) -> bool {
    if !db.issues.iter().any(|i| i.id == id) {
        println!("{}", txt.task_not_found.replacen("{}", &id.to_string(), 1));
        return false;
    }

    let to_remove = collect_descendant_ids(&db.issues, id);
    let sub_count = to_remove.len().saturating_sub(1);
    db.issues.retain(|i| !to_remove.contains(&i.id));

    let msg = txt.task_deleted.replacen("{}", &id.to_string(), 1);
    if sub_count > 0 {
        println!(
            "{} {} (+{} {})",
            "✔".green(),
            msg,
            sub_count,
            txt.subtasks_deleted_suffix
        );
    } else {
        println!("{} {}", "✔".green(), msg);
    }
    true
}

fn handle_comment(db: &mut Database, id: u32, text: Option<String>, txt: &Texts) -> bool {
    let Some(i) = db.issues.iter_mut().find(|i| i.id == id) else {
        println!("{}", txt.task_not_found.replacen("{}", &id.to_string(), 1));
        return false;
    };

    match text {
        Some(body) => {
            let next_cid = i.comments.iter().map(|c| c.id).max().unwrap_or(0) + 1;
            i.comments.push(Comment {
                id: next_cid,
                text: body,
                created_at: Utc::now(),
            });
            let msg = txt
                .comment_added
                .replacen("{}", &next_cid.to_string(), 1)
                .replacen("{}", &id.to_string(), 1);
            println!("{} {}", "✔".green(), msg);
            true
        }
        None => {
            println!("\n{} (#{} - {}):", txt.label_comments.bold(), i.id, i.title);
            if i.comments.is_empty() {
                println!("  {}", txt.no_comments.dimmed());
            } else {
                for c in &i.comments {
                    println!(
                        "  #{} [{}] {}",
                        c.id,
                        format_dt(c.created_at).dimmed(),
                        c.text
                    );
                }
            }
            println!();
            false
        }
    }
}

fn print_history_entries(i: &Issue, txt: &Texts) {
    for snap in i.history.iter().rev() {
        println!(
            "  {} ({}) — {}: {}",
            txt.history_version
                .replacen("{}", &snap.version.to_string(), 1)
                .yellow()
                .bold(),
            format_dt(snap.changed_at).dimmed(),
            txt.history_change.bold(),
            snap.change_summary.cyan()
        );
        println!(
            "    {}: {} | {}: {} | {}: {}",
            txt.label_title,
            snap.title,
            txt.label_status,
            snap.status,
            txt.label_priority,
            snap.priority
        );
        if let Some(d) = &snap.description {
            println!("    {}: {}", txt.label_description, d);
        }
        if snap.estimated_minutes.is_some() || snap.spent_minutes.is_some() {
            let est = snap
                .estimated_minutes
                .map(format_duration)
                .unwrap_or_else(|| "-".to_string());
            let spent = snap
                .spent_minutes
                .map(format_duration)
                .unwrap_or_else(|| "-".to_string());
            println!(
                "    {}: {} | {}: {}",
                txt.label_est_time, est, txt.label_spent_time, spent
            );
        }
    }
}

fn handle_history(db: &Database, id: u32, txt: &Texts) {
    let Some(i) = db.issues.iter().find(|i| i.id == id) else {
        println!("{}", txt.task_not_found.replacen("{}", &id.to_string(), 1));
        return;
    };

    if i.history.is_empty() {
        println!(
            "{}",
            txt.history_empty
                .replacen("{}", &id.to_string(), 1)
                .dimmed()
        );
        return;
    }

    println!(
        "\n{}",
        txt.history_header
            .replacen("{}", &id.to_string(), 1)
            .bold()
            .magenta()
    );
    print_history_entries(i, txt);
    println!();
}

fn handle_board(db: &Database, project: Option<String>, txt: &Texts) {
    let issues: Vec<&Issue> = db
        .issues
        .iter()
        .filter(|i| {
            if let Some(p) = &project {
                &i.project == p
            } else {
                true
            }
        })
        .collect();

    let title = project.as_deref().unwrap_or(txt.board_all_projects);
    println!(
        "\n{}",
        format!("=== {}: {} ===", txt.board_title_prefix, title)
            .bold()
            .magenta()
    );

    let todo: Vec<&&Issue> = issues.iter().filter(|i| i.status == Status::Todo).collect();
    let doing: Vec<&&Issue> = issues
        .iter()
        .filter(|i| i.status == Status::Doing)
        .collect();
    let done: Vec<&&Issue> = issues.iter().filter(|i| i.status == Status::Done).collect();

    let col_w = 28;
    println!("┌{0:─<col_w$}┬{0:─<col_w$}┬{0:─<col_w$}┐", "");
    println!(
        "│{:^col_w$}│{:^col_w$}│{:^col_w$}│",
        format!("TODO ({})", todo.len()).bold().white(),
        format!("DOING ({})", doing.len()).bold().yellow(),
        format!("DONE ({})", done.len()).bold().green(),
    );
    println!("├{0:─<col_w$}┼{0:─<col_w$}┼{0:─<col_w$}┤", "");

    let max_rows = todo.len().max(doing.len()).max(done.len());
    for r in 0..max_rows {
        let c_todo = format_cell(todo.get(r).copied().copied(), col_w);
        let c_doing = format_cell(doing.get(r).copied().copied(), col_w);
        let c_done = format_cell(done.get(r).copied().copied(), col_w);
        println!("│{}│{}│{}│", c_todo, c_doing, c_done);
    }

    println!("└{0:─<col_w$}┴{0:─<col_w$}┴{0:─<col_w$}┘\n", "");
}

fn handle_export(
    db: &Database,
    id: Option<u32>,
    project: Option<String>,
    output: Option<PathBuf>,
    txt: &Texts,
) {
    if let Some(issue_id) = id {
        let issue = match db.issues.iter().find(|i| i.id == issue_id) {
            Some(i) => i,
            None => {
                eprintln!(
                    "{} {}",
                    txt.error_prefix.red().bold(),
                    txt.task_not_found.replacen("{}", &issue_id.to_string(), 1)
                );
                return;
            }
        };

        let subtasks: Vec<&Issue> = db
            .issues
            .iter()
            .filter(|s| s.parent_id == Some(issue.id))
            .collect();
        let md = format_issue_md(issue, &subtasks, txt);
        let default_name = format!("kanso-issue-{}.md", issue.id);
        let out_path = output.unwrap_or_else(|| PathBuf::from(default_name));

        match fs::write(&out_path, md) {
            Ok(_) => {
                let msg = txt
                    .export_task_ok
                    .replacen("{}", &issue.id.to_string(), 1)
                    .replacen("{}", &out_path.display().to_string(), 1);
                println!("{} {}", "✔".green(), msg);
            }
            Err(e) => eprintln!(
                "{} {}: {}",
                txt.error_prefix.red().bold(),
                txt.err_write_file,
                e
            ),
        }
    } else {
        let issues: Vec<&Issue> = db
            .issues
            .iter()
            .filter(|i| {
                if let Some(p) = &project {
                    &i.project == p
                } else {
                    true
                }
            })
            .collect();

        let title = project.as_deref().unwrap_or(txt.md_global);
        let md = format_board_md(title, &issues, txt);

        let default_name = match &project {
            Some(p) => format!("kanso-{}.md", p),
            None => "kanso-resumen.md".to_string(),
        };
        let out_path = output.unwrap_or_else(|| PathBuf::from(default_name));

        match fs::write(&out_path, md) {
            Ok(_) => {
                let msg = txt
                    .export_board_ok
                    .replacen("{}", &out_path.display().to_string(), 1);
                println!("{} {}", "✔".green(), msg);
            }
            Err(e) => eprintln!(
                "{} {}: {}",
                txt.error_prefix.red().bold(),
                txt.err_write_file,
                e
            ),
        }
    }
}

fn format_issue_md(i: &Issue, subtasks: &[&Issue], txt: &Texts) -> String {
    let desc = i.description.as_deref().unwrap_or(txt.md_no_desc);
    let mut out = format!(
        "# #{}: {}\n\n- **{}:** {}\n- **{}:** `{}`\n- **{}:** `{}`\n- **{}:** {}\n",
        i.id,
        i.title,
        txt.md_project,
        i.project,
        txt.md_status,
        i.status,
        txt.md_priority,
        i.priority,
        txt.md_created,
        format_dt(i.created_at)
    );
    if let Some(pid) = i.parent_id {
        out.push_str(&format!("- **{}:** #{}\n", txt.md_parent, pid));
    }
    if let Some(s) = i.started_at {
        out.push_str(&format!("- **{}:** {}\n", txt.md_started, format_dt(s)));
    }
    if let Some(f) = i.finished_at {
        out.push_str(&format!("- **{}:** {}\n", txt.md_finished, format_dt(f)));
    }
    if let Some(est) = i.estimated_minutes {
        out.push_str(&format!(
            "- **{}:** {}\n",
            txt.md_est_time,
            format_duration(est)
        ));
    }
    if let Some(spent) = i.spent_minutes {
        out.push_str(&format!(
            "- **{}:** {}\n",
            txt.md_spent_time,
            format_duration(spent)
        ));
    }

    out.push_str(&format!("\n## {}\n\n{}\n", txt.md_description, desc));

    if !subtasks.is_empty() {
        out.push_str(&format!("\n## {}\n\n", txt.md_subtasks));
        for sub in subtasks {
            let check = if sub.status == Status::Done { "x" } else { " " };
            out.push_str(&format!(
                "- [{}] **#{}** `{}` — {}\n",
                check, sub.id, sub.priority, sub.title
            ));
        }
    }

    if !i.comments.is_empty() {
        out.push_str(&format!("\n## {}\n\n", txt.md_comments));
        for c in &i.comments {
            out.push_str(&format!("- _{}_: {}\n", format_dt(c.created_at), c.text));
        }
    }

    out
}

fn format_board_md(title: &str, issues: &[&Issue], txt: &Texts) -> String {
    let mut out = format!(
        "# {}: {}\n\n_{} {}_\n\n",
        txt.md_board_title,
        title,
        txt.md_exported_on,
        format_dt(Utc::now())
    );

    let sections = [
        ("TODO", Status::Todo),
        ("DOING", Status::Doing),
        ("DONE", Status::Done),
    ];

    for (label, status) in sections {
        let group: Vec<&&Issue> = issues.iter().filter(|i| i.status == status).collect();
        out.push_str(&format!("## {} ({})\n\n", label, group.len()));

        if group.is_empty() {
            out.push_str(&format!("{}\n\n", txt.md_no_tasks));
            continue;
        }

        let check = if status == Status::Done { "x" } else { " " };
        for i in group {
            let sub_tag = i
                .parent_id
                .map(|pid| format!(" [sub:#{}]", pid))
                .unwrap_or_default();
            out.push_str(&format!(
                "- [{}] **#{}** `{}`{} — {} _({})_\n",
                check, i.id, i.priority, sub_tag, i.title, i.project
            ));
            if let Some(desc) = &i.description {
                out.push_str(&format!("  > {}\n", desc.replace('\n', "\n  > ")));
            }
        }
        out.push('\n');
    }

    out
}

fn format_cell(issue: Option<&Issue>, width: usize) -> ColoredString {
    match issue {
        Some(i) => {
            let tag = match i.priority {
                Priority::High => "!",
                Priority::Med => "•",
                Priority::Low => "·",
            };
            let prefix = if i.parent_id.is_some() { "↳" } else { "" };
            let raw = format!("{}{} #{} {}", tag, prefix, i.id, i.title);
            let padded = pad_right(&truncate(&raw, width), width);
            match i.priority {
                Priority::High => padded.red(),
                Priority::Med => padded.normal(),
                Priority::Low => padded.dimmed(),
            }
        }
        None => pad_right("", width).normal(),
    }
}

fn truncate(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() > max_chars {
        let mut res: String = chars[..max_chars.saturating_sub(1)].iter().collect();
        res.push('…');
        res
    } else {
        s.to_string()
    }
}

fn pad_right(s: &str, width: usize) -> String {
    let len = s.chars().count();
    if len >= width {
        s.to_string()
    } else {
        format!("{}{}", s, " ".repeat(width - len))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_issue(id: u32, parent_id: Option<u32>, title: &str) -> Issue {
        Issue {
            id,
            project: "test".to_string(),
            parent_id,
            title: title.to_string(),
            description: None,
            status: Status::Todo,
            priority: Priority::Med,
            created_at: Utc::now(),
            started_at: None,
            finished_at: None,
            estimated_minutes: None,
            spent_minutes: None,
            comments: Vec::new(),
            history: Vec::new(),
        }
    }

    #[test]
    fn test_parse_duration_minutes() {
        assert_eq!(parse_duration_minutes("30m").unwrap(), 30);
        assert_eq!(parse_duration_minutes("2h").unwrap(), 120);
        assert_eq!(parse_duration_minutes("1h30m").unwrap(), 90);
        assert_eq!(parse_duration_minutes("1.5h").unwrap(), 90);
        assert_eq!(parse_duration_minutes("45").unwrap(), 45);
        assert!(parse_duration_minutes("").is_err());
        assert!(parse_duration_minutes("abc").is_err());
        assert!(parse_duration_minutes("-10m").is_err());
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(45), "45m");
        assert_eq!(format_duration(60), "1h");
        assert_eq!(format_duration(90), "1h 30m");
        assert_eq!(format_duration(0), "0m");
    }

    #[test]
    fn test_collect_descendant_ids() {
        let issues = vec![
            make_issue(1, None, "Root"),
            make_issue(2, Some(1), "Child A"),
            make_issue(3, Some(2), "Grandchild"),
            make_issue(4, None, "Other"),
        ];
        let ids = collect_descendant_ids(&issues, 1);
        assert_eq!(ids, vec![1, 2, 3]);
    }

    #[test]
    fn test_record_snapshot_increments_versions() {
        let mut issue = make_issue(1, None, "Original");
        issue.record_snapshot("edit: title".to_string());
        issue.title = "Updated".to_string();
        issue.record_snapshot("status: TODO -> DOING".to_string());

        assert_eq!(issue.history.len(), 2);
        assert_eq!(issue.history[0].version, 1);
        assert_eq!(issue.history[0].title, "Original");
        assert_eq!(issue.history[1].version, 2);
        assert_eq!(issue.history[1].title, "Updated");
    }

    #[test]
    fn test_truncate_and_pad() {
        assert_eq!(truncate("hello", 10), "hello");
        assert_eq!(truncate("hello world", 5), "hell…");
        assert_eq!(pad_right("hi", 5), "hi   ");
    }

    #[test]
    fn test_i18n_texts_differ() {
        let es = i18n::t(Lang::Es);
        let en = i18n::t(Lang::En);
        assert_ne!(es.cli_about, en.cli_about);
        assert_ne!(es.search_no_results, en.search_no_results);
    }
}
