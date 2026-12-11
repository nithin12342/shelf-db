# ShelfDB side of the Kdb+ tick comparison
# Timestamp: 2026-11-29_09-59-00 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: 1abfd4db978ef4a111b17f09fc036659e47fb756
import csv
import hashlib
import json
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'results' / 'benchmark_cycle_2026-11-29_09-59-00' / '02_SHELFB_TIMESERIES'
KOUT = ROOT / 'results' / 'benchmark_cycle_2026-11-29_09-59-00' / '01_KDB_TIMESERIES'
OUT.mkdir(parents=True, exist_ok=True)
DB = 'data/shelf_kdb_tick'


def run(sql=None, sql_file=None):
    cmd = ['cargo', 'run', '--release', '-q', '-p', 'sheaf-app', '--bin', 'sheaf-app', '--', '--db', DB]
    if sql_file:
        cmd += ['sql-file', str(sql_file)]
    else:
        cmd += ['sql', sql]
    r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    if r.returncode != 0:
        raise RuntimeError(r.stderr[-1000:])
    return json.loads(r.stdout)


def sha(rows):
    return hashlib.sha256('\n'.join(rows).encode('utf-8')).hexdigest()


def fmt(v):
    if isinstance(v, float):
        return f'{round(v, 4):.4f}'
    return str(v)


def canon(rows):
    out = []
    for row in rows:
        cells = []
        for c in row:
            if isinstance(c, dict):
                c = next(iter(c.values()))
            cells.append(fmt(c))
        out.append('|'.join(cells))
    return sorted(out)


run(sql='CREATE TABLE quotes (i BIGINT, price DOUBLE, size BIGINT)')
BATCH = 3000
for start in range(0, 100000, BATCH):
    vals = []
    for i in range(start, min(start + BATCH, 100000)):
        vals.append(f'({i},150.0,{100 + i % 50})')
    f = OUT / f'load_{start // BATCH:03d}.sql'
    f.write_text('INSERT INTO quotes VALUES ' + ','.join(vals) + ';', encoding='utf-8')
    run(sql_file=f)

count = run(sql='SELECT COUNT(*) AS n FROM quotes')['results'][0]['rows'][0][0]
count = next(iter(count.values()))
(OUT / 'subset_manifest.json').write_text(json.dumps({'row_count': count}, indent=2), encoding='utf-8')

queries = {}
for name in ('window', 'slice', 'point', 'scan'):
    queries[name] = (KOUT / f'shelfb_{name}_sql.txt').read_text(encoding='utf-8')

rows_out = []
backends = None
for name, sql in queries.items():
    first = run(sql=sql)
    if backends is None:
        backends = subprocess.run(
            ['cargo', 'run', '--release', '-q', '-p', 'sheaf-app', '--bin', 'sheaf-app', '--', '--db', DB, 'init'],
            cwd=ROOT, capture_output=True, text=True).stdout.strip()
    t0 = time.perf_counter()
    res = run(sql=sql)
    wall_us = (time.perf_counter() - t0) * 1e6
    stats = res['results'][0]['stats']
    rows = canon(res['results'][0]['rows'])
    (OUT / f'shelfb_{name}_rows.txt').write_text('\n'.join(rows), encoding='utf-8')
    (OUT / f'shelfb_{name}_checksum.txt').write_text(sha(rows), encoding='utf-8')
    (OUT / f'shelfb_{name}_json.txt').write_text(json.dumps(res), encoding='utf-8')
    rows_out.append({
        'id': name,
        'pass': 'measured',
        'elapsed_us': stats['elapsed_us'],
        'wall_us': wall_us,
        'unit': 'us',
        'scanned_rows': stats['scanned_rows'],
        'pages_skipped': stats['pages_skipped'],
    })

with (OUT / 'result.csv').open('w', newline='', encoding='utf-8') as f:
    w = csv.DictWriter(f, fieldnames=['id', 'pass', 'elapsed_us', 'wall_us', 'unit', 'scanned_rows', 'pages_skipped'])
    w.writeheader()
    w.writerows(rows_out)
(OUT / 'backends.json').write_text(backends, encoding='utf-8')
print(json.dumps({'rows': count, 'queries': len(rows_out)}))
