mod ascii;
mod cli;
mod tui;

use std::env;
use std::io::{self, BufRead, IsTerminal, Write};
use std::process::ExitCode;

use ascii::OutputFormat;
use cli::{Command, USAGE, USAGE_SHORT, parse_args};

fn strip_line_ending(line: &mut String) {
    if line.ends_with('\n') {
        line.pop();
        if line.ends_with('\r') {
            line.pop();
        }
    }
}

fn write_stdout(text: &str) -> io::Result<()> {
    let stdout = io::stdout();
    let mut output = stdout.lock();
    output.write_all(text.as_bytes())?;
    output.flush()
}

fn finish_output(result: io::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: failed to write output: {error}");
            ExitCode::from(1)
        }
    }
}

fn handle_output_error(error: io::Error, errors: &mut impl Write) -> ExitCode {
    if error.kind() == io::ErrorKind::BrokenPipe {
        return ExitCode::SUCCESS;
    }

    let _ = writeln!(errors, "error: failed to write output: {error}");
    ExitCode::from(1)
}

fn run_convert(format: OutputFormat) -> ExitCode {
    let stdin = io::stdin();
    let interactive = stdin.is_terminal();
    let mut input = stdin.lock();

    let stdout = io::stdout();
    let mut output = stdout.lock();

    let stderr = io::stderr();
    let mut errors = stderr.lock();

    let mut rejected_any = false;

    loop {
        if interactive {
            let _ = write!(errors, "Enter text: ").and_then(|_| errors.flush());
        }

        let mut line = String::new();
        match input.read_line(&mut line) {
            Ok(0) => {
                if interactive {
                    let _ = writeln!(errors);
                }
                break;
            }
            Ok(_) => {}
            Err(error) => {
                let _ = writeln!(errors, "error: failed to read input: {error}");
                return ExitCode::from(1);
            }
        }

        strip_line_ending(&mut line);
        if line.is_empty() {
            break;
        }

        match ascii::convert_text(&line, format) {
            Ok(result) => {
                let written = writeln!(output, "{result}").and_then(|_| output.flush());
                if let Err(error) = written {
                    return handle_output_error(error, &mut errors);
                }
            }
            Err(error) => {
                rejected_any = true;
                let _ = writeln!(errors, "error: {error}");
            }
        }
    }

    if rejected_any {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn run_default() -> ExitCode {
    if io::stdin().is_terminal() && io::stdout().is_terminal() {
        match tui::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: failed to run the UI: {error}");
                ExitCode::from(1)
            }
        }
    } else {
        finish_output(write_stdout(&ascii::format_table()))
    }
}

fn main() -> ExitCode {
    let command = match parse_args(env::args().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("error: {error}");
            eprintln!("{USAGE_SHORT}");
            return ExitCode::from(2);
        }
    };

    match command {
        Command::Help => finish_output(write_stdout(USAGE)),
        Command::SimpleTable => finish_output(write_stdout(&ascii::format_table())),
        Command::Convert { format } => run_convert(format),
        Command::Tui => run_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_only_a_single_trailing_line_ending() {
        let mut line = "abc\r\n".to_owned();
        strip_line_ending(&mut line);
        assert_eq!(line, "abc");

        let mut line = "abc\n".to_owned();
        strip_line_ending(&mut line);
        assert_eq!(line, "abc");

        let mut line = "\r\n".to_owned();
        strip_line_ending(&mut line);
        assert!(line.is_empty());

        let mut line = "a\rb\n".to_owned();
        strip_line_ending(&mut line);
        assert_eq!(line, "a\rb");

        let mut line = "no ending".to_owned();
        strip_line_ending(&mut line);
        assert_eq!(line, "no ending");
    }
}
