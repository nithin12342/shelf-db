// MongoDB canonical six-query run, executed inside the container by mongosh.
// Timestamp: 2026-12-01_21-58-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 6ea90aff935e27a96cd2d465e8ffc7a64694c89c
//
// The pipeline shapes match the SQL twins. No index is created on `i`, because
// the other engines scan without an index too. The server reports the time:
// aggregation explain gives executionStats.executionTimeMillis in milliseconds.
const queries = [
  { name: 'window', pipeline: [
      { $group: { _id: { $toLong: { $divide: ['$i', 60] } }, price: { $avg: '$price' }, size: { $sum: '$size' } } },
      { $sort: { _id: 1 } }
    ] },
  { name: 'slice', pipeline: [
      { $match: { i: { $gte: 900, $lt: 4500 } } },
      { $group: { _id: null, price: { $avg: '$price' }, size: { $sum: '$size' } } },
      { $project: { _id: 0, price: 1, size: 1 } }
    ] },
  { name: 'point', pipeline: [
      { $match: { i: 2535 } },
      { $project: { _id: 0, price: 1, size: 1 } }
    ] },
  { name: 'scan', pipeline: [
      { $group: { _id: null, price: { $avg: '$price' } } },
      { $project: { _id: 0, price: 1 } }
    ] },
  { name: 'single-groupby-1-1-1', pipeline: [
      { $match: { i: { $gte: 0, $lt: 3600 } } },
      { $group: { _id: { $toLong: { $divide: ['$i', 60] } }, price: { $avg: '$price' } } },
      { $sort: { _id: 1 } }
    ] },
  { name: 'lastpoint', pipeline: [
      { $sort: { i: -1 } },
      { $limit: 1 },
      { $project: { _id: 0, i: 1, price: 1, size: 1 } }
    ] }
];

const expected = {
  'window': 1667, 'slice': 1, 'point': 1, 'scan': 1,
  'single-groupby-1-1-1': 60, 'lastpoint': 1
};

function statsOf(explain) {
  if (explain.stages && explain.stages.length > 0 && explain.stages[0].$cursor) {
    return explain.stages[0].$cursor.executionStats;
  }
  return explain.executionStats;
}

const identity = db.quotes.aggregate([
  { $group: { _id: null, n: { $sum: 1 }, p: { $sum: '$price' }, s: { $sum: '$size' } } }
]).toArray()[0];
print('@@IDENTITY@@' + JSON.stringify(identity));

for (const query of queries) {
  // One warm-up pass, then five timed passes.
  db.quotes.aggregate(query.pipeline).toArray();
  const times = [];
  let docs = 0;
  let keys = 0;
  for (let pass = 0; pass < 5; pass++) {
    const explain = db.quotes.explain('executionStats').aggregate(query.pipeline);
    const stats = statsOf(explain);
    times.push(stats.executionTimeMillis);
    docs = stats.totalDocsExamined;
    keys = stats.totalKeysExamined;
  }
  const rows = db.quotes.aggregate(query.pipeline).toArray();
  print('@@META@@' + JSON.stringify({
    name: query.name, times: times, rows: rows.length,
    expected: expected[query.name], docs: docs, keys: keys
  }));
  print('@@BEGIN@@' + query.name);
  const header = Object.keys(rows[0]).join(',');
  print(header);
  for (const row of rows) {
    print(Object.keys(row).map(k => row[k]).join(','));
  }
  print('@@END@@' + query.name);
}
print('@@DONE@@');
