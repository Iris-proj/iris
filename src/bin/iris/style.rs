#![allow(dead_code)]
use std::io::IsTerminal;

fn is_color_enabled() -> bool {
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    if std::env::var("TERM").map(|t| t == "dumb").unwrap_or(false) {
        return false;
    }
    std::io::stdout().is_terminal()
}

pub fn bold(s: impl std::fmt::Display) -> String {
    if is_color_enabled() {
        format!("\x1b[1m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn dim(s: impl std::fmt::Display) -> String {
    if is_color_enabled() {
        format!("\x1b[2m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn cyan(s: impl std::fmt::Display) -> String {
    if is_color_enabled() {
        format!("\x1b[36m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn bold_cyan(s: impl std::fmt::Display) -> String {
    if is_color_enabled() {
        format!("\x1b[1;36m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn green(s: impl std::fmt::Display) -> String {
    if is_color_enabled() {
        format!("\x1b[32m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn bold_green(s: impl std::fmt::Display) -> String {
    if is_color_enabled() {
        format!("\x1b[1;32m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn yellow(s: impl std::fmt::Display) -> String {
    if is_color_enabled() {
        format!("\x1b[33m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn bold_yellow(s: impl std::fmt::Display) -> String {
    if is_color_enabled() {
        format!("\x1b[1;33m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn red(s: impl std::fmt::Display) -> String {
    if is_color_enabled() {
        format!("\x1b[31m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn bold_red(s: impl std::fmt::Display) -> String {
    if is_color_enabled() {
        format!("\x1b[1;31m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn magenta(s: impl std::fmt::Display) -> String {
    if is_color_enabled() {
        format!("\x1b[35m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn bold_magenta(s: impl std::fmt::Display) -> String {
    if is_color_enabled() {
        format!("\x1b[1;35m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn colorize_help(text: &str) -> String {

    let text = text.replace("--help, help", "-h, --help, help");
    if !is_color_enabled() {
        return text;
    }

    let mut out = String::with_capacity(text.len() + 512);
    for line in text.lines() {
        if line.starts_with("Usage: ") {
            let rest = &line[7..];
            out.push_str(&bold("Usage: "));
            let mut first = true;
            for part in rest.split_whitespace() {
                if !first {
                    out.push(' ');
                }
                if first {
                    out.push_str(&bold_cyan(part));
                    first = false;
                } else if part.starts_with('-') {
                    out.push_str(&yellow(part));
                } else if (part.starts_with('<') && part.ends_with('>'))
                    || (part.contains('<') && part.contains('>'))
                {
                    out.push_str(&cyan(part));
                } else if part.starts_with('[') || part.starts_with(']') {
                    out.push_str(&dim(part));
                } else {
                    out.push_str(&green(part));
                }
            }
            out.push('\n');
        } else if line.starts_with("Required positional") {
            out.push_str(&bold_red(line));
            out.push('\n');
        } else if line.ends_with(':') && !line.starts_with(' ') {
            out.push_str(&bold_yellow(line));
            out.push('\n');
        } else if line.starts_with("  -") {
            let trimmed = line.trim_start();
            let indent = &line[..line.len() - trimmed.len()];
            if let Some(idx) = trimmed.find("  ") {
                let flag_part = &trimmed[..idx];
                let desc = &trimmed[idx..];
                out.push_str(indent);
                out.push_str(&yellow(flag_part));
                out.push_str(&dim(desc));
            } else {
                out.push_str(indent);
                out.push_str(&yellow(trimmed));
            }
            out.push('\n');
        } else if line.starts_with("  ") && !line.starts_with("    ") {
            let trimmed = line.trim_start();
            let indent = &line[..line.len() - trimmed.len()];
            if let Some(idx) = trimmed.find("  ") {
                let cmd_part = &trimmed[..idx];
                let desc = &trimmed[idx..];
                out.push_str(indent);
                out.push_str(&green(cmd_part));
                out.push_str(&dim(desc));
            } else {
                out.push_str(line);
            }
            out.push('\n');
        } else if line.starts_with("    ") && !line.trim().is_empty() {
            out.push_str("    ");
            out.push_str(&yellow(line.trim()));
            out.push('\n');
        } else if line.starts_with("Unrecognized") || line.starts_with("Error") {
            out.push_str(&bold_red(line));
            out.push('\n');
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}
