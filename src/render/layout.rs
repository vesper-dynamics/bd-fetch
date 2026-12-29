//! Familiar fetch presentation: left art, title, separator, keys and swatches.
use super::accent;
use bd_theme::Theme;
use std::fmt::Write;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

#[derive(Clone, Copy)]
struct Art {
    full: &'static str,
    small: &'static str,
    ink: u8,
}
macro_rules! art {
    ($large:literal, $small:literal, $ink:literal) => {
        Art {
            full: include_str!(concat!("../../assets/logos/", $large, ".txt")),
            small: include_str!(concat!("../../assets/logos/", $small, ".txt")),
            ink: $ink,
        }
    };
}
fn distro(id: &str) -> Art {
    match id {
        "cachyos" => art!("cachyos", "cachyos_small", 44),
        "arch" | "archlinux" => art!("arch", "arch_small", 39),
        "debian" => art!("debian", "debian_small", 161),
        "ubuntu" | "kubuntu" | "xubuntu" | "lubuntu" => art!("ubuntu", "ubuntu_small", 208),
        "fedora" => art!("fedora", "fedora_small", 33),
        "nixos" => art!("nixos", "nixos_small", 75),
        "opensuse" | "opensuse-tumbleweed" | "opensuse-leap" => {
            art!("opensuse", "opensuse_small", 77)
        }
        "endeavouros" => art!("endeavouros", "endeavouros_small", 141),
        "manjaro" => art!("manjaro", "manjaro_small", 41),
        "linuxmint" => art!("linuxmint", "linuxmint_small", 113),
        _ => art!("linux", "linux_small", 220),
    }
}
const DRAGON: &str = "     /\\       /\\
    /  \\_____/  \\
   /   /     \\   \\
  /   / o   o \\   \\
  \\   \\  v  /   /
   \\___\\___/___/
       /_____\\
     BABY DRAGON";

fn width(text: &str) -> usize {
    UnicodeWidthStr::width(text)
}
fn max_width(text: &str) -> usize {
    text.lines().map(width).max().unwrap_or(0)
}
fn paint(text: &str, ink: u8, color: bool) -> String {
    if color {
        format!("\x1b[38;5;{ink}m{text}\x1b[0m")
    } else {
        text.into()
    }
}

// Wrap at words when possible; hard-break a long model token in small terminals.
fn wrap(text: &str, limit: usize) -> Vec<String> {
    let mut result = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && width(&line) + 1 + width(word) > limit {
            result.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        for ch in word.chars() {
            let len = ch.width().unwrap_or(0);
            if !line.is_empty() && width(&line) + len > limit {
                result.push(std::mem::take(&mut line));
            }
            line.push(ch);
        }
    }
    if !line.is_empty() {
        result.push(line);
    }
    if result.is_empty() {
        result.push(String::new());
    }
    result
}

#[derive(Clone, Copy)]
pub(super) struct Appearance {
    pub theme: Theme,
    pub color: bool,
    pub logo: bool,
    pub columns: Option<usize>,
    pub dragon: bool,
}

pub(super) fn compose(
    rows: &[(&str, String)],
    title: &str,
    id: &str,
    appearance: Appearance,
) -> String {
    let Appearance {
        theme,
        color,
        logo,
        columns,
        dragon,
    } = appearance;
    let color = color && theme.colors().is_some();
    let cols = columns.unwrap_or(120).max(24);
    let art = if dragon || matches!(id, "baby-dragon" | "babydragon") {
        Art {
            full: DRAGON,
            small: DRAGON,
            ink: theme.colors().map_or(183, |p| p.accent),
        }
    } else if id == "vesper" {
        // Vesper Linux uses the Baby Dragon desktop, with its own distribution label.
        Art {
            ink: theme.colors().map_or(183, |p| p.accent),
            ..art!("vesper", "vesper_small", 183)
        }
    } else {
        distro(id)
    };
    let large = max_width(art.full);
    let small = max_width(art.small);
    let chosen = if !logo {
        ""
    } else if large + 56 <= cols {
        art.full
    } else if small + 35 <= cols {
        art.small
    } else {
        ""
    };
    let art_width = max_width(chosen);
    let gap = if chosen.is_empty() { 0 } else { 3 };
    let right = cols.saturating_sub(art_width + gap).max(24);
    let mut info = Vec::new();
    // Keep the report shareable: the distro title replaces user@hostname.
    let title_lines = wrap(title, right);
    let title_width = title_lines
        .iter()
        .map(|line| width(line))
        .max()
        .unwrap_or(1);
    info.extend(title_lines.iter().map(|line| accent(line, theme, color)));
    info.push(accent(&"-".repeat(title_width), theme, color));
    for (label, data) in rows {
        let key = format!("{label}:");
        let indent = width(&key) + 1;
        let mut pieces = wrap(data, right.saturating_sub(indent).max(1)).into_iter();
        if let Some(first) = pieces.next() {
            info.push(format!("{} {first}", accent(&key, theme, color)));
            info.extend(pieces.map(|line| format!("{}{line}", " ".repeat(indent))));
        }
    }
    if color {
        info.push(String::new());
        for start in [40u8, 100] {
            info.push(
                (start..start + 8)
                    .map(|n| format!("\x1b[{n}m   \x1b[0m"))
                    .collect(),
            );
        }
    }
    let art_lines: Vec<_> = chosen.lines().collect();
    let mut out = String::new();
    for index in 0..info.len().max(art_lines.len()) {
        if !chosen.is_empty() {
            let row = art_lines.get(index).copied().unwrap_or("");
            let _ = write!(
                out,
                "{}{}",
                paint(row, art.ink, color),
                " ".repeat(art_width.saturating_sub(width(row)) + gap)
            );
        }
        if let Some(line) = info.get(index) {
            out.push_str(line);
        }
        // Avoid trailing blank space on art-only or blank rows.
        out.truncate(out.trim_end_matches(' ').len());
        out.push('\n');
    }
    out
}

#[test]
fn layout_is_width_aware_and_classic() {
    let rows = [
        (
            "CPU",
            "Some long synthetic processor brand model with many words".into(),
        ),
        ("Memory", "10 GiB / 32 GiB".into()),
    ];
    let wide = compose(
        &rows,
        "CachyOS",
        "cachyos",
        Appearance {
            theme: Theme::Vesper,
            color: false,
            logo: true,
            columns: Some(145),
            dragon: false,
        },
    );
    assert!(wide.contains("CPU: Some long synthetic"));
    assert!(wide.contains("CachyOS"));
    assert!(wide.contains("-------"));
    assert!(wide.contains(".-------------------------:"));
    let narrow = compose(
        &rows,
        "CachyOS",
        "cachyos",
        Appearance {
            theme: Theme::Vesper,
            color: false,
            logo: true,
            columns: Some(80),
            dragon: false,
        },
    );
    assert!(narrow.lines().all(|line| width(line) <= 80));
    assert!(narrow.contains("/,,,,"));
    let tiny = compose(
        &rows,
        "CachyOS",
        "cachyos",
        Appearance {
            theme: Theme::Vesper,
            color: false,
            logo: true,
            columns: Some(40),
            dragon: false,
        },
    );
    assert!(tiny.lines().all(|line| width(line) <= 40));
    assert!(!tiny.contains("/,,,,"));
    let colored = compose(
        &rows,
        "CachyOS",
        "cachyos",
        Appearance {
            theme: Theme::Vesper,
            color: true,
            logo: true,
            columns: Some(145),
            dragon: false,
        },
    );
    assert!(colored.contains("\x1b[40m   "));
    assert!(colored.contains("\x1b[107m   "));
}

#[test]
fn vesper_distribution_uses_its_own_label() {
    let mut appearance = Appearance {
        theme: Theme::Vesper,
        color: false,
        logo: true,
        columns: Some(120),
        dragon: false,
    };
    let rows = [("OS", "Vesper Linux (development)".into())];
    let wide = compose(&rows, "Vesper Linux", "vesper", appearance);
    assert!(wide.contains("VESPER LINUX"));
    assert!(!wide.contains("BABY DRAGON"));
    appearance.columns = Some(60);
    let compact = compose(&rows, "Vesper Linux", "vesper", appearance);
    assert!(compact.contains("VESPER LINUX"));
    assert!(compact.lines().all(|line| width(line) <= 60));
    appearance.columns = Some(120);
    appearance.dragon = true;
    let override_mark = compose(&rows, "Vesper Linux", "vesper", appearance);
    assert!(override_mark.contains("BABY DRAGON"));
    assert!(!override_mark.contains("VESPER LINUX"));
}
