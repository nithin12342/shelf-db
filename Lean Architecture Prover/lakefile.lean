import Lake
open Lake DSL

package leanArchitectureProver

lean_lib Prover where
  roots := #[
    `ArchitectureOptimality,
    `ArchitectureUnbeatable,
    `ArchitectureROM,
    `ArchitectureOperations,
    `ArchitectureSearch,
    `ArchitectureJoins,
    `ArchitectureGraph,
    `ArchitectureConsensus,
    `ArchitectureCoverage,
    `ArchitectureReference,
    `ArchitectureDeployment,
    `ArchitectureReferenceBenchmark,
    `ArchitectureSpine,
    `ArchitectureMetadata,
    `ArchitectureSequential,
    `ArchitectureSharding,
    `ArchitectureReplication,
    `ArchitectureInvestigation,
    `ArchitectureCostModels,
    `ArchitectureSpaceAccounting,
    `ArchitecturePointLookup,
    `ArchitectureProofPacket,
    `ArchitectureMetadataOptimality,
    `ArchitectureDistributedMetadata,
    `ArchitectureComplexityComparison,
    `ArchitectureLowerBoundClosure,
    `ArchitectureFullComplexityBounds
  ]
