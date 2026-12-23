// Timestamp: 2026-12-23_20-21-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// tql_commands.rs - Typed parser for universal sheaf TQL transaction, VCS,
// delete, and analytical commands:
//   BEGIN EPOCH | COMMIT | ROLLBACK | CHECKOUT <hash> |
//   DELETE <key> | ROLLUP | CUBE | MATCH_RECOGNIZE

/// Parsed universal sheaf control or analytical command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UniversalCommand {
    BeginEpoch,
    Commit,
    Rollback,
    Checkout { hash: String },
    Delete { key: u64 },
    Rollup,
    Cube,
    MatchRecognize,
}

/// Parse one universal sheaf TQL command string.
/// Returns an explicit error for empty or unrecognized input (no fallback).
pub fn parse_command(input: &str) -> Result<UniversalCommand, String> {
    let trimmed = input.trim().trim_end_matches(';').trim();
    if trimmed.is_empty() {
        return Err("empty universal TQL command".into());
    }
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    let head = parts[0].to_ascii_uppercase();
    match head.as_str() {
        "BEGIN" => {
            if parts.len() == 1
                || (parts.len() == 2 && parts[1].eq_ignore_ascii_case("EPOCH"))
            {
                Ok(UniversalCommand::BeginEpoch)
            } else {
                Err(format!("invalid BEGIN command: '{trimmed}'"))
            }
        }
        "COMMIT" if parts.len() == 1 => Ok(UniversalCommand::Commit),
        "ROLLBACK" if parts.len() == 1 => Ok(UniversalCommand::Rollback),
        "CHECKOUT" if parts.len() == 2 => Ok(UniversalCommand::Checkout {
            hash: parts[1].to_string(),
        }),
        "DELETE" if parts.len() == 2 => {
            let key = parts[1]
                .parse::<u64>()
                .map_err(|e| format!("invalid DELETE key '{}': {e}", parts[1]))?;
            Ok(UniversalCommand::Delete { key })
        }
        "ROLLUP" if parts.len() == 1 => Ok(UniversalCommand::Rollup),
        "CUBE" if parts.len() == 1 => Ok(UniversalCommand::Cube),
        "MATCH_RECOGNIZE" if parts.len() == 1 => Ok(UniversalCommand::MatchRecognize),
        _ => Err(format!("unsupported universal TQL command: '{trimmed}'")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_universal_sheaf_commands() {
        assert_eq!(parse_command("BEGIN EPOCH;").unwrap(), UniversalCommand::BeginEpoch);
        assert_eq!(parse_command("begin").unwrap(), UniversalCommand::BeginEpoch);
        assert_eq!(parse_command("COMMIT;").unwrap(), UniversalCommand::Commit);
        assert_eq!(parse_command("ROLLBACK").unwrap(), UniversalCommand::Rollback);
        assert_eq!(
            parse_command("CHECKOUT abc123;").unwrap(),
            UniversalCommand::Checkout { hash: "abc123".into() }
        );
        assert_eq!(
            parse_command("DELETE 42;").unwrap(),
            UniversalCommand::Delete { key: 42 }
        );
        assert_eq!(parse_command("ROLLUP").unwrap(), UniversalCommand::Rollup);
        assert_eq!(parse_command("CUBE;").unwrap(), UniversalCommand::Cube);
        assert_eq!(parse_command("MATCH_RECOGNIZE").unwrap(), UniversalCommand::MatchRecognize);
        assert!(parse_command("DELETE not_a_num").is_err());
        assert!(parse_command("UNKNOWN").is_err());
    }
}
