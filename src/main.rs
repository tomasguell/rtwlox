
use std::process::ExitCode;
use std::io::{self, Write};
use std::fs;
fn run_prompt() -> ExitCode {

   println!("Empezando el modo shell, terminar con CTRL+D");
   let mut line = String::new();
   loop {
       print!(">");
       io::stdout().flush().expect("Error at flush");
        line.clear();
        let bytes = io::stdin().read_line(&mut line).expect("Error al leer la linea");
        if bytes == 0 {
            break;
        }

        println!("Leí: {}", line.trim_end());
   }
    ExitCode::SUCCESS
}
fn run_file(path_to_src: &str) -> ExitCode{
   println!("Compilando src ubicado en {}\n", path_to_src);
   let Ok(src)=  fs::read_to_string(path_to_src) else {
    eprintln!("No se pudo leer {}", path_to_src);
    return ExitCode::from(66);
   };
   println!("{}", src);
 ExitCode::SUCCESS
}



fn main() -> ExitCode {

   let args: Vec<String> = std::env::args().collect();
    match args.len() {
        1 => run_prompt(),
        2 => run_file(&args[1]),
        _ => ExitCode::from(64)

}

}
