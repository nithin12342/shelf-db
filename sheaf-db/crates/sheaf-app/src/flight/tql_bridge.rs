// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// flight/tql_bridge.rs - route Arrow Flight requests to the production TQL
// engine (F31). One ticket carries either a `tql:` program or a stored row
// ticket. A TQL ticket executes `Application::execute` and returns one text
// value per row. A rejected program returns the engine error, never a fake
// row.

use crate::model::QueryOutput;
use crate::service::{Application, Request};

/// Prefix that marks a Flight ticket as a TQL program.
pub const TQL_TICKET_PREFIX: &str = "tql:";

/// Build a ticket for one TQL program.
pub fn ticket_for(program: &str) -> String {
    format!("{TQL_TICKET_PREFIX}{program}")
}

/// Return the TQL program in a ticket, if the ticket carries one.
pub fn program_from(ticket: &str) -> Option<&str> {
    ticket.strip_prefix(TQL_TICKET_PREFIX)
}

/// Execute one TQL program through the production Application path.
pub fn execute_program(program: &str) -> Result<Vec<QueryOutput>, String> {
    let application = Application::new();
    let request = Request { language: "tql".into(), query: program.to_owned() };
    application.execute(&request)
}

/// Flatten one query output to one string per row. Fields are separated by a
/// vertical bar and each value uses the Value::text encoding.
pub fn rows_from_output(output: &QueryOutput) -> Vec<String> {
    output
        .rows
        .iter()
        .map(|row| row.iter().map(|value| value.text()).collect::<Vec<_>>().join("|"))
        .collect()
}

/// Run one Flight ticket through the production TQL engine. A ticket without
/// the TQL prefix is not a query and returns an explicit error.
pub fn rows_for_ticket(ticket: &str) -> Result<Vec<String>, String> {
    let program = program_from(ticket)
        .ok_or_else(|| format!("ticket does not carry a TQL program: {ticket}"))?;
    let outputs = execute_program(program)?;
    let mut rows = Vec::new();
    for output in &outputs {
        rows.extend(rows_from_output(output));
    }
    Ok(rows)
}
