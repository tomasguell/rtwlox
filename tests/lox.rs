use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static ID: AtomicUsize = AtomicUsize::new(0);

/// Corre `src` como archivo. Devuelve lo que imprimieron los `print` y el exit code.
fn run(src: &str) -> (Vec<String>, i32) {
    let id = ID.fetch_add(1, Ordering::Relaxed);
    let path = format!("{}/test_{id}.lox", env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(&path, src).unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_rtwlox"))
        .arg(&path)
        .output()
        .unwrap();

    // saltea el debug: los prints están entre "ast: ..." y "Evaluado a: ..."
    let prints = String::from_utf8_lossy(&out.stdout)
        .lines()
        .skip_while(|l| !l.starts_with("ast: "))
        .skip(1)
        .take_while(|l| !l.starts_with("Evaluado a: "))
        .map(String::from)
        .collect();
    (prints, out.status.code().unwrap_or(-1))
}

fn prints(src: &str, expected: &[&str]) {
    let (out, code) = run(src);
    assert_eq!(out, expected);
    assert_eq!(code, 0);
}

/// Tiene que terminar con error de Lox (65), no con panic (101) ni con éxito (0).
fn fails(src: &str) {
    assert_eq!(run(src).1, 65);
}

#[test]
fn precedence() {
    prints("print 1 + 2 * 3;", &["Number(7.0)"]);
    prints("print (1 + 2) * 3;", &["Number(9.0)"]);
}

#[test]
fn variables() {
    prints("var a; print a;", &["Nil"]);
    prints("var a = 1; print a = 2; print a;", &["Number(2.0)", "Number(2.0)"]);
}

#[test]
fn shadowing() {
    prints(
        "var a = 1; { var a = 2; print a; } print a;",
        &["Number(2.0)", "Number(1.0)"],
    );
}

#[test]
fn block_reads_outer() {
    prints("var a = 1; { { print a; } }", &["Number(1.0)"]);
}

#[test]
fn block_assigns_outer() {
    prints("var a = 1; { a = 2; } print a;", &["Number(2.0)"]);
}

#[test]
fn undefined_variable() {
    fails("print a;");
    fails("a = 1;");
}

#[test]
fn block_variable_dies_with_block() {
    fails("{ var a = 1; } print a;");
}

#[test]
fn runtime_error_inside_block() {
    fails("{ print a; }");
}

#[test]
fn syntax_error() {
    fails("var = 1;");
}

#[test]
fn syntax_error_inside_block() {
    fails("{ var = 1; }");
}

#[test]
fn unclosed_block() {
    fails("{ print 1;");
}

#[test]
fn repl_restores_env_after_error() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rtwlox"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let input = b"{ var a = 123; print nada; }\nprint a;\n";
    child.stdin.take().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    // `a` era del bloque: no se tiene que poder imprimir afuera
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.lines().any(|l| l == "Number(123.0)"));
}
