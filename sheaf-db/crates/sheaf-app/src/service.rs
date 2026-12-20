// Timestamp: 2026-12-05_12-23-57 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: affcfaaa6526cec441ec5f1b885c41d913da626e
//
// service.rs - the framed request handler. One language is accepted, the
// Topological Query Language (TQL). A request that names any other language
// is rejected with an explicit error.

use crate::model::MAX_REQUEST_BYTES;
use crate::{QueryOutput, Result};
use serde::{Deserialize, Serialize};
use sheaf_runtime::ingress::RequestHandler;

#[derive(Serialize, Deserialize)]
pub struct Request {
    pub language: String,
    pub query: String,
}

#[derive(Serialize, Deserialize)]
pub struct Response {
    pub ok: bool,
    pub results: Vec<QueryOutput>,
    pub error: Option<String>,
}

pub struct Application;

impl Application {
    pub fn new() -> Self {
        crate::engine_bridge::initialize();
        Self
    }

    pub fn execute(&self, request: &Request) -> Result<Vec<QueryOutput>> {
        if request.query.len() > MAX_REQUEST_BYTES {
            return Err("query exceeds request limit".into());
        }
        match request.language.as_str() {
            "tql" => {
                crate::engine_bridge::initialize();
                let output = sheaf_engine::query::fiber_bridge::execute_fiber_plan(&request.query)?;
                Ok(vec![crate::engine_bridge::output_from_engine(output)])
            }
            other => Err(format!("language must be tql, not '{other}'")),
        }
    }
}

impl Default for Application {
    fn default() -> Self {
        Self::new()
    }
}

impl RequestHandler for Application {
    fn handle(&self, bytes: &[u8]) -> Vec<u8> {
        let answer = if bytes.len() > MAX_REQUEST_BYTES {
            Err("request exceeds byte limit".into())
        } else {
            serde_json::from_slice::<Request>(bytes)
                .map_err(|e| e.to_string())
                .and_then(|request| self.execute(&request))
        };
        let response = match answer {
            Ok(results) => Response { ok: true, results, error: None },
            Err(error) => Response { ok: false, results: Vec::new(), error: Some(error) },
        };
        let encoded = serde_json::to_vec(&response).unwrap_or_else(|_| {
            b"{\"ok\":false,\"results\":[],\"error\":\"result encoding failed\"}".to_vec()
        });
        if encoded.len() > 4 * 1024 * 1024 {
            b"{\"ok\":false,\"results\":[],\"error\":\"response exceeds 4 MiB\"}".to_vec()
        } else {
            encoded
        }
    }
}
