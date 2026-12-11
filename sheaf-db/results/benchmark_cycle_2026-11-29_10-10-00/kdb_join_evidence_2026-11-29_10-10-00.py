# Kdb+ four-table join versus ShelfDB evidence
# Timestamp: 2026-11-29_10-10-00 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: a465b6d8b03bba1d53d8d258cf65924d690e230c
import csv
import hashlib
import json
import subprocess
import time
from pathlib import Path

import pykx as kx

ROOT = Path(__file__).resolve().parents[2]
BASE = ROOT / 'results' / 'benchmark_cycle_2026-11-29_10-10-00'
A = BASE / '01_KDB_JOIN'
B = BASE / '02_SHELFB_JOIN'
for d in (A, B):
    d.mkdir(parents=True, exist_ok=True)

QTEXT = 'select from ((payments lj accounts) lj merchants) lj countries where amount > 2000, risk = 1'
SQLTEXT = '''SELECT p.pay_id, a.name, m.category, c.region, p.amount, p.risk
FROM payment p
JOIN account a ON p.acct_id = a.acct_id
JOIN merchant m ON p.merchant_id = m.merchant_id
JOIN country c ON p.c_code = c.c_code
WHERE p.amount > 2000 AND p.risk = 1;'''
COLS = ['pay_id', 'name', 'category', 'region', 'amount', 'risk']


def sha(rows):
    return hashlib.sha256('\n'.join(sorted(rows)).encode('utf-8')).hexdigest()


def canon_q(d):
    return sorted('|'.join(str(d[c][i]) for c in COLS) for i in range(len(d[COLS[0]])))


def canon_sh(rows):
    out = []
    for row in rows:
        cells = []
        for c in row:
            if isinstance(c, dict):
                c = next(iter(c.values()))
            if isinstance(c, float):
                c = f'{round(c, 4):.4f}'
            cells.append(str(c))
        out.append('|'.join(cells))
    return sorted(out)


lic = kx.licensed
qver = str(kx.q('.z.K'))
(A / 'license_gate.txt').write_text(f'Licensed: {lic}\nQ version: {qver}\n', encoding='utf-8')
if not lic:
    (A / 'license_gate.txt').write_text('unsupported: license gate failed\n', encoding='utf-8')
    raise SystemExit(2)

kx.q('''
accounts: ([acct_id: 1001 1002 1003 1004 1005] name: `Alice`Bob`Carol`Dave`Eve; balance: 5000 300 9999 12000 750);
merchants: ([merchant_id: 2001 2002 2003] category: `grocery`travel`electronics; is_rooted: 010b);
countries: ([c_code: `US`UK] region: `na`eu);
payments: ([] pay_id: 90001 90002 90003 90004 90005; acct_id: 1001 1002 1003 1004 1005; merchant_id: 2001 2002 2001 2002 2003; c_code: `US`UK`US`UK`US; amount: 5000 300 9999 12000 750; risk: 1 0 1 0 1);
''')
kx.q(QTEXT)
internal_us = kx.q(r'\t do[1000; ' + QTEXT + ']').py() / 1000.0 * 1000.0
client = []
for _ in range(3):
    t0 = time.perf_counter()
    res = kx.q(QTEXT)
    client.append((time.perf_counter() - t0) * 1e6)
qrows = canon_q(res.py())
(A / 'kdb_rows.txt').write_text('\n'.join(qrows), encoding='utf-8')
(A / 'kdb_checksum.txt').write_text(sha(qrows), encoding='utf-8')
(A / 'kdb_result.csv').write_text(
    'id,pass,client_us,internal_us,unit\njoin,measured,' + str(sum(client) / len(client)) + ',' + str(internal_us) + ',us\n',
    encoding='utf-8')
(A / 'q_text.txt').write_text(QTEXT, encoding='utf-8')
(A / 'sql_text.txt').write_text(SQLTEXT, encoding='utf-8')

DB = 'data/shelf_kdb_join'


def run(sql):
    cmd = ['cargo', 'run', '--release', '-q', '-p', 'sheaf-app', '--bin', 'sheaf-app', '--', '--db', DB, 'sql', sql]
    r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    if r.returncode != 0:
        raise RuntimeError(r.stderr[-800:])
    return json.loads(r.stdout)


run('CREATE TABLE account (acct_id BIGINT, name TEXT, balance BIGINT)')
run('CREATE TABLE merchant (merchant_id BIGINT, category TEXT, is_rooted BIGINT)')
run('CREATE TABLE country (c_code TEXT, region TEXT)')
run('CREATE TABLE payment (pay_id BIGINT, acct_id BIGINT, merchant_id BIGINT, c_code TEXT, amount BIGINT, risk BIGINT)')
run('INSERT INTO account VALUES (1001,\'Alice\',5000),(1002,\'Bob\',300),(1003,\'Carol\',9999),(1004,\'Dave\',12000),(1005,\'Eve\',750)')
run('INSERT INTO merchant VALUES (2001,\'grocery\',0),(2002,\'travel\',1),(2003,\'electronics\',0)')
run('INSERT INTO country VALUES (\'US\',\'na\'),(\'UK\',\'eu\')')
run("INSERT INTO payment VALUES (90001,1001,2001,'US',5000,1),(90002,1002,2002,'UK',300,0),(90003,1003,2001,'US',9999,1),(90004,1004,2002,'UK',12000,0),(90005,1005,2003,'US',750,1)")
run(SQLTEXT)
times = []
for _ in range(3):
    res = run(SQLTEXT)
    times.append(res['results'][0]['stats']['elapsed_us'])
srows = canon_sh(res['results'][0]['rows'])
(B / 'shelfb_rows.txt').write_text('\n'.join(srows), encoding='utf-8')
(B / 'shelfb_checksum.txt').write_text(sha(srows), encoding='utf-8')
stats = res['results'][0]['stats']
(B / 'shelfb_result.csv').write_text(
    'id,pass,elapsed_us,scanned_rows,pages_skipped,unit\njoin,measured,'
    + str(sum(times) / len(times)) + ',' + str(stats['scanned_rows']) + ',' + str(stats['pages_skipped']) + ',us\n',
    encoding='utf-8')
backends = subprocess.run(
    ['cargo', 'run', '--release', '-q', '-p', 'sheaf-app', '--bin', 'sheaf-app', '--', '--db', DB, 'init'],
    cwd=ROOT, capture_output=True, text=True).stdout.strip()
(B / 'backends.json').write_text(backends, encoding='utf-8')

kc = (A / 'kdb_checksum.txt').read_text(encoding='utf-8').strip()
sc = (B / 'shelfb_checksum.txt').read_text(encoding='utf-8').strip()
print(json.dumps({'licensed': lic, 'q': qver, 'kdb_rows': len(qrows), 'shelfb_rows': len(srows), 'match': kc == sc}))
