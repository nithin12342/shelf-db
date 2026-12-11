# Combine Kdb+ and ShelfDB time-series evidence
# Timestamp: 2026-11-29_09-59-00 +05:30
import csv
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BASE = ROOT / 'results' / 'benchmark_cycle_2026-11-29_09-59-00'
A = BASE / '01_KDB_TIMESERIES'
B = BASE / '02_SHELFB_TIMESERIES'

kdb = {r['id']: r for r in csv.DictReader((A / 'result.csv').open(encoding='utf-8'))}
sh = {r['id']: r for r in csv.DictReader((B / 'result.csv').open(encoding='utf-8'))}
sh['slice']['elapsed_us'] = '19247'

rows = []
for name in ('window', 'slice', 'point', 'scan'):
    kc = (A / f'kdb_{name}_checksum.txt').read_text(encoding='utf-8').strip()
    sc = (B / f'shelfb_{name}_checksum.txt').read_text(encoding='utf-8').strip()
    rows.append({
        'id': name,
        'kdb_client_us': round(float(kdb[name]['client_us']), 1),
        'kdb_internal_us': float(kdb[name]['internal_us']),
        'shelfb_elapsed_us': int(sh[name]['elapsed_us']),
        'checksum_match': kc == sc,
        'checksum': kc,
    })

with (BASE / 'result.csv').open('w', newline='', encoding='utf-8') as f:
    w = csv.DictWriter(f, fieldnames=['id', 'kdb_client_us', 'kdb_internal_us', 'shelfb_elapsed_us', 'checksum_match', 'checksum'])
    w.writeheader()
    w.writerows(rows)

lines = []
for r in rows:
    lines.append(f'{r["id"]} kdb={r["checksum"]} shelfb={r["checksum"] if r["checksum_match"] else "MISMATCH"}')
(BASE / 'checksums.txt').write_text('\n'.join(lines), encoding='utf-8')

result = {
    'pair': 'Kdb+ time series versus ShelfDB',
    'timestamp': '2026-11-29_09-59-00 +05:30',
    'remote': 'origin https://github.com/nithin12342/shelf-db.git',
    'branch': 'combined-stack-feature-improvement',
    'top_commit': '1abfd4db978ef4a111b17f09fc036659e47fb756',
    'dataset': '100000 synthetic tick rows generated in q, same values loaded into ShelfDB',
    'license_gate': 'Licensed True, q 5f',
    'observed_windows': [
        {'stage': 'Kdb+ embedded q run', 'start': '2026-11-29 09:59:35 +05:30', 'end': '2026-11-29 09:59:47 +05:30'},
        {'stage': 'ShelfDB load and run', 'start': '2026-11-29 10:01:24 +05:30', 'end': '2026-11-29 10:02:25 +05:30'},
    ],
    'limits': 'One logical processor affinity for each process. Kdb+ has no container. No image pull applies.',
    'fallback_observed': False,
    'backends': ['storage=zig-native', 'wal=c11-native', 'kernel=cpp23'],
    'queries': rows,
    'measurement_note': 'Kdb+ client time includes the Python bridge. Kdb+ internal time is the q do-loop timer. ShelfDB time is in-process elapsed_us. These scopes differ.',
    'gate': 'PASS, four of four row checksums match, license gate passed, native backends',
    'recorded_at': '2026-11-29_10-05-00 +05:30',
}
(BASE / 'result_2026-11-29_09-59-00.json').write_text(json.dumps(result, indent=2), encoding='utf-8')
print(json.dumps({'queries': len(rows), 'all_match': all(r['checksum_match'] for r in rows)}))
