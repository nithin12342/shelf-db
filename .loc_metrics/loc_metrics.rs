use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Lang {
    Rust,
    Cpp,
    C,
    Zig,
}

impl Lang {
    fn from_path(path: &str) -> Option<Self> {
        match Path::new(path).extension().and_then(|e| e.to_str()) {
            Some("rs") => Some(Lang::Rust),
            Some("cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx") => Some(Lang::Cpp),
            Some("c" | "h") => Some(Lang::C),
            Some("zig") => Some(Lang::Zig),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Lang::Rust => "Rust",
            Lang::Cpp => "C++",
            Lang::C => "C",
            Lang::Zig => "Zig",
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Stats {
    files: usize,
    total_lines: usize,
    non_empty_lines: usize,
    total_chars: usize,
    inter_word_spaces: usize,
}

impl Stats {
    fn add(&mut self, other: Stats) {
        self.files += other.files;
        self.total_lines += other.total_lines;
        self.non_empty_lines += other.non_empty_lines;
        self.total_chars += other.total_chars;
        self.inter_word_spaces += other.inter_word_spaces;
    }
}

fn measure_source(content: &str) -> Stats {
    let mut stats = Stats {
        files: 1,
        total_chars: content.chars().count(),
        ..Default::default()
    };

    for raw_line in content.lines() {
        stats.total_lines += 1;

        // Strip trailing whitespace after code, then leading indentation.
        // Only spaces strictly between code tokens remain in `active_code`.
        let active_code = raw_line.trim_end().trim_start();
        if !active_code.is_empty() {
            stats.non_empty_lines += 1;
            stats.inter_word_spaces += active_code.chars().filter(|&c| c == ' ').count();
        }
    }

    stats
}

fn collect_todays_files(date_prefix: &str) -> BTreeSet<String> {
    let mut files = BTreeSet::new();

    // 1. Committed changes since midnight on the target date
    let since_arg = format!("--since={} 00:00:00", date_prefix);
    if let Ok(out) = Command::new("git")
        .args(["log", &since_arg, "--name-only", "--pretty=format:"])
        .output()
    {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() && Path::new(trimmed).is_file() {
                files.insert(trimmed.to_string());
            }
        }
    }

    // 2. Uncommitted staged/unstaged/untracked code files modified today
    if let Ok(out) = Command::new("git")
        .args(["status", "--porcelain"])
        .output()
    {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if line.len() > 3 {
                let path = line[3..].trim().trim_matches('"');
                if Path::new(path).is_file() {
                    files.insert(path.to_string());
                }
            }
        }
    }

    files
}

fn main() {
    let target_date = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "2026-12-11".to_string());

    let todays_files = collect_todays_files(&target_date);
    let langs = [Lang::Rust, Lang::Cpp, Lang::C, Lang::Zig];
    let mut grand_total = Stats::default();

    println!("Code Metrics for {} (Excluding Docs & Trailing Spaces)\n", target_date);

    for lang in langs {
        let mut lang_stats = Stats::default();
        let mut matched_paths = Vec::new();

        for path in &todays_files {
            if Lang::from_path(path) == Some(lang) {
                if let Ok(content) = fs::read_to_string(path) {
                    lang_stats.add(measure_source(&content));
                    matched_paths.push(path.as_str());
                }
            }
        }

        println!("=== {} ({} files) ===", lang.label(), lang_stats.files);
        for p in &matched_paths {
            println!("  - {}", p);
        }
        println!(
            "  Lines: {} (Non-empty: {}) | Chars: {} | Inter-word spaces: {}\n",
            lang_stats.total_lines,
            lang_stats.non_empty_lines,
            lang_stats.total_chars,
            lang_stats.inter_word_spaces
        );

        grand_total.add(lang_stats);
    }

    println!("=== GRAND TOTAL ===");
    println!(
        "Files: {} | Lines: {} (Non-empty: {}) | Chars: {} | Inter-word spaces: {}",
        grand_total.files,
        grand_total.total_lines,
        grand_total.non_empty_lines,
        grand_total.total_chars,
        grand_total.inter_word_spaces
    );
}
