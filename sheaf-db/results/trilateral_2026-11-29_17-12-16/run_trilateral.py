# Trilateral runner. Timestamp: 2026-11-29_17-12-16 +05:30.
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Runs two ShelfDB variants in two modes over current-benchmark queries.
import hashlib
import json
import subprocess
import time
from pathlib import Path

ROOT = Path.cwd()
OUT = ROOT / 'results' / 'trilateral_2026-11-29_17-12-16'
DB = 'data/shelf_synthetic'

QUERIES = {
    'A-Q01': 'SELECT c_name FROM customer WHERE c_id = 42',
    'A-Q03': 'SELECT COUNT(*) FROM lineitem WHERE l_quantity < 5',
    'A-Q09': 'SELECT o_id, o_total FROM orders ORDER BY o_total DESC LIMIT 20',
    'A-Q10': 'SELECT o.o_id, c.c_name FROM orders o INNER JOIN customer c ON o.o_customer = c.c_id WHERE o.o_total > 250000',
}

BINS = {
    'pure_rust': OUT / 'bin' / 'shelfb_pure_rust.exe',
    'multistack': OUT / 'bin' / 'shelfb_multistack.exe',
}


def run(binary, language, text):
    cmd = [str(binary), '--db', DB, language, text]
    t0 = time.perf_counter()
    r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    wall_us = (time.perf_counter() - t0) * 1e6
    if r.returncode != 0:
        return {'ok': False, 'error': r.stderr.strip()[:300], 'wall_us': wall_us}
    doc = json.loads(r.stdout)
    if not doc.get('ok'):
        return {'ok': False, 'error': doc.get('error'), 'wall_us': wall_us}
    result = doc['results'][0]
    rows = result['rows']
    canonical = []
    for row in rows:
        cells = []
        for cell in row:
            if isinstance(cell, dict):
                cell = next(iter(cell.values()))
            if isinstance(cell, float):
                cell = f'{round(cell, 4):.4f}'
            cells.append(str(cell))
        canonical.append('|'.join(cells))
    canonical.sort()
    checksum = hashlib.sha256('\n'.join(canonical).encode()).hexdigest()
    return {
        'ok': True,
        'rows': len(rows),
        'checksum': checksum,
        'tql': result.get('tql'),
        'elapsed_us': result['stats']['elapsed_us'],
        'wall_us': wall_us,
        'backends': doc.get('backends'),
    }


records = []
for variant, binary in BINS.items():
    for qid, sql in QUERIES.items():
        sql_res = run(binary, 'sql', sql)
        rec = {'variant': variant, 'id': qid, 'sql': sql}
        if not sql_res['ok']:
            rec.update({'sql_status': 'unsupported', 'cause': sql_res['error']})
            records.append(rec)
            continue
        rec.update({
            'sql_status': 'pass',
            'sql_rows': sql_res['rows'],
            'sql_checksum': sql_res['checksum'],
            'sql_elapsed_us': sql_res['elapsed_us'],
            'sql_wall_us': sql_res['wall_us'],
            'rendered_tql': sql_res['tql'],
            'backends': sql_res['backends'],
        })
        if sql_res['tql']:
            tql_res = run(binary, 'tql', sql_res['tql'])
            if tql_res['ok']:
                rec.update({
                    'dql_status': 'pass',
                    'dql_rows': tql_res['rows'],
                    'dql_checksum': tql_res['checksum'],
                    'dql_elapsed_us': tql_res['elapsed_us'],
                    'dql_wall_us': tql_res['wall_us'],
                    'parity': tql_res['checksum'] == sql_res['checksum'],
                })
            else:
                rec.update({'dql_status': 'unsupported', 'dql_cause': tql_res['error']})
        records.append(rec)
        print(f'{variant} {qid} sql={rec.get("sql_status")} dql={rec.get("dql_status")} parity={rec.get("parity")}')

(OUT / 'trilateral_results.json').write_text(json.dumps(records, indent=2), encoding='utf-8')
print('records=', len(records))
