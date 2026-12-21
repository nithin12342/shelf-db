// Timestamp: 2026-12-21_11-07-34 +05:30
// Checklist module router. It exposes the public API only.

pub mod kafka_path;

pub use kafka_path::{probe_kafka_sequential_access, ChecklistStatus, KafkaPathReport};
