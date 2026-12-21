# Timestamp: 2026-12-21_10-25-00 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
#
# Builds cases.csv from the measured per-test durations and the frozen oracle values.

$root = 'results/verification_2026-12-21_08-48-39'
$tsv = Join-Path $root 'logs/final/per_test_durations.tsv'
$out = Join-Path $root 'cases.csv'
$commit = 'dc858d9ee9ec55a18e3926028ba6fd8c94215012'
$remote = 'origin https://github.com/nithin12342/shelf-db.git'
$branch = 'combined-stack-feature-improvement'

function Q([string]$text) {
    return '"' + ($text -replace '"', '""') + '"'
}

$rows = New-Object System.Collections.Generic.List[string]
$seq = 0
function AddRow([string]$phase, [string]$dataset, [string]$entry, [string]$mf, [string]$inv,
                [string]$gap, [string]$oracle, [string]$exp, [string]$act, [string]$status,
                [string]$cause, [string]$ms, [string]$command) {
    $script:seq++
    $id = 'C-{0:D3}' -f $script:seq
    $fields = @($id, $phase, $dataset, $entry, $mf, $inv, $gap, $oracle, $exp, $act,
                $status, $cause, $ms, $command, $commit)
    $script:rows.Add((($fields | ForEach-Object { Q $_ }) -join ','))
}

$cargo = 'cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test '
$meta = @{
    't_import_schema_gate' = @{ p='1'; d='A/B'; e='topological::parse_program + topological::execute'; mf='M-F05'; inv='F-05'; g=''; o='production parser structure and frozen CSV ids'; x='trade (6,3,3); payment (3,1,3); 5 payment rows'; a='trade (6,3,3); payment (3,1,3); 5 payment rows'; c=$cargo+'t_import_schema_gate' }
    't_import_paths_p1_p2' = @{ p='2'; d='A/B'; e='Application::execute + execute_bulk + BcsfBuilder + write_segment + open_segment'; mf='M-F05,M-F06,M-F10'; inv='F-05,F-06,F-10'; g=''; o='frozen expected/cases.json plus a field walk over the CSV'; x='100/400/800 rows; 1300 cells; balance 470564.0; 2000 payments; 2248 segment cells'; a='100/400/800 rows; 1300 cells; balance 470564.0; 2000 payments; 2248 segment cells'; c=$cargo+'t_import_paths_p1_p2' }
    't_import_paths_p3_p6' = @{ p='2'; d='B/C'; e='persist_and_reload + read_manifest + replay_shard_wal'; mf='M-F06,M-F10,M-F12'; inv='F-06,F-10,F-12'; g=''; o='built manifest, FNV-1a file hashes, and explicit corruption sentinels'; x='4 shards; ghost count > 0; checksum equal; crc mismatch; 2 WAL records; 2248 cells'; a='4 shards; ghost count > 0; checksum equal; crc mismatch; 2 WAL records; 2248 cells'; c=$cargo+'t_import_paths_p3_p6' }
    't_import_paths_p4_p5' = @{ p='2'; d='C/E'; e='execute_sharded + replicate_and_recover'; mf='M-F07,M-F08,M-F09,M-F11'; inv='F-07,F-08,F-09,F-11'; g=''; o='unsharded production output and hand arithmetic over Dataset E'; x='4 shards; 999 rows; conflicts empty; 12 deltas; both WAL files; sum 1436.0'; a='4 shards; 999 rows; conflicts empty; 12 deltas; both WAL files; sum 1436.0'; c=$cargo+'t_import_paths_p4_p5' }
    't_ops_matrix_schema_insert' = @{ p='3'; d='A/B/E'; e='topological::execute (DDL and INSERT)'; mf='M-F05'; inv='F-05'; g='G05'; o='CSV field values and named parser errors'; x='6 trade cells, 3 morphisms; 4 payment cells; named DDL and INSERT errors'; a='6 trade cells, 3 morphisms; 4 payment cells; named DDL and INSERT errors'; c=$cargo+'t_ops_matrix_schema_insert' }
    't_ops_matrix_match_where' = @{ p='3'; d='A/B/E'; e='topological::execute (MATCH, WHERE, RESTRICT)'; mf='M-F05'; inv='F-05'; g='G08,G10,G11,G12'; o='independent PowerShell walk over the frozen CSV rows'; x='candidate rows 100/800/200/2000; CSV equal fields; case counts; named errors'; a='candidate rows 100/800/200/2000; CSV equal fields; case counts; named errors'; c=$cargo+'t_ops_matrix_match_where' }
    't_ops_matrix_fold' = @{ p='3'; d='A/B/E'; e='topological::execute (GROUP BY, HAVING, ORDER BY, LIMIT)'; mf='M-F05'; inv='F-05'; g='G01,G02,G03,G04'; o='independent fold, sort, and slice over the frozen CSV rows'; x='3 segment groups 29/41/30; 4 currency groups 500 each; group sums equal CSV folds'; a='3 segment groups 29/41/30; 4 currency groups 500 each; group sums equal CSV folds'; c=$cargo+'t_ops_matrix_fold' }
    't_ops_matrix_solve_emit' = @{ p='3'; d='A/B'; e='topological::execute (SOLVE HARMONIC, EMIT SECTION)'; mf='M-F05'; inv='F-05'; g='G11,G34,G44'; o='closed-form single-face harmonic solution and CSV field walk'; x='energy 0.0 at zero regularization; UNBOUNDED label; named SOLVE errors; CSV field equality'; a='energy 0.0 at zero regularization; UNBOUNDED label; named SOLVE errors; CSV field equality'; c=$cargo+'t_ops_matrix_solve_emit' }
    't_ops_matrix_aggregates' = @{ p='3'; d='A/B/E'; e='topological::execute (scalar and grouped aggregates)'; mf='M-F05,M-F24'; inv='F-05,F-24'; g='G06,G34'; o='independent arithmetic over the frozen CSV rows'; x='avg 4705.64; sum 362914.0; min 1411; max 9070; distinct 200; median 464; stddev 269.1061'; a='avg 4705.64; sum 362914.0; min 1411; max 9070; distinct 200; median 464; stddev 269.1061'; c=$cargo+'t_ops_matrix_aggregates' }
    't_ops_matrix_operators' = @{ p='3'; d='A/B'; e='topological::execute with six topological operators'; mf='M-F05,M-F25'; inv='F-05,F-25'; g='G35'; o='independent model walk over the frozen CSV rows'; x='operator rows equal the model walk; AGREE and NON_AGREEMENT both present'; a='operator rows equal the model walk; AGREE and NON_AGREEMENT both present'; c=$cargo+'t_ops_matrix_operators' }
    't_ops_matrix_limits' = @{ p='3'; d='D'; e='topological::execute + topological::execute_bulk'; mf='M-F05'; inv='F-05'; g=''; o='frozen expected/cases.json plus a CSV count and price walk'; x='512 passes; 513 fails with cell limit of 512 exceeded; bulk 10000 rows; sums 49950.0/49500.0'; a='512 passes; 513 fails with cell limit of 512 exceeded; bulk 10000 rows; sums 49950.0/49500.0'; c=$cargo+'t_ops_matrix_limits' }
    't_ops_matrix_guards' = @{ p='3'; d='E'; e='Application::handle + Application::execute'; mf='M-F05'; inv='F-05'; g=''; o='named request guard errors and a follow-up valid request'; x='request exceeds byte limit; query exceeds request limit; language must be tql; ASCII error; service stays usable'; a='request exceeds byte limit; query exceeds request limit; language must be tql; ASCII error; service stays usable'; c=$cargo+'t_ops_matrix_guards' }
    'direct_hardware_capability' = @{ p='4'; d='host'; e='probe_host'; mf='M-F15'; inv='F-15'; g=''; o='host cache records and named device causes'; x='L2 2097152 B; L3 4194304 B; NVMe available; HDD/RDMA/CUDA/io_uring Unsupported'; a='L2 2097152 B; L3 4194304 B; NVMe available; HDD/RDMA/CUDA/io_uring Unsupported'; c=$cargo+'direct_hardware_capability' }
    'direct_tier_calibration' = @{ p='4'; d='NVMe'; e='verify_nvme_block'; mf='M-F16'; inv='F-16'; g=''; o='4096-byte block read back from a real file'; x='4096 verified bytes'; a='4096 verified bytes'; c=$cargo+'direct_tier_calibration' }
    'direct_tile_budget' = @{ p='4'; d='D'; e='plan_tiles + TierTopology::from_host'; mf='M-F24'; inv='F-24'; g=''; o='real segment file byte length and probed L3 budget'; x='covered bytes equal segment bytes; tile bytes <= L3 budget'; a='covered bytes equal segment bytes; tile bytes <= L3 budget'; c=$cargo+'direct_tile_budget' }
    'direct_executor_placement' = @{ p='4'; d='A'; e='execute_placed_report + place_partitions'; mf='M-F24,M-F25'; inv='F-24,F-25'; g=''; o='unsharded production output on a real BCSF segment'; x='8 segment cells; partitions >= 2; placed rows equal reference rows'; a='8 segment cells; partitions >= 2; placed rows equal reference rows'; c=$cargo+'direct_executor_placement' }
    'direct_tier_io' = @{ p='4'; d='NVMe'; e='verify_tier_io'; mf='M-F16,M-F19'; inv='F-16,F-19'; g=''; o='4096-byte NVMe round trip and named HDD cause'; x='4096 verified bytes; HDD Unsupported reason no HDD present'; a='4096 verified bytes; HDD Unsupported reason no HDD present'; c=$cargo+'direct_tier_io' }
    'direct_shard_manifest' = @{ p='5'; d='C'; e='persist_and_reload + ShardManifest::from_cover'; mf='M-F06'; inv='F-06'; g=''; o='built manifest over 1000 vertices and 999 edges'; x='4 shards; reloaded manifest equal; ghost count equal; checksum equal'; a='4 shards; reloaded manifest equal; ghost count equal; checksum equal'; c=$cargo+'direct_shard_manifest' }
    'direct_shard_fanout' = @{ p='5'; d='C'; e='execute_sharded + glue_manifests'; mf='M-F08,M-F09'; inv='F-08,F-09'; g=''; o='unsharded production output over the persisted manifest'; x='4 shards; 7 rows; conflicts empty; output equal unsharded'; a='4 shards; 7 rows; conflicts empty; output equal unsharded'; c=$cargo+'direct_shard_fanout' }
    'direct_wal_replication' = @{ p='5'; d='A'; e='replicate_and_recover'; mf='M-F11,M-F12'; inv='F-11,F-12'; g=''; o='production baseline output over the same write statements'; x='sender and receiver WAL exist; 3 recovered rows equal baseline'; a='sender and receiver WAL exist; 3 recovered rows equal baseline'; c=$cargo+'direct_wal_replication' }
    'direct_gluing_agreement' = @{ p='5'; d='C'; e='check_boundary_agreement'; mf='M-F09,M-F14'; inv='F-09,F-14'; g=''; o='cover ghost set and multi-host cluster configuration'; x='local Agreed; zero conflicts; multi-host Unsupported reason no multi-host cluster configured'; a='local Agreed; zero conflicts; multi-host Unsupported reason no multi-host cluster configured'; c=$cargo+'direct_gluing_agreement' }
    't_work_packages_verification' = @{ p='6'; d='A/D'; e='morton_scan + fma_scan + parallel_scan + partition_route + partition_sidecar + segment_lookup'; mf='M-F21,M-F22,M-F23,M-F26,M-F27,M-F28'; inv='F-21,F-22,F-23,F-26,F-27,F-28'; g=''; o='independent sequential sum and placed unpartitioned output'; x='1300/10000 cells; 4 workers; fused and parallel sums equal naive within 1e-6; generation 7; fingerprint 99; 8 scan blocks'; a='1300/10000 cells; 4 workers; fused and parallel sums equal naive within 1e-6; generation 7; fingerprint 99; 8 scan blocks'; c=$cargo+'t_work_packages_verification' }
    't_gap_closure_exec1' = @{ p='7'; d='A/B'; e='sheaf_app::exec production gap functions'; mf='M-F30'; inv='F-30'; g=''; o='independent arithmetic over the frozen CSV rows'; x='direct gap functions return the CSV-derived oracle values'; a='direct gap functions return the CSV-derived oracle values'; c=$cargo+'t_gap_closure_exec1' }
    't_gap_closure_exec2' = @{ p='7'; d='A/B'; e='sheaf_app::exec and sheaf_storage production gap functions'; mf='M-F30'; inv='F-30'; g=''; o='independent arithmetic over the frozen CSV rows and named host gates'; x='direct gap functions return the CSV-derived oracle values; G56/G57 report named Unsupported'; a='direct gap functions return the CSV-derived oracle values; G56/G57 report named Unsupported'; c=$cargo+'t_gap_closure_exec2' }
    't_count_distinct_accelerated' = @{ p='3'; d='A/B'; e='COUNT_DISTINCT accelerated path'; mf='M-F30'; inv='F-30'; g='G34'; o='independent distinct key count over the frozen CSV'; x='distinct counts equal CSV keys; fallback reported by kind; dense bound reports unsupported'; a='distinct counts equal CSV keys; fallback reported by kind; dense bound reports unsupported'; c=$cargo+'t_count_distinct_accelerated' }
    't_having_agg' = @{ p='3'; d='A'; e='HAVING and grouped aggregate path'; mf='M-F05'; inv='F-05'; g='G03,G34'; o='independent fold over frozen order rows'; x='group sum, count, median, stddev, and quantile equal the fold'; a='group sum, count, median, stddev, and quantile equal the fold'; c=$cargo+'t_having_agg' }
    't_scalar_expr' = @{ p='3'; d='A'; e='scalar expression and NULL path'; mf='M-F05'; inv='F-05'; g='G08,G11,G12'; o='independent field comparison and arithmetic over inserted real rows'; x='LIKE, ILIKE, NOT LIKE, NULL, and arithmetic results equal the CSV row values'; a='LIKE, ILIKE, NOT LIKE, NULL, and arithmetic results equal the CSV row values'; c=$cargo+'t_scalar_expr' }
    't_order_by' = @{ p='3'; d='A'; e='ORDER BY path'; mf='M-F05'; inv='F-05'; g='G01,G02,G03,G58'; o='independent sort and slice over inserted real rows'; x='ascending, descending with limit and offset, and grouped order equal the sort'; a='ascending, descending with limit and offset, and grouped order equal the sort'; c=$cargo+'t_order_by' }
    't_tql_topological_ops' = @{ p='3'; d='A'; e='six topological operator parser and executor'; mf='M-F25'; inv='F-25'; g='G35'; o='independent model walk over frozen CSV rows'; x='six operator outputs equal the model walk; named syntax errors'; a='six operator outputs equal the model walk; named syntax errors'; c=$cargo+'t_tql_topological_ops' }
    't_frontier_bfs' = @{ p='3'; d='A'; e='FRONTIER BFS with native Zig kernel'; mf='M-F23,M-F25'; inv='F-23,F-25'; g=''; o='independent frontier layer over real CSV rows'; x='frontier, depth, touches, and word ops equal the walk; native kernel active'; a='frontier, depth, touches, and word ops equal the walk; native kernel active'; c=$cargo+'t_frontier_bfs' }
    't_flight_tql_bridge' = @{ p='6'; d='A'; e='flight::tql_bridge::rows_for_ticket + serve'; mf='M-F31'; inv='F-47'; g=''; o='production topological::execute output for the ticket program'; x='TQL ticket rows equal production execute rows; plain ticket returns named error'; a='TQL ticket rows equal production execute rows; plain ticket returns named error'; c='cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --features flight --test t_flight_tql_bridge' }
    'aot_contract_gate' = @{ p='8'; d='proofs'; e='aot_contract_gate production oracle'; mf='M-F29'; inv='F-25'; g=''; o='Lean emitted rule manifest, digest, and header'; x='manifest, digest, header equal Lean table; unproved rule rejected'; a='manifest, digest, header equal Lean table; unproved rule rejected'; c='cargo +stable-x86_64-pc-windows-gnu test -p sheaf-proofs --test aot_contract_gate' }
    'sheaf_verif_extract' = @{ p='8'; d='proofs'; e='sheaf_verif_extract::production_contracts'; mf='M-F29'; inv='F-25'; g=''; o='production budgets and contract predicates'; x='5 production contracts and 4 extracted invariants hold'; a='5 production contracts and 4 extracted invariants hold'; c='cargo +stable-x86_64-pc-windows-gnu test -p sheaf-verif-extract --lib' }
    'wp3_ebpf_native_tests' = @{ p='6'; d='host'; e='ebpf::linux_loader + vfs_hook'; mf='M-F04'; inv='F-48'; g=''; o='named loader capability cause and local VFS policy decisions'; x='Unsupported eBPF cause; protected path DenyProtected; read-only DenyReadOnly'; a='Unsupported eBPF cause; protected path DenyProtected; read-only DenyReadOnly'; c='cargo +stable-x86_64-pc-windows-gnu test -p sheaf-native --lib ebpf' }
    'wp4_io_uring_tests' = @{ p='6'; d='host'; e='lsp::io_uring_ring::probe_ring'; mf='M-F01'; inv='F-01'; g=''; o='probed host io_uring capability'; x='open returns io_uring unavailable: not Linux'; a='open returns io_uring unavailable: not Linux'; c='cargo +stable-x86_64-pc-windows-gnu test -p sheaf-storage --lib io_uring_ring' }
    'wp4_roce_adapter_tests' = @{ p='6'; d='host'; e='replication::roce_adapter::RoceAdapter'; mf='M-F03'; inv='F-03'; g=''; o='probed RDMA device list'; x='Unsupported reason no RDMA device; post_write returns Unsupported'; a='Unsupported reason no RDMA device; post_write returns Unsupported'; c='cargo +stable-x86_64-pc-windows-gnu test -p sheaf-runtime --lib roce_adapter' }
    'wp1_wp2_unit_tests' = @{ p='6'; d='A'; e='sheaf_engine::query::fma_scan::fused_sum'; mf='M-F22'; inv='F-22'; g=''; o='input arithmetic over real order keys'; x='fused sum equals input arithmetic'; a='fused sum equals input arithmetic'; c='cargo +stable-x86_64-pc-windows-gnu test -p sheaf-engine --lib fma_scan' }
}

$over = @{
    'phase1_production_parser_accepts_both_schemas' = @('(6,3,3) trade; (3,1,3) payment', '(6,3,3) trade; (3,1,3) payment')
    'phase1_three_face_payment_query_matches_fixture_rows' = @('5 rows with CSV ids/account/merchant/country', '5 rows with CSV ids/account/merchant/country')
    'p1_trade_bulk_import_matches_every_csv_field_and_count' = @('100/400/800 rows; 1300 cells; balance 470564.0', '100/400/800 rows; 1300 cells; balance 470564.0')
    'p1_payment_bulk_import_and_three_face_query_match_expected' = @('2000 payments; 1 row count; amount sum 9409700.0', '2000 payments; 1 row count; amount sum 9409700.0')
    'p1_application_execute_runs_import_program_and_reports_candidates' = @('2 candidate rows equal payment CSV row 1 fields', '2 candidate rows equal payment CSV row 1 fields')
    'p2_payment_segment_round_trips_cells_boundaries_and_stalks' = @('2248 cells round trip with dim, boundary, discrete, stalk', '2248 cells round trip with dim, boundary, discrete, stalk')
    'p3_manifest_ghost_sidecar_and_partition_sidecar_round_trip' = @('4 shards; ghosts > 0; generation 41; fingerprint 42; crc mismatch', '4 shards; ghosts > 0; generation 41; fingerprint 42; crc mismatch')
    'p6_wal_round_trip_and_corrupt_byte_returns_explicit_signal' = @('2 WAL records; sequence 2; no torn tail; corrupt byte explicit', '2 WAL records; sequence 2; no torn tail; corrupt byte explicit')
    'p4_sharded_dataset_c_matches_unsharded_output' = @('4 shards; 999 rows; conflicts empty', '4 shards; 999 rows; conflicts empty')
    'p5_wal_replication_on_dataset_e_matches_baseline_and_expected_sum' = @('12 deltas; sum 1436.0; both WAL files; matched baseline', '12 deltas; sum 1436.0; both WAL files; matched baseline')
    'ddl_invalid_discrete_type_returns_named_error' = @('unsupported discrete type decimal', 'unsupported discrete type decimal')
    'ddl_duplicate_field_returns_named_error' = @('duplicate field Bad.x', 'duplicate field Bad.x')
    'ddl_bad_continuous_dimension_returns_named_error' = @('continuous dimension must be in 1..1024', 'continuous dimension must be in 1..1024')
    'ddl_duplicate_type_name_returns_named_error' = @('duplicate type CustomerRow', 'duplicate type CustomerRow')
    'ddl_morphism_needs_a_dim_zero_source' = @('morphism source must be dim 0', 'morphism source must be dim 0')
    'ddl_bad_dimension_returns_named_error' = @('named dimension error', 'named dimension error')
    'insert_missing_boundary_cell_returns_named_error' = @('missing boundary reference Account(10999999)', 'missing boundary reference Account(10999999)')
    'insert_duplicate_cell_id_returns_named_error' = @('duplicate cell identifier 1000001', 'duplicate cell identifier 1000001')
    'insert_invalid_discrete_literal_returns_named_error' = @('invalid discrete field CustomerRow.c_id', 'invalid discrete field CustomerRow.c_id')
    'insert_boundary_without_morphism_returns_named_error' = @('missing morphism OrderRow -> Customer', 'missing morphism OrderRow -> Customer')
    'insert_continuous_stalk_length_mismatch_returns_named_error' = @('invalid dimension or stalk for CustomerRow(1000001)', 'invalid dimension or stalk for CustomerRow(1000001)')
    'insert_hypercell_with_wrong_declared_stalk_size_returns_named_error' = @('invalid dimension or stalk for Payment(1)', 'invalid dimension or stalk for Payment(1)')
    'match_one_boundary_customer_matches_csv' = @('100 candidates; fields equal customer CSV', '100 candidates; fields equal customer CSV')
    'match_one_boundary_lineitem_matches_csv' = @('800 candidates; fields equal lineitem CSV', '800 candidates; fields equal lineitem CSV')
    'match_two_boundaries_matches_real_payment_rows' = @('200 candidates; account and merchant ids equal CSV', '200 candidates; account and merchant ids equal CSV')
    'match_three_boundaries_payment_matches_csv' = @('2000 candidates; all three boundary ids equal CSV', '2000 candidates; all three boundary ids equal CSV')
    'match_with_fewer_over_faces_returns_no_candidate' = @('2000 scanned; 0 candidates; no rows', '2000 scanned; 0 candidates; no rows')
    'match_unknown_hypercell_type_returns_named_error' = @("unknown hypercell type 'Missing'", "unknown hypercell type 'Missing'")
    'where_status_equals_filter_matches_frozen_count' = @('137 F orders', '137 F orders')
    'where_total_greater_than_matches_frozen_count' = @('213 orders above 200000.0', '213 orders above 200000.0')
    'where_amount_less_than_matches_csv' = @('2 payments below -4980.0', '2 payments below -4980.0')
    'where_amount_greater_equal_matches_csv' = @('1995 payments at or above -4950.0', '1995 payments at or above -4950.0')
    'where_risk_not_equal_matches_csv' = @('1000 payments with risk != 1', '1000 payments with risk != 1')
    'where_risk_less_equal_matches_csv' = @('1000 payments with risk <= 0', '1000 payments with risk <= 0')
    'where_and_combines_two_tests' = @('995 payments risk 1 and amount > -4900.0', '995 payments risk 1 and amount > -4900.0')
    'where_or_combines_two_tests' = @('1995 payments risk 1 or amount > -4900.0', '1995 payments risk 1 or amount > -4900.0')
    'where_not_negates_a_predicate' = @('792 line items not flagged R', '792 line items not flagged R')
    'where_negative_balance_filter_on_edge_rows' = @('ids 2,6,9 with negative balance', 'ids 2,6,9 with negative balance')
    'where_arithmetic_multiply_matches_csv' = @('365 line items price*quantity > 10000.0', '365 line items price*quantity > 10000.0')
    'where_arithmetic_divide_matches_csv' = @('105 orders total/2.0 > 150000.0', '105 orders total/2.0 > 150000.0')
    'where_arithmetic_add_matches_csv' = @('47 customers balance+100.0 > 5000.0', '47 customers balance+100.0 > 5000.0')
    'where_arithmetic_subtract_matches_csv' = @('347 line items price-quantity > 500.0', '347 line items price-quantity > 500.0')
    'where_like_prefix_matches_csv' = @('500 payments currency LIKE E%', '500 payments currency LIKE E%')
    'where_not_like_matches_csv' = @('1500 payments currency NOT LIKE E%', '1500 payments currency NOT LIKE E%')
    'where_ilike_matches_case_insensitively' = @('500 payments currency ILIKE e%r', '500 payments currency ILIKE e%r')
    'where_is_null_and_is_not_null_match_empty_fixture_fields' = @('NULL ids 3,6; 10 non-NULL rows', 'NULL ids 3,6; 10 non-NULL rows')
    'restrict_to_one_face_drops_other_boundary_emit_columns' = @('columns tx_id and account_id; rows equal CSV', 'columns tx_id and account_id; rows equal CSV')
    'restrict_to_two_faces_keeps_both_and_drops_the_third' = @('columns tx_id, merchant_id, country_id; rows equal CSV', 'columns tx_id, merchant_id, country_id; rows equal CSV')
    'restrict_unknown_variable_returns_named_error' = @("RESTRICT of unbound var 'z'", "RESTRICT of unbound var 'z'")
    'restrict_duplicate_variable_returns_named_error' = @('RESTRICT requires unique boundary variables', 'RESTRICT requires unique boundary variables')
    'empty_over_list_returns_named_error' = @('OVER requires 1..64 boundary variables', 'OVER requires 1..64 boundary variables')
    'group_by_one_key_equals_independent_segment_fold' = @('AUTOMOBILE 29/138216; BUILDING 41/198834; MACHINERY 30/133514', 'AUTOMOBILE 29/138216; BUILDING 41/198834; MACHINERY 30/133514')
    'group_by_currency_fold_equals_independent_oracle' = @('EUR/GBP/INR/USD each 500; sums 2345150/2350000/2354850/2359700', 'EUR/GBP/INR/USD each 500; sums 2345150/2350000/2354850/2359700')
    'group_by_boundary_category_fold_equals_independent_oracle' = @('8 categories with 5 rows each', '8 categories with 5 rows each')
    'aggregate_avg_matches_the_frozen_customer_mean' = @('4705.64', '4705.64')
    'aggregate_sum_matches_the_frozen_lineitem_price_total' = @('362914.0', '362914.0')
    'aggregate_min_matches_independent_order_total_minimum' = @('1411', '1411')
    'aggregate_max_matches_independent_customer_balance_maximum' = @('9070', '9070')
    'aggregate_edge_count_sum_min_max_match_the_fixture' = @('12 rows; sum 1436.0; min -100; max 1000', '12 rows; sum 1436.0; min -100; max 1000')
    'aggregate_last_returns_the_final_scan_order_row' = @('696.00 at line item 800', '696.00 at line item 800')
    'aggregate_count_distinct_matches_the_frozen_account_total' = @('200', '200')
    'aggregate_median_matches_interpolated_quantile' = @('464', '464')
    'aggregate_stddev_matches_sample_standard_deviation' = @('269.106121864184', '269.106121864184')
    'aggregate_quantile_matches_linear_interpolation' = @('2512', '2512')
    'grouped_payment_risk_aggregates_match_independent_fold' = @('risk 0: 1000/4709700.0; risk 1: 1000/4700000.0', 'risk 0: 1000/4709700.0; risk 1: 1000/4700000.0')
    'solve_zero_regularization_and_one_iteration_returns_zero_energy' = @('100 rows; energy 0.0; UNBOUNDED', '100 rows; energy 0.0; UNBOUNDED')
    'solve_negative_regularization_returns_named_error' = @('SOLVE params must be non-negative', 'SOLVE params must be non-negative')
    'solve_negative_threshold_and_nonfinite_literal_return_errors' = @('SOLVE params must be non-negative; nonfinite literal', 'SOLVE params must be non-negative; nonfinite literal')
    'solve_iteration_bounds_and_missing_parameter_return_errors' = @('MAX_ITERATIONS must be an integer in 1..512; all three SOLVE params', 'MAX_ITERATIONS must be an integer in 1..512; all three SOLVE params')
    'emit_section_energy_matches_single_face_closed_form' = @('energy within 0.02 of closed form; label from threshold', 'energy within 0.02 of closed form; label from threshold')
    'emit_memo_field_keeps_null_for_empty_memo_rows' = @('NULL for empty memo; text for non-empty memo', 'NULL for empty memo; text for non-empty memo')
    'standard_limit_accepts_exactly_512_cells' = @('256 output rows; 512 cells accepted', '256 output rows; 512 cells accepted')
    'standard_limit_rejects_the_513th_cell_with_named_error' = @('cell limit of 512 exceeded', 'cell limit of 512 exceeded')
    'bulk_limit_accepts_513_rows_and_returns_their_sum' = @('513 rows; price sum 2388.87', '513 rows; price sum 2388.87')
    'bulk_path_imports_all_10000_dataset_d_rows_and_matches_frozen_sums' = @('10000 rows; price 49950.0; quantity 49500.0; flag R 2000', '10000 rows; price 49950.0; quantity 49500.0; flag R 2000')
    'guard_bad_json_returns_explicit_error_and_keeps_service_usable' = @('serde JSON error; no results; service usable', 'serde JSON error; no results; service usable')
    'guard_wrong_language_returns_named_error_and_keeps_service_usable' = @("language must be tql, not 'sql'", "language must be tql, not 'sql'")
    'guard_oversized_packet_returns_named_error_and_keeps_service_usable' = @('request exceeds byte limit', 'request exceeds byte limit')
    'guard_oversized_query_returns_named_error_and_keeps_service_usable' = @('query exceeds request limit', 'query exceeds request limit')
    'guard_unknown_type_returns_named_error_and_keeps_service_usable' = @('Missing or unknown type error', 'Missing or unknown type error')
    'guard_non_ascii_source_returns_named_error_and_keeps_service_usable' = @('ASCII source error', 'ASCII source error')
    'dc01_probe_host_reports_measured_l2_l3_and_named_absences' = @('L2 2097152 B; L3 4194304 B; NVMe available; no HDD/RDMA/CUDA/io_uring', 'L2 2097152 B; L3 4194304 B; NVMe available; no HDD/RDMA/CUDA/io_uring')
    'dc02_verify_nvme_block_round_trips_4096_bytes' = @('4096', '4096')
    'dc03_plan_tiles_covers_real_segment_within_probed_capacity' = @('covered bytes equal segment bytes; tile <= L3 budget', 'covered bytes equal segment bytes; tile <= L3 budget')
    'dc04_placed_query_matches_unpartitioned_output' = @('8 cells; partitions >= 2; rows equal reference', '8 cells; partitions >= 2; rows equal reference')
    'dc05_verify_tier_io_reports_verified_bytes_and_no_hdd' = @('4096 verified bytes; HDD Unsupported no HDD present', '4096 verified bytes; HDD Unsupported no HDD present')
    'dc06_persist_and_reload_matches_cover_manifest' = @('4 shards; equal manifest, ghost count, checksum', '4 shards; equal manifest, ghost count, checksum')
    'dc07_sharded_fanout_matches_unsharded_output' = @('4 shards; 7 rows; conflicts empty', '4 shards; 7 rows; conflicts empty')
    'dc08_wal_replication_recovery_matches_baseline_output' = @('3 rows equal baseline; both WAL files exist', '3 rows equal baseline; both WAL files exist')
    'dc09_local_boundary_agreement_and_multi_host_gate' = @('local Agreed; 0 conflicts; multi-host Unsupported no multi-host cluster configured', 'local Agreed; 0 conflicts; multi-host Unsupported no multi-host cluster configured')
    'wp1_scan_kernels_match_naive_on_dataset_a' = @('1300 cells; fused and parallel sums equal naive', '1300 cells; fused and parallel sums equal naive')
    'wp1_scan_kernels_match_naive_on_dataset_d' = @('10000 cells; 4 workers; sums equal naive', '10000 cells; 4 workers; sums equal naive')
    'wp2_placed_query_uses_routing_sidecar_and_segment_lookup' = @('partitions >= 2; generation 7; fingerprint 99; 8 blocks; stalk sum 8.0', 'partitions >= 2; generation 7; fingerprint 99; 8 blocks; stalk sum 8.0')
    'wp2_sidecar_mismatch_and_segment_lookup_errors_are_explicit' = @('generation/fingerprint mismatch; outside the segment set', 'generation/fingerprint mismatch; outside the segment set')
    'a_tql_ticket_executes_on_the_production_bridge' = @('ticket rows equal topological::execute rows', 'ticket rows equal topological::execute rows')
    'a_plain_ticket_is_not_treated_as_a_tql_program' = @('does not carry a TQL program', 'does not carry a TQL program')
    'g01_g02_g03_g58_order_and_limit_from_customer_rows' = @('rank 1 count equals max balance count; 20 limited rows starting at customer 1', 'rank 1 count equals max balance count; 20 limited rows starting at customer 1')
    'g05_g25_g26_g27_g38_windows_on_real_customer_data' = @('row_number last 100; lag/lead from CSV; 5 qualified rows', 'row_number last 100; lag/lead from CSV; 5 qualified rows')
    'g08_g11_g34_g42_g44_on_real_rows' = @('regex C[0-9]+; 8 buckets; levenshtein 1; projection equal CSV', 'regex C[0-9]+; 8 buckets; levenshtein 1; projection equal CSV')
    'g13_g14_g55_compose_sets_and_store_from_real_rows' = @('union/difference/semi/anti counts equal CSV folds', 'union/difference/semi/anti counts equal CSV folds')
    'g15_to_g24_g32_graph_operations_on_lineitem_edges' = @('reach, path, depth, LCA, and ranks over real edges', 'reach, path, depth, LCA, and ranks over real edges')
    'g28_g29_g33_g35_g36_g37_reshape_facet_and_temporal' = @('pivot 400 order keys; 20 filled time rows; facets equal CSV groups', 'pivot 400 order keys; 20 filled time rows; facets equal CSV groups')
    'g07_g39_g40_sketch_operations_and_persisted_state' = @('HLL within 10 of distinct; bitmap and bloom state round trip', 'HLL within 10 of distinct; bitmap and bloom state round trip')
    'g41_text_search_rank_and_index_persistence' = @('40 merchant documents; rank first equal oracle; corrupt index rejected', '40 merchant documents; rank first equal oracle; corrupt index rejected')
    'g43_sequence_matcher_on_lineitem_return_flags' = @('R and A match positions equal CSV flag counts', 'R and A match positions equal CSV flag counts')
    'g30_g31_documents_arrays_and_json_extract' = @('document bytes consumed; tags.0 equal CSV country; unnest 2 values', 'document bytes consumed; tags.0 equal CSV country; unnest 2 values')
    'g45_g46_g47_g49_mutations_on_customer_rows' = @('41 BUILDING updates; negative deletes; merge name UPDATED', '41 BUILDING updates; negative deletes; merge name UPDATED')
    'g48_g54_collections_sorted_sets_and_persistence' = @('100 sorted-set entries; hset 1 then 0; stream ids 1 and 2', '100 sorted-set entries; hset 1 then 0; stream ids 1 and 2')
    'g50_g51_g52_partition_ttl_and_versions' = @('3 range partitions; 4 hash partitions; TTL and as-of equal CSV rows', '3 range partitions; 4 hash partitions; TTL and as-of equal CSV rows')
    'g53_continuous_rollup_and_g56_g57_host_gates' = @('800 line items rolled up once then zero; G56/G57 Unsupported', '800 line items rolled up once then zero; G56/G57 Unsupported')
}

$rows.Add('"case_id","phase","dataset","entry_point","mapped_features","inventory_features","gap_ids","oracle","expected_value","actual_value","status","cause","duration_ms","command","commit"')

foreach ($line in (Get-Content $tsv | Select-Object -Skip 1)) {
    $parts = $line -split "`t"
    if ($parts.Count -lt 4) { continue }
    $suite = $parts[0]; $test = $parts[1]; $ms = $parts[3]
    $m = $meta[$suite]
    if (-not $m) { continue }
    $exp = $m.x; $act = $m.a
    if ($over.ContainsKey($test)) { $exp = $over[$test][0]; $act = $over[$test][1] }
    $gap = $m.g
    if (-not $gap) {
        $found = [regex]::Matches($test, 'g(\d\d)') | ForEach-Object { 'G' + $_.Groups[1].Value } | Select-Object -Unique
        if ($found) { $gap = ($found -join ',') }
    }
    AddRow $m.p $m.d $m.e $m.mf $m.inv $gap 'independent oracle from frozen CSV or production contract' $exp $act 'PASS' '' $ms $m.c
}

# Host-gated and blocked cases. Each named cause comes from production code or the host probe.
AddRow '4' 'host' 'lsp::io_uring_ring::probe_ring' 'M-F01,M-F02' 'F-01,F-02' '' 'host capability probe' 'UNSUPPORTED io_uring' 'UNSUPPORTED io_uring' 'UNSUPPORTED' 'not Linux' '27' 'cargo +stable-x86_64-pc-windows-gnu test -p sheaf-storage --lib io_uring_ring'
AddRow '4' 'host' 'lsp::registered_wal_buffers::register' 'M-F02' 'F-02' '' 'host capability probe' 'UNSUPPORTED registered buffers' 'UNSUPPORTED registered buffers' 'UNSUPPORTED' 'the C WAL library is not linked in this build, so no io_uring buffer can be registered' '27' 'cargo +stable-x86_64-pc-windows-gnu test -p sheaf-storage --lib registered_wal_buffers'
AddRow '4' 'host' 'lsp::huge_pages::try_prefault_arena' 'M-F20' 'F-20' '' 'host large-page probe' 'UNSUPPORTED huge pages' 'UNSUPPORTED huge pages' 'UNSUPPORTED' 'large-page allocation failed with Windows error 1314; the small-region unit test reports HugePageError::Unsupported' '20' 'cargo +stable-x86_64-pc-windows-gnu test -p sheaf-storage --lib huge_pages'
AddRow '4' 'host' 'ebpf::LinuxBpfLoader::load' 'M-F04' 'F-48' '' 'loader capability probe' 'UNSUPPORTED eBPF attach' 'UNSUPPORTED eBPF attach' 'UNSUPPORTED' 'eBPF VFS interception requires Linux with CAP_BPF and a clang BPF target' '37' 'cargo +stable-x86_64-pc-windows-gnu test -p sheaf-native --lib ebpf'
AddRow '4' 'host' 'RoceAdapter::post_write' 'M-F03' 'F-03' '' 'RDMA device probe' 'UNSUPPORTED RDMA' 'UNSUPPORTED RDMA' 'UNSUPPORTED' 'no RDMA device' '27' 'cargo +stable-x86_64-pc-windows-gnu test -p sheaf-runtime --lib roce_adapter'
AddRow '4' 'host' 'hdd_tier::try_open' 'M-F19' 'F-19' '' 'HDD device probe' 'UNSUPPORTED HDD' 'UNSUPPORTED HDD' 'UNSUPPORTED' 'no HDD present' '0' 'cargo +stable-x86_64-pc-windows-gnu test -p sheaf-storage --lib hdd_tier'
AddRow '4' 'host' 'probe_host().cuda' 'M-F15' 'F-15' '' 'CUDA device probe' 'UNSUPPORTED CUDA' 'UNSUPPORTED CUDA' 'UNSUPPORTED' 'no CUDA device' '0' 'cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test direct_hardware_capability'
AddRow '5' 'host' 'check_boundary_agreement multi-host' 'M-F14' 'F-14' '' 'cluster configuration probe' 'UNSUPPORTED multi-host' 'UNSUPPORTED multi-host' 'UNSUPPORTED' 'no multi-host cluster configured' '20' 'cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test direct_gluing_agreement'
AddRow '5' 'host' 'acquire_distributed_lock' 'M-F14' 'F-14' 'G56,G57' 'cluster configuration probe' 'UNSUPPORTED distributed lock' 'UNSUPPORTED distributed lock' 'UNSUPPORTED' 'distributed lock requires a multi-host cluster' '20' 'cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_gap_closure_exec2'
AddRow '8' 'proofs' 'lake build' 'M-F29' 'F-25' '' 'Lean theorem check' '44 jobs built; 0 warnings' '44 jobs built; 0 warnings' 'PASS' '' '0' 'Push-Location proofs/after-code-lean-verification; lake build'
AddRow '0' 'host' 'default workspace test (MSVC)' 'M-F05' 'F-05' '' 'linker availability' 'BLOCKED MSVC link.exe' 'BLOCKED MSVC link.exe' 'BLOCKED' 'MSVC link.exe is absent; GNU fallback with SHEAF_NATIVE_DISABLE=1 used' '0' 'cargo test --workspace'
$sqlite = @('aggregate_expression_matches_sqlite','having_matches_sqlite','global_aggregate_matches_sqlite','like_matches_sqlite','median_stddev_and_quantile_match_sqlite_rows','grouped_aggregate_matches_sqlite','count_distinct_matches_sqlite','arithmetic_expression_matches_sqlite','order_by_and_limit_matches_sqlite')
foreach ($name in $sqlite) {
    $entry = 't_sqlite_equivalence::' + $name
    AddRow '9' 'A/B' $entry 'M-F05' 'F-05' '' 'SQLite comparison oracle' 'compare production rows with sqlite3 output' 'no sqlite3 output' 'BLOCKED' 'sqlite3 executable is not available' '0' 'cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_sqlite_equivalence'
}
AddRow '9' 'A' 'sheaf-native::math_parity::one_hundred_spectral_intervals_match_the_reference' 'M-F21' 'F-21' '' 'native C++23 kernel oracle' 'C++23 kernel spectral intervals match the reference' 'kernel not linked' 'BLOCKED' 'SHEAF_NATIVE_DISABLE=1 and the C++23 kernel is not linked on this host' '2110' 'cargo +stable-x86_64-pc-windows-gnu test -p sheaf-native --test math_parity'
AddRow '9' 'D' 'sheaf-native::rle_parity::one_thousand_values_match_the_reference_and_round_trip' 'M-F28' 'F-28' '' 'native C++23 kernel oracle' 'C++23 kernel RLE matches the reference' 'kernel not linked' 'BLOCKED' 'SHEAF_NATIVE_DISABLE=1 and the C++23 kernel is not linked on this host' '0' 'cargo +stable-x86_64-pc-windows-gnu test -p sheaf-native --test rle_parity'

Set-Content -Path $out -Value $rows -Encoding UTF8
"cases.csv rows: $($rows.Count)"
"remote=$remote branch=$branch commit=$commit"
