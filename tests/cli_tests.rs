use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TestEnv {
    root: PathBuf,
    home: PathBuf,
    project_dir: PathBuf,
}

impl TestEnv {
    fn new(name: &str) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        let root =
            env::temp_dir().join(format!("kanso_test_{}_{}_{}", name, std::process::id(), id));
        let home = root.join("home");
        let project_dir = root.join("project");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&project_dir).unwrap();
        Self {
            root,
            home,
            project_dir,
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_in(&self.project_dir, args)
    }

    fn run_in(&self, dir: &PathBuf, args: &[&str]) -> Output {
        let bin = env!("CARGO_BIN_EXE_kanso");
        Command::new(bin)
            .args(args)
            .current_dir(dir)
            .env("HOME", &self.home)
            .env("XDG_DATA_HOME", self.home.join(".local/share"))
            .env("XDG_CONFIG_HOME", self.home.join(".config"))
            .env("NO_COLOR", "1")
            .output()
            .expect("failed to execute kanso binary")
    }

    fn stdout(out: &Output) -> String {
        String::from_utf8_lossy(&out.stdout).to_string()
    }
}

impl Drop for TestEnv {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn test_init_and_upward_traversal() {
    let env = TestEnv::new("init_traversal");

    let out = env.run(&["init", "DemoApp"]);
    assert!(out.status.success());
    assert!(env.project_dir.join(".kanso.json").is_file());

    let out_dup = env.run(&["init", "Other"]);
    assert!(out_dup.status.success());
    let stderr = String::from_utf8_lossy(&out_dup.stderr);
    assert!(stderr.contains("Ya existe un proyecto Kanso"));

    let nested = env.project_dir.join("src/core/utils");
    fs::create_dir_all(&nested).unwrap();

    let add_out = env.run_in(&nested, &["add", "Tarea desde subcarpeta"]);
    assert!(add_out.status.success());
    assert!(TestEnv::stdout(&add_out).contains("DemoApp"));
}

#[test]
fn test_subtasks_and_cascade_delete() {
    let env = TestEnv::new("subtasks");
    env.run(&["init", "SubApp"]);

    let p = env.run(&["add", "Tarea Principal", "--prio", "high"]);
    assert!(p.status.success());

    let s1 = env.run(&["add", "Subtarea Uno", "--parent", "1"]);
    assert!(s1.status.success());
    assert!(TestEnv::stdout(&s1).contains("subtarea #2"));

    let s2 = env.run(&["add", "Subtarea Dos", "--parent", "1"]);
    assert!(s2.status.success());

    let bad = env.run(&["add", "Orphan", "--parent", "999"]);
    assert!(String::from_utf8_lossy(&bad.stderr).contains("#999"));

    let ls = env.run(&["ls"]);
    let ls_txt = TestEnv::stdout(&ls);
    assert!(ls_txt.contains("Tarea Principal"));
    assert!(ls_txt.contains("↳ #2"));
    assert!(ls_txt.contains("↳ #3"));

    let rm = env.run(&["rm", "1"]);
    assert!(rm.status.success());
    assert!(TestEnv::stdout(&rm).contains("+2 subtarea(s)"));

    let ls_after = env.run(&["ls"]);
    assert!(TestEnv::stdout(&ls_after).contains("No hay tareas"));
}

#[test]
fn test_time_tracking_dates_history_and_comments() {
    let env = TestEnv::new("lifecycle");
    env.run(&["init", "LifeApp"]);

    env.run(&[
        "add",
        "Implementar Auth",
        "--est",
        "2h",
        "--spent",
        "30m",
        "-d",
        "Usar JWT",
    ]);

    env.run(&["mv", "1", "doing"]);
    env.run(&[
        "edit",
        "1",
        "--title",
        "Implementar Auth JWT",
        "--add-spent",
        "45m",
    ]);
    env.run(&["mv", "1", "done"]);
    env.run(&["comment", "1", "Revisado y aprobado"]);

    let show_plain = TestEnv::stdout(&env.run(&["show", "1"]));
    assert!(show_plain.contains("Implementar Auth JWT"));
    assert!(show_plain.contains("2h"));
    assert!(show_plain.contains("1h 15m"));
    assert!(show_plain.contains("Revisado y aprobado"));
    assert!(!show_plain.contains("Iniciada:"));
    assert!(!show_plain.contains("Finalizada:"));

    let show_dates = TestEnv::stdout(&env.run(&["show", "1", "--dates"]));
    assert!(show_dates.contains("Iniciada:"));
    assert!(show_dates.contains("Finalizada:"));

    let hist = TestEnv::stdout(&env.run(&["history", "1"]));
    assert!(hist.contains("Versión v3"));
    assert!(hist.contains("Versión v2"));
    assert!(hist.contains("Versión v1"));
    assert!(hist.contains("Implementar Auth"));
}

#[test]
fn test_search_and_find() {
    let env = TestEnv::new("search");
    env.run(&["init", "SearchApp"]);
    env.run(&["add", "Configurar Postgres", "--prio", "high"]);
    env.run(&["add", "Pantalla Login", "-d", "Validar token JWT"]);
    env.run(&["mv", "1", "done"]);

    let s1 = TestEnv::stdout(&env.run(&["search", "postgres"]));
    assert!(s1.contains("Configurar Postgres"));
    assert!(!s1.contains("Pantalla Login"));

    let s2 = TestEnv::stdout(&env.run(&["find", "jwt"]));
    assert!(s2.contains("Pantalla Login"));

    let s3 = TestEnv::stdout(&env.run(&["search", "postgres", "--status", "todo"]));
    assert!(s3.contains("No se encontraron tareas"));
}

#[test]
fn test_i18n_es_and_en() {
    let env = TestEnv::new("i18n");
    env.run(&["init", "LangApp"]);
    env.run(&["add", "Task One"]);

    let en_show = TestEnv::stdout(&env.run(&["--lang", "en", "show", "1", "--dates"]));
    assert!(en_show.contains("=== TASK #1 ==="));
    assert!(en_show.contains("Title: Task One"));
    assert!(en_show.contains("Started:"));

    let set_en = TestEnv::stdout(&env.run(&["lang", "en"]));
    assert!(set_en.contains("Language switched to English"));

    let cur_lang = TestEnv::stdout(&env.run(&["lang"]));
    assert!(cur_lang.contains("en (English)"));

    let en_board = TestEnv::stdout(&env.run(&["board"]));
    assert!(en_board.contains("=== BOARD: LangApp ==="));

    let set_es = TestEnv::stdout(&env.run(&["lang", "es"]));
    assert!(set_es.contains("Idioma cambiado a Español"));
}

#[test]
fn test_export_markdown_and_global_projects() {
    let env = TestEnv::new("export_global");
    env.run(&["init", "ExportApp"]);
    env.run(&["add", "Generar docs", "--est", "1h"]);
    env.run(&["add", "Escribir README", "--parent", "1"]);
    env.run(&["comment", "1", "Incluir ejemplos"]);

    let exp = env.run(&["export", "1", "-o", "task1.md"]);
    assert!(exp.status.success());
    let md = fs::read_to_string(env.project_dir.join("task1.md")).unwrap();
    assert!(md.contains("# #1: Generar docs"));
    assert!(md.contains("Escribir README"));
    assert!(md.contains("Incluir ejemplos"));

    let global_dir = env.root.join("outside");
    fs::create_dir_all(&global_dir).unwrap();
    let p_add = env.run_in(&global_dir, &["project", "add", "backend"]);
    assert!(p_add.status.success());
    let p_ls = TestEnv::stdout(&env.run_in(&global_dir, &["project", "ls"]));
    assert!(p_ls.contains("backend"));
}
