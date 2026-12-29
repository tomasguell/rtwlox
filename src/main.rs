mod environment;
mod error;
mod interpreter;
mod parser;
mod scanner;
mod token;
use crate::error::LoxError;
use crate::interpreter::Interpreter;
use parser::Parser;
use scanner::Scanner;
use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;
use token::Token;
fn run_prompt() -> ExitCode {
    println!("Empezando el modo shell, terminar con CTRL+D");
    let mut line = String::new();
    let mut interpreter = Interpreter::new();
    loop {
        print!(">");
        io::stdout().flush().expect("Error at flush");
        line.clear();
        let bytes = io::stdin()
            .read_line(&mut line)
            .expect("Error al leer la linea");
        if bytes == 0 {
            break;
        }

        println!("Leí: {}", line.trim_end());

        if let Err(errors) = run(&line, &mut interpreter) {
            for e in &errors {
                eprintln!("{}", e);
            }
        }
    }
    ExitCode::SUCCESS
}
fn run_file(path_to_src: &str) -> ExitCode {
    println!("Compilando src ubicado en {}\n", path_to_src);
    let Ok(src) = fs::read_to_string(path_to_src) else {
        eprintln!("No se pudo leer {}", path_to_src);
        return ExitCode::from(66);
    };
    //println!("{}", src);

    let mut interpreter = Interpreter::new();

    if let Err(errors) = run(&src, &mut interpreter) {
        for e in &errors {
            eprintln!("{}", e);
        }
        return ExitCode::from(65);
    }

    ExitCode::SUCCESS
}

fn run(src: &str, interpreter: &mut Interpreter) -> Result<(), Vec<LoxError>> {
    let scanner = Scanner::new(&src);
    let tokens = scanner.scan_tokens()?;
    for token in &tokens {
        println!("{}", token)
    }
    let mut parser = Parser::new(tokens);
    let node = parser.parse().map_err(|e| vec![e])?;
    println!("ast: {:?} ", node);
    let value = interpreter.interpret(&node).map_err(|e| vec![e])?;
    println!("Evaluado a: {:?} ", value);
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.len() {
        1 => run_prompt(),
        2 => run_file(&args[1]),
        _ => ExitCode::from(64),
    }
}
