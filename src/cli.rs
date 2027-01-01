use std::fmt;

use crate::ascii::OutputFormat;

pub const USAGE: &str = "\
ASCII table and text converter

Usage:
  ascii                     Open the full-screen ASCII table UI
  ascii -s                  Print the simple ASCII table
  ascii -c                  Convert text to decimal codes in the terminal
  ascii -c -x               Convert text to 0x-prefixed hex codes in the terminal
  ascii -c -b               Convert text to 8-bit binary codes in the terminal
  ascii --help              Show this help

Options:
  -s, --simple    Print the compact ASCII table instead of opening the UI
  -c, --convert   Convert entered text in the terminal (no full-screen UI)
  -x, --hexa      Output 0x-prefixed hexadecimal codes (requires --convert)
  -b, --binary    Output 8-bit binary codes (requires --convert)
      --help      Show this help

Short flags may be combined: ascii -cx, ascii -cb, ascii -sc
`-x` and `-b` cannot be used together.

UI:
  Table view: browse, filter, and inspect all 128 codes; Tab switches to Convert.
  Press gg for the first code and G for the last.
  Convert view: type ASCII text to see decimal, 0x hex, and binary codes live.
  Press q in Table view or Ctrl+C anywhere to quit.

When input or output is piped, ascii prints the simple table instead.

Conversion mode:
  Type text and press Enter. Spaces and tabs are preserved.
  A blank line or end-of-file exits. Results are printed to stdout.
  Prompts and errors are printed to stderr.

  -x is hexadecimal mode and -b is binary mode. Use --help for help.
";

pub const USAGE_SHORT: &str = "\
Usage: ascii [-s | --simple] [-c | --convert] [-x | --hexa] [-b | --binary]
Try 'ascii --help' for more information.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Tui,
    SimpleTable,
    Convert { format: OutputFormat },
    Help,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CliError {
    HexRequiresConvert,
    BinaryRequiresConvert,
    ConflictingFormats,
    UnknownOption(String),
    UnexpectedArgument(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HexRequiresConvert => {
                write!(f, "`-x` / `--hexa` requires `-c` / `--convert`")
            }
            Self::BinaryRequiresConvert => {
                write!(f, "`-b` / `--binary` requires `-c` / `--convert`")
            }
            Self::ConflictingFormats => {
                write!(
                    f,
                    "`-x` / `--hexa` and `-b` / `--binary` cannot be used together"
                )
            }
            Self::UnknownOption(argument) => write!(f, "unknown option `{argument}`"),
            Self::UnexpectedArgument(argument) => write!(f, "unexpected argument `{argument}`"),
        }
    }
}

pub fn parse_args<I>(args: I) -> Result<Command, CliError>
where
    I: IntoIterator<Item = String>,
{
    let mut simple = false;
    let mut convert = false;
    let mut hex = false;
    let mut binary = false;

    for argument in args {
        match argument.as_str() {
            "--help" => return Ok(Command::Help),
            "-s" | "--simple" => simple = true,
            "-c" | "--convert" => convert = true,
            "-x" | "--hexa" => hex = true,
            "-b" | "--binary" => binary = true,
            _ if argument.starts_with("--") => {
                return Err(CliError::UnknownOption(argument));
            }
            _ if argument.starts_with('-') && argument.len() > 1 => {
                let flags = &argument[1..];
                if !flags
                    .chars()
                    .all(|flag| matches!(flag, 'b' | 'c' | 'x' | 's'))
                {
                    return Err(CliError::UnknownOption(argument));
                }
                for flag in flags.chars() {
                    match flag {
                        'b' => binary = true,
                        'c' => convert = true,
                        'x' => hex = true,
                        's' => simple = true,
                        _ => unreachable!("flags were validated above"),
                    }
                }
            }
            _ => return Err(CliError::UnexpectedArgument(argument)),
        }
    }

    if hex && binary {
        return Err(CliError::ConflictingFormats);
    }
    if hex && !convert {
        return Err(CliError::HexRequiresConvert);
    }
    if binary && !convert {
        return Err(CliError::BinaryRequiresConvert);
    }

    if convert {
        let output_format = if hex {
            OutputFormat::Hex
        } else if binary {
            OutputFormat::Binary
        } else {
            OutputFormat::Decimal
        };
        Ok(Command::Convert {
            format: output_format,
        })
    } else if simple {
        Ok(Command::SimpleTable)
    } else {
        Ok(Command::Tui)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn no_arguments_selects_the_tui() {
        assert_eq!(parse_args(args(&[])), Ok(Command::Tui));
    }

    #[test]
    fn simple_flags_select_the_simple_table() {
        assert_eq!(parse_args(args(&["-s"])), Ok(Command::SimpleTable));
        assert_eq!(parse_args(args(&["--simple"])), Ok(Command::SimpleTable));
    }

    #[test]
    fn convert_flags_select_decimal_conversion() {
        assert_eq!(
            parse_args(args(&["-c"])),
            Ok(Command::Convert {
                format: OutputFormat::Decimal
            })
        );
        assert_eq!(
            parse_args(args(&["--convert"])),
            Ok(Command::Convert {
                format: OutputFormat::Decimal
            })
        );
    }

    #[test]
    fn binary_flags_select_binary_conversion() {
        let expected = Ok(Command::Convert {
            format: OutputFormat::Binary,
        });

        assert_eq!(parse_args(args(&["-c", "-b"])), expected);
        assert_eq!(parse_args(args(&["-c", "--binary"])), expected);
        assert_eq!(parse_args(args(&["--convert", "--binary"])), expected);
        assert_eq!(parse_args(args(&["-b", "-c"])), expected);
    }

    #[test]
    fn binary_requires_convert() {
        assert_eq!(
            parse_args(args(&["-b"])),
            Err(CliError::BinaryRequiresConvert)
        );
        assert_eq!(
            parse_args(args(&["--binary"])),
            Err(CliError::BinaryRequiresConvert)
        );
        assert_eq!(
            parse_args(args(&["-s", "-b"])),
            Err(CliError::BinaryRequiresConvert)
        );
    }

    #[test]
    fn hexa_and_binary_cannot_be_combined() {
        for values in [
            &["-c", "-x", "-b"][..],
            &["-cxb"][..],
            &["-c", "--hexa", "--binary"][..],
            &["-bx"][..],
        ] {
            assert_eq!(
                parse_args(args(values)),
                Err(CliError::ConflictingFormats),
                "args: {values:?}"
            );
        }
    }

    #[test]
    fn conflicting_formats_are_reported_even_without_convert() {
        assert_eq!(
            parse_args(args(&["-x", "-b"])),
            Err(CliError::ConflictingFormats)
        );
        assert_eq!(
            parse_args(args(&["-xb"])),
            Err(CliError::ConflictingFormats)
        );
    }

    #[test]
    fn hexa_requires_convert() {
        assert_eq!(parse_args(args(&["-x"])), Err(CliError::HexRequiresConvert));
        assert_eq!(
            parse_args(args(&["--hexa"])),
            Err(CliError::HexRequiresConvert)
        );
        assert_eq!(
            parse_args(args(&["-s", "-x"])),
            Err(CliError::HexRequiresConvert)
        );
    }

    #[test]
    fn short_h_is_no_longer_a_flag() {
        assert_eq!(
            parse_args(args(&["-h"])),
            Err(CliError::UnknownOption("-h".to_owned()))
        );
        assert_eq!(
            parse_args(args(&["-ch"])),
            Err(CliError::UnknownOption("-ch".to_owned()))
        );
        assert_eq!(
            parse_args(args(&["-s", "-h"])),
            Err(CliError::UnknownOption("-h".to_owned()))
        );
    }

    #[test]
    fn hexa_works_with_convert_in_any_order() {
        let expected = Ok(Command::Convert {
            format: OutputFormat::Hex,
        });

        assert_eq!(parse_args(args(&["-c", "-x"])), expected);
        assert_eq!(parse_args(args(&["-x", "-c"])), expected);
        assert_eq!(parse_args(args(&["--hexa", "--convert"])), expected);
        assert_eq!(parse_args(args(&["--convert", "--hexa"])), expected);
    }

    #[test]
    fn simple_does_not_change_conversion_mode() {
        assert_eq!(
            parse_args(args(&["-s", "-c"])),
            Ok(Command::Convert {
                format: OutputFormat::Decimal
            })
        );
        assert_eq!(
            parse_args(args(&["-sc"])),
            Ok(Command::Convert {
                format: OutputFormat::Decimal
            })
        );
        assert_eq!(
            parse_args(args(&["--simple", "--convert", "--hexa"])),
            Ok(Command::Convert {
                format: OutputFormat::Hex
            })
        );
        assert_eq!(
            parse_args(args(&["-scb"])),
            Ok(Command::Convert {
                format: OutputFormat::Binary
            })
        );
    }

    #[test]
    fn short_flags_can_be_combined() {
        let hex = Ok(Command::Convert {
            format: OutputFormat::Hex,
        });
        let binary = Ok(Command::Convert {
            format: OutputFormat::Binary,
        });

        assert_eq!(parse_args(args(&["-cx"])), hex);
        assert_eq!(parse_args(args(&["-xc"])), hex);
        assert_eq!(parse_args(args(&["-scx"])), hex);
        assert_eq!(parse_args(args(&["-sxc"])), hex);

        assert_eq!(parse_args(args(&["-cb"])), binary);
        assert_eq!(parse_args(args(&["-bc"])), binary);
        assert_eq!(parse_args(args(&["-scb"])), binary);
        assert_eq!(parse_args(args(&["-sbc"])), binary);
    }

    #[test]
    fn help_flag_shows_help() {
        assert_eq!(parse_args(args(&["--help"])), Ok(Command::Help));
        assert_eq!(parse_args(args(&["-s", "--help"])), Ok(Command::Help));
        assert_eq!(parse_args(args(&["-c", "--help"])), Ok(Command::Help));
        assert_eq!(parse_args(args(&["-x", "-b", "--help"])), Ok(Command::Help));
    }

    #[test]
    fn unknown_options_are_rejected() {
        assert_eq!(
            parse_args(args(&["-x4"])),
            Err(CliError::UnknownOption("-x4".to_owned()))
        );
        assert_eq!(
            parse_args(args(&["--bogus"])),
            Err(CliError::UnknownOption("--bogus".to_owned()))
        );
        assert_eq!(
            parse_args(args(&["-cx4"])),
            Err(CliError::UnknownOption("-cx4".to_owned()))
        );
        assert_eq!(
            parse_args(args(&["-"])),
            Err(CliError::UnexpectedArgument("-".to_owned()))
        );
        assert_eq!(
            parse_args(args(&["--"])),
            Err(CliError::UnknownOption("--".to_owned()))
        );
    }

    #[test]
    fn positional_arguments_are_rejected() {
        assert_eq!(
            parse_args(args(&["hello"])),
            Err(CliError::UnexpectedArgument("hello".to_owned()))
        );
        assert_eq!(
            parse_args(args(&["-c", "hello"])),
            Err(CliError::UnexpectedArgument("hello".to_owned()))
        );
    }
}
