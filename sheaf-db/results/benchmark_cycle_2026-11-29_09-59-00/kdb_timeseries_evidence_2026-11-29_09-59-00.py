# Kdb+ time-series and join evidence
# Timestamp: 2026-11-29_09-59-00 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: 1abfd4db978ef4a111b17f09fc036659e47fb756
import csv
import hashlib
import json
import platform
import time
from datetime import datetime
from pathlib import Path

import pykx as kx

OUT = Path(__file__).resolve().parent / '01_KDB_TIMESERIES'
OUT.mkdir(parents=True, exist_ok=True)
TS = '2026-11-29_09-59-00'
REMOTE = 'origin https://github.com/nithin12342/shelf-db.git'
BRANCH = 'combined-stack-feature-improvement'
HEAD = '1abfd4db978ef4a111b17f09fc036659e47fb756'


def sha(rows):
    text = '\n'.join(rows)
    return hashlib.sha256(text.encode('utf-8')).hexdigest()


def fmt(v):
    if isinstance(v, float):
        return f'{round(v, 4):.4f}'
    return str(v)


def canon(obj, bucket_base=None):
    if isinstance(v := obj, bool):
        return ['1' if v else '0']
    if isinstance(obj, (int, float)):
        return [fmt(obj)]
    if isinstance(obj, dict):
        keys = list(obj.keys())
        if keys and isinstance(keys[0], tuple):
            rows = []
            for k, v in obj.items():
                if bucket_base is not None:
                    key = str(int((k[0] - bucket_base).total_seconds()) // 60)
                else:
                    key = '|'.join(fmt(x) for x in k)
                if isinstance(v, dict):
                    vals = '|'.join(fmt(v[c]) for c in sorted(v))
                else:
                    vals = fmt(v)
                rows.append(key + '|' + vals)
            return sorted(rows)
        cols = sorted(keys)
        n = len(obj[cols[0]])
        return sorted('|'.join(fmt(obj[c][i]) for c in cols) for i in range(n))
    if isinstance(obj, (list, tuple)):
        rows = []
        for r in obj:
            if isinstance(r, (list, tuple)):
                rows.append('|'.join(fmt(x) for x in r))
            else:
                rows.append(fmt(r))
        return sorted(rows)
    return [fmt(obj)]


env = {
    'timestamp': TS,
    'remote': REMOTE,
    'branch': BRANCH,
    'top_commit': HEAD,
    'host': platform.platform(),
    'python': platform.python_version(),
    'pykx_version': kx.__version__,
    'dataset': '100000 synthetic tick rows generated in q',
}
(OUT / 'environment.json').write_text(json.dumps(env, indent=2), encoding='utf-8')

lic = kx.licensed
qver = str(kx.q('.z.K'))
gate = f'Licensed: {lic}\nQ version: {qver}\nInstall step: pip install pykx\n'
if not lic:
    gate += 'unsupported: license gate failed. KDB-X Community Edition token not accepted.\n'
    (OUT / 'license_gate.txt').write_text(gate, encoding='utf-8')
    raise SystemExit(2)
(OUT / 'license_gate.txt').write_text(gate, encoding='utf-8')

kx.q('''
n: 100000;
quotes: ([] sym: n?`AAPL`GOOG`MSFT;
    time: 2026.10.27D09:00:00.000000000 + (til n) * 1000000000;
    price: 150.0 + (til n) mod 10 * 0.1;
    size: 100 + (til n) mod 50);
''')
count = int(kx.q('count quotes').py())
manifest = {
    'row_count': count,
    'first_timestamp': '2026-10-27 09:00:00',
    'spacing_seconds': 1,
    'symbols': ['AAPL', 'GOOG', 'MSFT'],
}
(OUT / 'subset_manifest.json').write_text(json.dumps(manifest, indent=2), encoding='utf-8')

queries = {
    'window': (
        'select avg price, sum size by 0D00:01:00 xbar time from quotes',
        'SELECT i/60 AS b, AVG(price) AS a, SUM(size) AS s FROM quotes GROUP BY i/60',
    ),
    'slice': (
        'select avg price, sum size from quotes where time within (2026.10.27D09:15:00.000000000; 2026.10.27D10:15:00.000000000)',
        'SELECT AVG(price) AS a, SUM(size) AS s FROM quotes WHERE i >= 900 AND i <= 4499',
    ),
    'point': (
        'select price, size from quotes where time = 2026.10.27D09:42:15.000000000',
        'SELECT price, size FROM quotes WHERE i = 2535',
    ),
    'scan': (
        'exec avg price from quotes',
        'SELECT AVG(price) AS a FROM quotes',
    ),
}
base = datetime(2026, 10, 27, 9, 0, 0)
rows_out = []
for name, (qtext, sqltext) in queries.items():
    kx.q(qtext)
    client = []
    for _ in range(3):
        t0 = time.perf_counter()
        res = kx.q(qtext)
        t1 = time.perf_counter()
        client.append((t1 - t0) * 1e6)
    internal_us = kx.q('\\t do[100; ' + qtext + ']').py() / 100.0 * 1000.0
    rows = canon(res.py(), base if name == 'window' else None)
    rows_out.append({
        'id': name,
        'pass': 'measured',
        'client_us': sum(client) / len(client),
        'internal_us': internal_us,
        'unit': 'us',
    })
    (OUT / f'kdb_{name}_rows.txt').write_text('\n'.join(rows), encoding='utf-8')
    (OUT / f'kdb_{name}_checksum.txt').write_text(sha(rows), encoding='utf-8')
    (OUT / f'shelfb_{name}_sql.txt').write_text(sqltext, encoding='utf-8')

with (OUT / 'result.csv').open('w', newline='', encoding='utf-8') as f:
    w = csv.DictWriter(f, fieldnames=['id', 'pass', 'client_us', 'internal_us', 'unit'])
    w.writeheader()
    w.writerows(rows_out)
(OUT / 'kdb_output.txt').write_text(
    'License gate: Licensed ' + str(lic) + ', q ' + qver + '\n'
    + 'Row count: ' + str(count) + '\n'
    + 'Warm-up: one untimed pass per query\n'
    + 'Measured passes: 3 per query, one thread\n'
    + '\n'.join(f'{r["id"]}: client {r["client_us"]:.1f} us, internal {r["internal_us"]:.1f} us' for r in rows_out),
    encoding='utf-8',
)
print(json.dumps({'licensed': lic, 'q': qver, 'rows': count, 'queries': len(rows_out)}))
