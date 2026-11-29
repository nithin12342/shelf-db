# Third side: external databases from the current benchmark cycle.
# Timestamp: 2026-11-29_17-12-16 +05:30.
# No new database container is started. These are recorded current-cycle results.
import json
from pathlib import Path

ROOT = Path.cwd()
OUT = ROOT / 'results' / 'trilateral_2026-11-29_17-12-16'
RES = ROOT / 'results'

SOURCES = {
    'SQLite': ('benchmark_cycle_2026-11-28_15-50-30/result_2026-11-28_15-50-30.json', 'sqlite_us_per_query'),
    'DuckDB': ('benchmark_cycle_2026-11-28_16-07-01/result_2026-11-28_16-07-01.json', 'duckdb_us_per_query'),
    'PostgreSQL': ('benchmark_cycle_2026-11-28_19-41-00/result_2026-11-28_19-41-00.json', 'postgres_us_per_query'),
    'MariaDB': ('benchmark_cycle_2026-11-28_19-52-05/result_2026-11-28_19-52-05.json', 'mariadb_us_per_query'),
}
ID_MAP = {'A-Q01': 'Q01', 'A-Q03': 'Q05', 'A-Q09': 'Q14', 'A-Q10': 'Q10'}

rows = []
for engine, (rel, key) in SOURCES.items():
    doc = json.loads((RES / rel).read_text(encoding='utf-8'))
    for measurement in doc['measurements']:
        source_id = measurement['id']
        for qid, mapped in ID_MAP.items():
            if mapped == source_id:
                rows.append({
                    'engine': engine,
                    'id': qid,
                    'opponent_us': measurement[key],
                    'shelfb_us': measurement['shelf_us'],
                    'checksum_match': measurement.get('checksum_match'),
                    'note': 'opponent time includes process startup; ShelfDB time is in-process elapsed_us',
                })

# MongoDB timings use a different unit. Record them separately.
mongo = json.loads((RES / 'benchmark_cycle_2026-11-29_09-33-38/result_2026-11-29_09-33-38.json').read_text(encoding='utf-8'))
mongo_ids = {'A-Q01': 'Q01', 'A-Q03': 'Q05', 'A-Q09': 'Q14', 'A-Q10': 'Q10'}
mongo_map = mongo['query_time_ms_median']
mongo_elapsed = mongo['shelfb_elapsed_us']
mongo_parity = {p['id']: p['checksum_match'] for p in mongo['parity']}
for qid, src in mongo_ids.items():
    if src in mongo_map:
        rows.append({
            'engine': 'MongoDB',
            'id': qid,
            'opponent_us': mongo_map[src] * 1000,
            'shelfb_us': mongo_elapsed[src],
            'checksum_match': mongo_parity.get(src),
            'note': 'mongosh process startup included in opponent time',
        })

(OUT / 'external_side.json').write_text(json.dumps(rows, indent=2), encoding='utf-8')
print('external_rows=', len(rows))
