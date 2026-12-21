// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// flight_daemon.rs - start the Arrow Flight daemon on the production TQL
// bridge (F31). The daemon serves do_get and do_put through sheaf-app. A TQL
// ticket executes on the production Application path. A plain ticket returns
// the stored rows.

use std::net::SocketAddr;

use sheaf_app::flight::RowStore;

/// Start the Arrow Flight daemon on one socket address. Rows uploaded through
/// do_put are kept in the returned store handle.
pub async fn start(address: SocketAddr) -> Result<RowStore, String> {
    let store = RowStore::new();
    let handle = store.clone();
    sheaf_app::flight::serve(address, store)
        .await
        .map_err(|error| format!("flight daemon failed on {address}: {error}"))?;
    Ok(handle)
}

/// Run one TQL program through the same bridge that the daemon uses for a
/// `tql:` ticket. The caller gets the real row list or the engine error.
pub fn execute_tql(ticket: &str) -> Result<Vec<String>, String> {
    sheaf_app::flight::tql_bridge::rows_for_ticket(ticket)
}
