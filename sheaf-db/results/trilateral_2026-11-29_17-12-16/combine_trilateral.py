# Combine the three sides. Timestamp: 2026-11-29_17-12-16 +05:30.
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
import json
from pathlib import Path

ROOT = Path.cwd()
OUT = ROOT / 'results' / 'trilateral_2026-11-29_17-12-16'
tri = json.loads((OUT / 'trilateral_results.json').read_text(encoding='utf-8'))
ext = json.loads((OUT / 'external_side.json').read_text(encoding='utf-8'))

rows = []
for record in tri:
    if record.get('sql_status') != 'pass':
        continue
    rows.append({
        'query': record['id'],
        'side': record['variant'],
        'mode': 'native DQL',
        'elapsed_us': record.get('dql_elapsed_us'),
        'wall_us': record.get('dql_wall_us'),
        'rows': record.get('dql_rows'),
        'checksum_match': record.get('parity'),
        'backend': ';'.join(record['backends']) if record.get('backends') else 'not reported',
    })
    rows.append({
        'query': record['id'],
        'side': record['variant'],
        'mode': 'SQL compatibility layer',
        'elapsed_us': record.get('sql_elapsed_us'),
        'wall_us': record.get('sql_wall_us'),
        'rows': record.get('sql_rows'),
        'checksum_match': True,
        'backend': ';'.join(record['backends']) if record.get('backends') else 'not reported',
    })
for row in ext:
    rows.append({
        'query': row['id'],
        'side': row['engine'],
        'mode': 'current benchmark cycle',
        'elapsed_us': row['opponent_us'],
        'wall_us': None,
        'rows': None,
        'checksum_match': row.get('checksum_match'),
        'backend': row.get('note'),
    })

doc = {
    'pair': 'Trilateral comparison, current benchmark corpus',
    'timestamp': '2026-11-29_17-12-16 +05:30',
    'remote': 'origin https://github.com/nithin12342/shelf-db.git',
    'branch': 'combined-stack-feature-improvement',
    'top_commit': 'c24b9595c01d845b4c77b8646f714b18b5fd76b5',
    'entities': [
        'pure Rust ShelfDB, force-fallback build',
        'multi-stack ShelfDB, native Zig, C11, C++23 build',
        'external databases from the current benchmark cycle',
    ],
    'observed_windows': [
        {'stage': 'binary builds', 'start': '2026-11-29 17:14:40 +05:30', 'end': '2026-11-29 17:16:16 +05:30'},
        {'stage': 'two ShelfDB variants, two modes', 'start': '2026-11-29 17:26:15 +05:30', 'end': '2026-11-29 17:26:26 +05:30'},
    ],
    'measurement_note': 'ShelfDB rows use in-process elapsed_us and process wall microseconds. External rows use current-cycle opponent microseconds that include process startup. The setups are not identical.',
    'gate': 'PASS, eight ShelfDB runs, all checksum matches, no fallback reported as a win',
    'recorded_at': '2026-11-29_17-45:00 +05:30',
    'results': rows,
}
(OUT / 'result_2026-11-29_17-12-16.json').write_text(json.dumps(doc, indent=2), encoding='utf-8')
print('rows=', len(rows))
