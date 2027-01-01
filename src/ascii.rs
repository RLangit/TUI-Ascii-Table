use std::fmt::{self, Write as _};

// The simple table is laid out as six panels side by side, each 22 rows tall.
// A panel is 12 characters wide: DEC (3) + space + HEX (3) + space + CHAR (4).
const TABLE_COLUMNS: usize = 6;
const TABLE_ROWS: usize = 22;
const TABLE_CELL_WIDTH: usize = 12;
const TABLE_HEADER: &str = "DEC HEX CHAR";

const CONTROL_ABBREVIATIONS: [&str; 32] = [
    "NUL", "SOH", "STX", "ETX", "EOT", "ENQ", "ACK", "BEL", "BS", "HT", "LF", "VT", "FF", "CR",
    "SO", "SI", "DLE", "DC1", "DC2", "DC3", "DC4", "NAK", "SYN", "ETB", "CAN", "EM", "SUB", "ESC",
    "FS", "GS", "RS", "US",
];

const CONTROL_NAMES: [&str; 32] = [
    "Null",
    "Start of Heading",
    "Start of Text",
    "End of Text",
    "End of Transmission",
    "Enquiry",
    "Acknowledge",
    "Bell",
    "Backspace",
    "Horizontal Tab",
    "Line Feed",
    "Vertical Tab",
    "Form Feed",
    "Carriage Return",
    "Shift Out",
    "Shift In",
    "Data Link Escape",
    "Device Control 1",
    "Device Control 2",
    "Device Control 3",
    "Device Control 4",
    "Negative Acknowledge",
    "Synchronous Idle",
    "End of Transmission Block",
    "Cancel",
    "End of Medium",
    "Substitute",
    "Escape",
    "File Separator",
    "Group Separator",
    "Record Separator",
    "Unit Separator",
];

const PRINTABLE_NAMES: [&str; 95] = [
    "Space",
    "Exclamation Mark",
    "Quotation Mark",
    "Number Sign",
    "Dollar Sign",
    "Percent Sign",
    "Ampersand",
    "Apostrophe",
    "Left Parenthesis",
    "Right Parenthesis",
    "Asterisk",
    "Plus Sign",
    "Comma",
    "Hyphen-Minus",
    "Full Stop",
    "Solidus",
    "Digit Zero",
    "Digit One",
    "Digit Two",
    "Digit Three",
    "Digit Four",
    "Digit Five",
    "Digit Six",
    "Digit Seven",
    "Digit Eight",
    "Digit Nine",
    "Colon",
    "Semicolon",
    "Less-Than Sign",
    "Equals Sign",
    "Greater-Than Sign",
    "Question Mark",
    "Commercial At",
    "Uppercase Letter A",
    "Uppercase Letter B",
    "Uppercase Letter C",
    "Uppercase Letter D",
    "Uppercase Letter E",
    "Uppercase Letter F",
    "Uppercase Letter G",
    "Uppercase Letter H",
    "Uppercase Letter I",
    "Uppercase Letter J",
    "Uppercase Letter K",
    "Uppercase Letter L",
    "Uppercase Letter M",
    "Uppercase Letter N",
    "Uppercase Letter O",
    "Uppercase Letter P",
    "Uppercase Letter Q",
    "Uppercase Letter R",
    "Uppercase Letter S",
    "Uppercase Letter T",
    "Uppercase Letter U",
    "Uppercase Letter V",
    "Uppercase Letter W",
    "Uppercase Letter X",
    "Uppercase Letter Y",
    "Uppercase Letter Z",
    "Left Square Bracket",
    "Reverse Solidus",
    "Right Square Bracket",
    "Circumflex Accent",
    "Low Line",
    "Grave Accent",
    "Lowercase Letter a",
    "Lowercase Letter b",
    "Lowercase Letter c",
    "Lowercase Letter d",
    "Lowercase Letter e",
    "Lowercase Letter f",
    "Lowercase Letter g",
    "Lowercase Letter h",
    "Lowercase Letter i",
    "Lowercase Letter j",
    "Lowercase Letter k",
    "Lowercase Letter l",
    "Lowercase Letter m",
    "Lowercase Letter n",
    "Lowercase Letter o",
    "Lowercase Letter p",
    "Lowercase Letter q",
    "Lowercase Letter r",
    "Lowercase Letter s",
    "Lowercase Letter t",
    "Lowercase Letter u",
    "Lowercase Letter v",
    "Lowercase Letter w",
    "Lowercase Letter x",
    "Lowercase Letter y",
    "Lowercase Letter z",
    "Left Curly Bracket",
    "Vertical Line",
    "Right Curly Bracket",
    "Tilde",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Control,
    Whitespace,
    Printable,
    Delete,
}

impl Category {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Control => "Control",
            Self::Whitespace => "Whitespace",
            Self::Printable => "Printable",
            Self::Delete => "Delete",
        }
    }
}

pub fn category(code: u8) -> Category {
    match code {
        0..=31 => Category::Control,
        32 => Category::Whitespace,
        33..=126 => Category::Printable,
        127 => Category::Delete,
        _ => unreachable!("ASCII codes are limited to 0..=127"),
    }
}

/// The visible representation of a code in tables: the literal printable
/// character, `SP` for space, a control abbreviation, or `DEL`.
pub fn symbol(code: u8) -> String {
    match code {
        0..=31 => CONTROL_ABBREVIATIONS[usize::from(code)].to_owned(),
        32 => "SP".to_owned(),
        33..=126 => char::from(code).to_string(),
        127 => "DEL".to_owned(),
        _ => unreachable!("ASCII codes are limited to 0..=127"),
    }
}

/// A human-readable name for a code, suitable for details and filtering.
pub fn name(code: u8) -> &'static str {
    match code {
        0..=31 => CONTROL_NAMES[usize::from(code)],
        32..=126 => PRINTABLE_NAMES[usize::from(code - 32)],
        127 => "Delete",
        _ => unreachable!("ASCII codes are limited to 0..=127"),
    }
}

pub fn hex(code: u8) -> String {
    format!("0x{code:02X}")
}

pub fn binary(code: u8) -> String {
    format!("{code:08b}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Decimal,
    Hex,
    Binary,
}

impl OutputFormat {
    pub fn code(self, code: u8) -> String {
        match self {
            Self::Decimal => code.to_string(),
            Self::Hex => hex(code),
            Self::Binary => binary(code),
        }
    }
}

/// Return every code matching all whitespace-separated query terms.
///
/// A term matches the start of a code's decimal value, its `0x` hex value,
/// its two hex digits, its symbol, a word in its name, or its exact category.
/// Matching is case-insensitive.
pub fn filter_codes(query: &str) -> Vec<u8> {
    let terms: Vec<String> = query
        .split_whitespace()
        .map(|term| term.to_lowercase())
        .collect();

    (0..=127u8)
        .filter(|&code| {
            if terms.is_empty() {
                return true;
            }

            let decimal = code.to_string();
            let prefixed_hex = hex(code).to_lowercase();
            let hex_digits = format!("{code:02x}");
            let symbol = symbol(code).to_lowercase();
            let name = name(code).to_lowercase();
            let name_words: Vec<&str> = name.split_whitespace().collect();
            let category = category(code).label().to_lowercase();

            terms.iter().all(|term| {
                decimal.starts_with(term)
                    || prefixed_hex.starts_with(term)
                    || hex_digits.starts_with(term)
                    || symbol.starts_with(term)
                    || name_words.iter().any(|word| word.starts_with(term))
                    || category == *term
            })
        })
        .collect()
}

pub fn tokens(text: &str, format: OutputFormat) -> Vec<String> {
    text.bytes().map(|byte| format.code(byte)).collect()
}

fn push_table_border(output: &mut String) {
    output.push('+');
    for _ in 0..TABLE_COLUMNS {
        output.extend(std::iter::repeat_n('-', TABLE_CELL_WIDTH));
        output.push('+');
    }
    writeln!(output).expect("writing to a String cannot fail");
}

fn table_cell(code: u8) -> String {
    let hex = format!("{code:02X}");
    format!("{code:>3} {hex:>3} {:<4}", symbol(code))
}

pub fn format_table() -> String {
    debug_assert_eq!(TABLE_HEADER.len(), TABLE_CELL_WIDTH);

    let mut output = String::new();
    push_table_border(&mut output);

    for _ in 0..TABLE_COLUMNS {
        write!(output, "|{TABLE_HEADER}").expect("writing to a String cannot fail");
    }
    writeln!(output, "|").expect("writing to a String cannot fail");

    push_table_border(&mut output);

    for row in 0..TABLE_ROWS {
        output.push('|');
        for column in 0..TABLE_COLUMNS {
            let code = column * TABLE_ROWS + row;
            if code < 128 {
                output.push_str(&table_cell(code as u8));
            } else {
                output.extend(std::iter::repeat_n(' ', TABLE_CELL_WIDTH));
            }
            output.push('|');
        }
        writeln!(output).expect("writing to a String cannot fail");
    }

    push_table_border(&mut output);
    output
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConvertError {
    NonAscii { character: char, position: usize },
}

impl fmt::Display for ConvertError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonAscii {
                character,
                position,
            } => write!(
                f,
                "character '{}' at position {position} is not ASCII (only codes 0-127 are supported)",
                character.escape_debug()
            ),
        }
    }
}

pub fn convert_text(text: &str, format: OutputFormat) -> Result<String, ConvertError> {
    let mut codes = Vec::new();

    for (index, character) in text.chars().enumerate() {
        if !character.is_ascii() {
            return Err(ConvertError::NonAscii {
                character,
                position: index + 1,
            });
        }

        codes.push(format.code(character as u8));
    }

    Ok(codes.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table_border() -> String {
        format!("+{}+", ["------------"; TABLE_COLUMNS].join("+"))
    }

    #[test]
    fn ascii_metadata_covers_every_code() {
        for code in 0..=127u8 {
            assert!(!symbol(code).is_empty(), "missing symbol for {code}");
            assert!(!name(code).is_empty(), "missing name for {code}");
            assert!(!category(code).label().is_empty());
            assert!(hex(code).starts_with("0x"));
        }
    }

    #[test]
    fn metadata_names_match_their_codes() {
        assert_eq!(symbol(0), "NUL");
        assert_eq!(name(0), "Null");
        assert_eq!(category(0), Category::Control);

        assert_eq!(symbol(7), "BEL");
        assert_eq!(name(7), "Bell");
        assert_eq!(symbol(9), "HT");
        assert_eq!(name(9), "Horizontal Tab");
        assert_eq!(symbol(13), "CR");
        assert_eq!(name(13), "Carriage Return");
        assert_eq!(symbol(27), "ESC");
        assert_eq!(name(27), "Escape");
        assert_eq!(name(31), "Unit Separator");

        assert_eq!(symbol(32), "SP");
        assert_eq!(name(32), "Space");
        assert_eq!(category(32), Category::Whitespace);
        assert_eq!(symbol(33), "!");
        assert_eq!(name(33), "Exclamation Mark");
        assert_eq!(symbol(47), "/");
        assert_eq!(name(47), "Solidus");
        assert_eq!(symbol(48), "0");
        assert_eq!(name(48), "Digit Zero");
        assert_eq!(name(57), "Digit Nine");
        assert_eq!(symbol(64), "@");
        assert_eq!(name(64), "Commercial At");
        assert_eq!(symbol(65), "A");
        assert_eq!(name(65), "Uppercase Letter A");
        assert_eq!(category(65), Category::Printable);
        assert_eq!(symbol(90), "Z");
        assert_eq!(name(90), "Uppercase Letter Z");
        assert_eq!(symbol(91), "[");
        assert_eq!(name(91), "Left Square Bracket");
        assert_eq!(symbol(92), "\\");
        assert_eq!(name(92), "Reverse Solidus");
        assert_eq!(symbol(96), "`");
        assert_eq!(name(96), "Grave Accent");
        assert_eq!(symbol(97), "a");
        assert_eq!(name(97), "Lowercase Letter a");
        assert_eq!(symbol(122), "z");
        assert_eq!(name(122), "Lowercase Letter z");
        assert_eq!(symbol(126), "~");
        assert_eq!(name(126), "Tilde");

        assert_eq!(symbol(127), "DEL");
        assert_eq!(name(127), "Delete");
        assert_eq!(category(127), Category::Delete);
    }

    #[test]
    fn filter_matches_codes_chars_names_and_categories() {
        assert_eq!(filter_codes("").len(), 128);
        assert_eq!(filter_codes("0x41"), vec![65]);
        assert_eq!(filter_codes("65"), vec![65, 101]);
        assert_eq!(filter_codes("tab"), vec![9, 11]);
        assert_eq!(filter_codes("horizontal tab"), vec![9]);
        assert_eq!(filter_codes("space"), vec![32]);
        assert_eq!(filter_codes("spac"), vec![32]);
        assert_eq!(filter_codes("backspace"), vec![8]);
        assert_eq!(filter_codes("tilde"), vec![126]);
        assert_eq!(filter_codes("delete"), vec![127]);
        assert_eq!(filter_codes("whitespace"), vec![32]);
        assert_eq!(filter_codes("printable").len(), 94);
        assert_eq!(filter_codes("control").len(), 32);
        assert_eq!(filter_codes("uppercase letter a"), vec![65]);
        assert_eq!(filter_codes("block"), vec![23]);
        assert_eq!(filter_codes("0x4"), (64..=79).collect::<Vec<u8>>());
        assert!(filter_codes("no such code").is_empty());
    }

    #[test]
    fn table_is_a_compact_bordered_grid() {
        let table = format_table();
        let lines: Vec<&str> = table.lines().collect();
        let border = table_border();

        assert_eq!(lines.len(), 26);
        assert_eq!(lines[0], border);
        assert_eq!(lines[2], border);
        assert_eq!(lines[25], border);
        assert_eq!(lines[1].matches("|DEC HEX CHAR").count(), TABLE_COLUMNS);
        assert!(
            lines.iter().all(|line| line.len() == 79),
            "every table line should be 79 columns wide"
        );
    }

    #[test]
    fn table_contains_every_code_in_column_major_order() {
        let table = format_table();
        let lines: Vec<&str> = table.lines().collect();

        for code in 0..=127u8 {
            let column = usize::from(code) / TABLE_ROWS;
            let row = usize::from(code) % TABLE_ROWS;
            let cell_start = 1 + column * (TABLE_CELL_WIDTH + 1);
            let cell = &lines[3 + row][cell_start..cell_start + TABLE_CELL_WIDTH];
            let hex = format!("{code:02X}");
            let prefix = format!("{code:>3} {hex:>3} ");

            assert!(
                cell.starts_with(&prefix),
                "unexpected cell for code {code}: {cell:?}"
            );
            assert_eq!(cell.len(), TABLE_CELL_WIDTH);
        }

        let last_cell_start = 1 + (TABLE_COLUMNS - 1) * (TABLE_CELL_WIDTH + 1);
        let last_cell = &lines[24][last_cell_start..last_cell_start + TABLE_CELL_WIDTH];
        assert_eq!(last_cell, "            ");
    }

    #[test]
    fn table_formats_controls_space_printables_and_del() {
        let table = format_table();
        let lines: Vec<&str> = table.lines().collect();

        assert_eq!(
            lines[3],
            "|  0  00 NUL | 22  16 SYN | 44  2C ,   | 66  42 B   | 88  58 X   |110  6E n   |"
        );
        assert!(lines[7].contains("| 92  5C \\   |"));
        assert!(lines[13].contains("| 32  20 SP  |"));
        assert!(lines[20].contains("|127  7F DEL |"));
        assert!(lines[24].contains("| 21  15 NAK |"));
        assert!(lines[24].contains("| 65  41 A   |"));
        assert!(lines[24].ends_with("|109  6D m   |            |"));

        assert_eq!(table_cell(7), "  7  07 BEL ");
        assert_eq!(table_cell(33), " 33  21 !   ");
        assert_eq!(table_cell(126), "126  7E ~   ");
        assert_eq!(table_cell(127), "127  7F DEL ");
    }

    #[test]
    fn converts_words_to_decimal_codes() {
        assert_eq!(
            convert_text("Hi", OutputFormat::Decimal),
            Ok("72 105".to_owned())
        );
        assert_eq!(
            convert_text("ASCII", OutputFormat::Decimal),
            Ok("65 83 67 73 73".to_owned())
        );
        assert_eq!(
            convert_text("!", OutputFormat::Decimal),
            Ok("33".to_owned())
        );
    }

    #[test]
    fn converts_words_to_0x_prefixed_uppercase_hex_codes() {
        assert_eq!(
            convert_text("Hi", OutputFormat::Hex),
            Ok("0x48 0x69".to_owned())
        );
        assert_eq!(
            convert_text("Hi!", OutputFormat::Hex),
            Ok("0x48 0x69 0x21".to_owned())
        );
        assert_eq!(
            convert_text("No", OutputFormat::Hex),
            Ok("0x4E 0x6F".to_owned())
        );
        assert_eq!(convert_text("a", OutputFormat::Hex), Ok("0x61".to_owned()));
        assert_eq!(convert_text("\t", OutputFormat::Hex), Ok("0x09".to_owned()));
    }

    #[test]
    fn converts_words_to_8_bit_binary_codes() {
        assert_eq!(
            convert_text("Hi", OutputFormat::Binary),
            Ok("01001000 01101001".to_owned())
        );
        assert_eq!(
            convert_text("Hi!", OutputFormat::Binary),
            Ok("01001000 01101001 00100001".to_owned())
        );
        assert_eq!(
            convert_text("No", OutputFormat::Binary),
            Ok("01001110 01101111".to_owned())
        );
        assert_eq!(
            convert_text("a", OutputFormat::Binary),
            Ok("01100001".to_owned())
        );
        assert_eq!(
            convert_text("\t", OutputFormat::Binary),
            Ok("00001001".to_owned())
        );
        assert_eq!(
            convert_text("\u{7f}", OutputFormat::Binary),
            Ok("01111111".to_owned())
        );
    }

    #[test]
    fn conversion_preserves_spaces_and_other_whitespace() {
        assert_eq!(
            convert_text(" A B ", OutputFormat::Decimal),
            Ok("32 65 32 66 32".to_owned())
        );
        assert_eq!(
            convert_text(" A\tB ", OutputFormat::Hex),
            Ok("0x20 0x41 0x09 0x42 0x20".to_owned())
        );
        assert_eq!(
            convert_text(" A\tB ", OutputFormat::Binary),
            Ok("00100000 01000001 00001001 01000010 00100000".to_owned())
        );
    }

    #[test]
    fn token_helpers_cover_decimal_hex_and_binary_output() {
        assert_eq!(
            tokens("Hi!", OutputFormat::Decimal),
            vec!["72".to_owned(), "105".to_owned(), "33".to_owned()]
        );
        assert_eq!(
            tokens("Hi!", OutputFormat::Hex),
            vec!["0x48".to_owned(), "0x69".to_owned(), "0x21".to_owned()]
        );
        assert_eq!(
            tokens("Hi!", OutputFormat::Binary),
            vec![
                "01001000".to_owned(),
                "01101001".to_owned(),
                "00100001".to_owned()
            ]
        );
        assert!(tokens("", OutputFormat::Decimal).is_empty());
        assert!(tokens("", OutputFormat::Hex).is_empty());
        assert!(tokens("", OutputFormat::Binary).is_empty());
    }

    #[test]
    fn conversion_rejects_non_ascii_characters() {
        assert_eq!(
            convert_text("aé", OutputFormat::Decimal),
            Err(ConvertError::NonAscii {
                character: 'é',
                position: 2,
            })
        );
        assert_eq!(
            convert_text("hi 😀", OutputFormat::Hex),
            Err(ConvertError::NonAscii {
                character: '😀',
                position: 4,
            })
        );
        assert_eq!(
            convert_text("hi 😀", OutputFormat::Binary),
            Err(ConvertError::NonAscii {
                character: '😀',
                position: 4,
            })
        );
    }

    #[test]
    fn non_ascii_error_explains_the_problem() {
        let error = convert_text("é", OutputFormat::Decimal).unwrap_err();
        let message = error.to_string();

        assert!(message.contains("character 'é' at position 1 is not ASCII"));
    }

    #[test]
    fn non_ascii_error_keeps_invisible_characters_visible() {
        let error = convert_text("a\u{200b}", OutputFormat::Binary).unwrap_err();
        let message = error.to_string();

        assert!(message.contains("character '\\u{200b}' at position 2 is not ASCII"));
    }
}
