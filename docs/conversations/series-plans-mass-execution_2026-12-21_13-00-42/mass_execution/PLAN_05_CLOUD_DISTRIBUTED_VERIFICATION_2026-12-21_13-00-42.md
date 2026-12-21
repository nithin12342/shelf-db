# Plan 05: affordable cloud distributed verification

Timestamp: 2026-12-21 13:00:42 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit: 9a74c164825694bf3caa64580d227626054b9745.
Bounded context: DistributedEngine and HardwareChain.
Dependencies: Plan 02, Plan 03, Plan 04.

Result: This plan verifies the distributed stack on three real hosts. Local gates must pass first. The budget cap is three dollars. The expected cost is far below one dollar with a thirty minute hard stop.

Table 1 answers this question: what is the cloud topology? Rows are nodes. Columns are the role, the instance, and the data.

| Node | Role | Data |
|---|---|---|
| Node zero | Coordinator and metadata plane | Shard manifest and route table |
| Node one | Shard one and replica leader | Frozen trade and payment CSV rows |
| Node two | Shard two and replica follower | Frozen edge and bulk CSV rows |

1. Use Google Cloud e2-micro in one region as the default. Use Amazon Web Services t3.micro as the alternate.
2. Use one region and one zone group with private addresses. No public data egress beyond the result bundle.
3. Build the release binary locally. Copy the binary, frozen data, and a run script to each node.
4. Start node one and node two first. Start node zero last with the peer list.
5. Run the distributed suite from node zero. Capture one JSON result file per case.
6. Tear down all instances when the suite ends or when the hard timer fires.

Table 2 answers this question: what is the cost estimate? Rows are cost items. Columns are the item, the estimate, and the basis.

| Item | Estimate (dollars) | Basis |
|---|---:|---|
| Compute, Google Cloud three e2-micro for 0.5 hours | 0.01 | Three times 0.00631 dollars per hour times 0.5 |
| Compute, Amazon Web Services three t3.micro for 0.5 hours | 0.02 | Three times 0.0104 dollars per hour times 0.5 |
| Boot disks, three 10 GB standard disks for 0.5 hours | 0.01 | List price prorated to the run window |
| Network egress below 1 GB | 0.12 | Result bundle only |
| Expected total | 0.15 | Estimate, not a measured invoice |
| Hard cap | 3.00 | Budget alert and teardown timer |

Commands have this shape.

```text
[local build] -> [upload three nodes] -> [start followers] -> [start coordinator]
        -> [run distributed suite] -> [collect JSON] -> [teardown]
```

Example Google Cloud control lines:

```text
gcloud compute instances create shelf-node-0 --machine-type=e2-micro --zone=us-central1-a
gcloud compute instances create shelf-node-1 --machine-type=e2-micro --zone=us-central1-a
gcloud compute instances create shelf-node-2 --machine-type=e2-micro --zone=us-central1-a
```

Example Amazon Web Services control lines:

```text
aws ec2 run-instances --instance-type t3.micro --count 3 --region us-east-1
```

Table 3 answers this question: which cases must run in the cloud? Rows are cases. Columns are the case and the pass rule.

| Case | Pass rule |
|---|---|
| Multi host consensus | Agreement certificate with zero conflicts |
| Leader lease | One leader per term. Expired lease returns a named cause |
| Quorum read and write | Read observes the last committed write |
| Network partition simulation | Old leader rejects writes after lease expiry |
| Two phase commit | No partial write after participant abort |
| Hybrid logical clock | Monotonic order across three nodes |
| Consistent hash route | Adding node three moves the predicted key range |
| Query pushdown | Shard filtered rows equal the central result |
| Two phase aggregation | Partial shard sums merge to the frozen total |
| Anti entropy | One flipped replica byte returns a named mismatch |
| Idempotency | Replayed request id applies once |

WARNING: Set a budget alert at three dollars and a teardown timer before instance creation. Never leave instances running after the suite.

NOTE: No cloud credentials were present when this plan was written. The plan is not evidence of a cloud run. Plan 06 records the run only after commands and invoices exist.
