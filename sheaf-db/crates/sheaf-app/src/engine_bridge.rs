// Timestamp: 2026-12-20_21-34-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// engine_bridge.rs - app-owned registration of the local TQL executor (F05).
//
// sheaf-app depends on sheaf-engine, so the engine cannot call this crate
// upward. The app registers `topological::execute` once as the engine local
// executor and converts between the app and engine result types at the
// boundary. A missing registration is an explicit engine error.

use crate::model::{ExecutionStats as AppStats, QueryOutput as AppOutput, Value};
use crate::topological;
use sheaf_engine::query::fiber_bridge;
use sheaf_engine::query::model::{
    EngineValue, ExecutionStats as EngineStats, QueryOutput as EngineOutput,
};

fn value_to_engine(value: Value) -> EngineValue {
    match value {
        Value::Null => EngineValue::Null,
        Value::Bool(flag) => EngineValue::Bool(flag),
        Value::Int(number) => EngineValue::Int(number),
        Value::Float(number) => EngineValue::Float(number),
        Value::Text(text) => EngineValue::Text(text),
    }
}

fn value_from_engine(value: EngineValue) -> Value {
    match value {
        EngineValue::Null => Value::Null,
        EngineValue::Bool(flag) => Value::Bool(flag),
        EngineValue::Int(number) => Value::Int(number),
        EngineValue::Float(number) => Value::Float(number),
        EngineValue::Text(text) => Value::Text(text),
    }
}

/// Convert an app query result into the engine result model.
pub fn output_to_engine(output: AppOutput) -> EngineOutput {
    EngineOutput {
        columns: output.columns,
        rows: output
            .rows
            .into_iter()
            .map(|row| row.into_iter().map(value_to_engine).collect())
            .collect(),
        affected: output.affected,
        tql: output.tql,
        plan: output.plan,
        stats: EngineStats {
            scanned_rows: output.stats.scanned_rows,
            candidate_rows: output.stats.candidate_rows,
            output_rows: output.stats.output_rows,
            elapsed_us: output.stats.elapsed_us,
        },
    }
}

/// Convert an engine query result back into the app result model.
pub fn output_from_engine(output: EngineOutput) -> AppOutput {
    AppOutput {
        columns: output.columns,
        rows: output
            .rows
            .into_iter()
            .map(|row| row.into_iter().map(value_from_engine).collect())
            .collect(),
        affected: output.affected,
        tql: output.tql,
        plan: output.plan,
        stats: AppStats {
            scanned_rows: output.stats.scanned_rows,
            candidate_rows: output.stats.candidate_rows,
            output_rows: output.stats.output_rows,
            elapsed_us: output.stats.elapsed_us,
        },
    }
}

fn local_executor(source: &str) -> Result<EngineOutput, String> {
    topological::execute(source).map(output_to_engine)
}

/// Register the production local TQL executor with the engine bridge.
pub fn initialize() -> bool {
    fiber_bridge::register_local_executor(local_executor)
}
