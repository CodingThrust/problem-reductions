//! Reduction rules between NP-hard problems.

pub(crate) mod decisionilp_sat;

pub mod analysis;
pub mod registry;
mod weight_casts;

#[cfg(test)]
#[path = "../unit_tests/rules/weight_casts.rs"]
mod test_weight_casts;
pub use registry::{
    EdgeCapabilities, ParameterContractError, ReductionEntry, ReductionParameterContract,
    ReductionParameterDeclarations, UnavailableParameterField,
};
#[doc(hidden)]
pub use traits::aggregate_view;

pub(crate) mod betweenness_ilp;
pub(crate) mod bicliquecover_bmf;
pub(crate) mod binaryconstraintsatisfaction_ksatisfiability_k2;
pub(crate) mod binaryconstraintsatisfaction_ksatisfiability_k3;
pub(crate) mod binaryconstraintsatisfaction_satisfiability;
pub(crate) mod bmf_bicliquecover;
pub(crate) mod booleancardinalityconstraints_satisfiability;
pub(crate) mod boundeddiameterspanningtree_ilp;
pub(crate) mod boundedplanning_satisfiability;
pub(crate) mod circuit_sat;
pub(crate) mod circuit_spinglass;
pub(crate) mod circuitinequivalence_ksatisfiability;
mod closestvectorproblem_qubo;
pub(crate) mod coloring_qubo;
pub(crate) mod cyclicordering_ilp;
pub(crate) mod decisionmaximumindependentset_integralflowbundles;
pub(crate) mod decisionminimumdominatingset_minimumsummulticenter;
pub(crate) mod decisionminimumdominatingset_minmaxmulticenter;
pub(crate) mod decisionminimumvertexcover_hamiltoniancircuit;
pub(crate) mod dominatinginducedmatching_satisfiability;
pub(crate) mod efficientdominatingset_satisfiability;
pub(crate) mod ensemblecomputation_ilp;
pub(crate) mod exactcoverby3sets_algebraicequationsovergf2;
pub(crate) mod exactcoverby3sets_boundeddiameterspanningtree;
pub(crate) mod exactcoverby3sets_maximumsetpacking;
pub(crate) mod exactcoverby3sets_minimumaxiomset;
pub(crate) mod exactcoverby3sets_minimumfaultdetectiontestset;
pub(crate) mod exactcoverby3sets_satisfiability;
pub(crate) mod exactcoverby3sets_staffscheduling;
pub(crate) mod exactcoverby3sets_subsetproduct;
pub(crate) mod factoring_circuit;
mod graph;
pub(crate) mod minimumweightandorgraph_ilp;
pub(crate) mod partitionintoperfectmatchings_ilp;
pub(crate) mod twodimensionalconsecutivesets_ilp;
pub(crate) use graph::{RecoveryStep, recover_completed_result};
mod binpacking_casts;
mod comparativecontainment_casts;
pub(crate) mod generalizedexactcover_satisfiability;
pub(crate) mod graph_helpers;
pub(crate) mod graphpartitioning_maxcut;
pub(crate) mod graphpartitioning_qubo;
pub(crate) mod hamiltoniancircuit_biconnectivityaugmentation;
pub(crate) mod hamiltoniancircuit_bottlenecktravelingsalesman;
pub(crate) mod hamiltoniancircuit_hamiltonianpath;
pub(crate) mod hamiltoniancircuit_ilp;
pub(crate) mod hamiltoniancircuit_longestcircuit;
pub(crate) mod hamiltoniancircuit_quadraticassignment;
pub(crate) mod hamiltoniancircuit_ruralpostman;
pub(crate) mod hamiltoniancircuit_stackercrane;
pub(crate) mod hamiltoniancircuit_strongconnectivityaugmentation;
pub(crate) mod hamiltoniancircuit_travelingsalesman;
pub(crate) mod hamiltonianpath_degreeconstrainedspanningtree;
pub(crate) mod hamiltonianpath_isomorphicspanningtree;
pub(crate) mod hamiltonianpathbetweentwovertices_longestpath;
pub(crate) mod ilp_casts;
pub(crate) mod ilp_i64_ilp_bool;
pub(crate) mod integerknapsack_ilp;
pub(crate) mod kclique_balancedcompletebipartitesubgraph;
pub(crate) mod kclique_conjunctivebooleanquery;
pub(crate) mod kclique_subgraphisomorphism;
pub(crate) mod kcoloring_bicliquecover;
mod kcoloring_casts;
pub(crate) mod kcoloring_clustering;
pub(crate) mod kcoloring_ksatisfiability_k2;
pub(crate) mod kcoloring_ksatisfiability_k3;
pub(crate) mod kcoloring_partitionintocliques;
pub(crate) mod kcoloring_twodimensionalconsecutivesets;
pub(crate) mod kernel_satisfiability;
mod knapsack_qubo;
pub(crate) mod ksatisfiability_acyclicpartition;
pub(crate) mod ksatisfiability_bicliquecover;
pub(crate) mod ksatisfiability_cyclicordering;
pub(crate) mod ksatisfiability_decisionminimumvertexcover;
pub(crate) mod ksatisfiability_directedtwocommodityintegralflow;
pub(crate) mod ksatisfiability_feasibleregisterassignment;
pub(crate) mod ksatisfiability_kclique;
pub(crate) mod ksatisfiability_kernel;
pub(crate) mod ksatisfiability_monochromatictriangle;
pub(crate) mod ksatisfiability_oneinthreesatisfiability;
pub(crate) mod ksatisfiability_preemptivescheduling;
pub(crate) mod ksatisfiability_quadraticcongruences;
pub(crate) mod ksatisfiability_quadraticdiophantineequations;
pub(crate) mod ksatisfiability_qubo;
pub(crate) mod ksatisfiability_registersufficiency;
pub(crate) mod ksatisfiability_simultaneousincongruences;
pub(crate) mod ksatisfiability_subsetsum;
pub(crate) mod ksatisfiability_timetabledesign;
pub(crate) mod longestcommonsubsequence_maximumindependentset;
mod longestpath_casts;
mod maxcut_casts;
pub(crate) mod maxcut_minimumcutintoboundedsets;
pub(crate) mod maxcut_minimummatrixcover;
pub(crate) mod maximum2satisfiability_maxcut;
mod maximumclique_casts;
pub(crate) mod maximumclique_maximumindependentset;
mod maximumcokplex_casts;
mod maximumedgeweightedkclique_casts;
mod maximumindependentset_casts;
mod maximumindependentset_gridgraph;
pub(crate) mod maximumindependentset_maximumclique;
pub(crate) mod maximumindependentset_maximumsetpacking;
mod maximumindependentset_triangular;
pub(crate) mod maximummatching_maximumsetpacking;
mod maximumsetpacking_casts;
pub(crate) mod maximumsetpacking_qubo;
pub(crate) mod minesweeperconsistency_satisfiability;
pub(crate) mod minimumcodegenerationunlimitedregisters_ilp;
pub(crate) mod minimumcostmaximumflow_minimumcostcirculation;
pub(crate) mod minimumcoveringbycliques_minimumintersectiongraphbasis;
pub(crate) mod minimumdiscreteplanarinversekinematics_qubo;
mod minimumdominatingset_casts;
mod minimumfeedbackvertexset_casts;
pub(crate) mod minimumfeedbackvertexset_minimumcodegenerationunlimitedregisters;
pub(crate) mod minimummaximalmatching_maximumachromaticnumber;
pub(crate) mod minimummaximalmatching_minimummatrixdomination;
pub(crate) mod minimummultiwaycut_qubo;
mod minimumtardinesssequencing_casts;
mod minimumvertexcover_casts;
pub(crate) mod minimumvertexcover_comparativecontainment;
pub(crate) mod minimumvertexcover_ensemblecomputation;
pub(crate) mod minimumvertexcover_longestcommonsubsequence;
pub(crate) mod minimumvertexcover_maximumindependentset;
pub(crate) mod minimumvertexcover_minimumfeedbackarcset;
pub(crate) mod minimumvertexcover_minimumfeedbackvertexset;
pub(crate) mod minimumvertexcover_minimumhittingset;
pub(crate) mod minimumvertexcover_minimumsetcovering;
pub(crate) mod minimumvertexcover_minimumweightandorgraph;
mod minmaxmulticenter_casts;
mod mixedchinesepostman_casts;
pub(crate) mod monochromatictriangle_ksatisfiability;
pub(crate) mod naesatisfiability_maxcut;
pub(crate) mod naesatisfiability_partitionintoperfectmatchings;
pub(crate) mod naesatisfiability_satisfiability;
pub(crate) mod naesatisfiability_setsplitting;
pub(crate) mod nontautology_satisfiability;
pub(crate) mod numerical3dimensionalmatching_numericalmatchingwithtargetsums;
pub(crate) mod oneinthreesatisfiability_ksatisfiability;
pub(crate) mod optimallineararrangement_consecutiveonesmatrixaugmentation;
pub(crate) mod optimallineararrangement_sequencingtominimizeweightedcompletiontime;
pub(crate) mod paintshop_qubo;
pub(crate) mod partition_binpacking;
pub(crate) mod partition_cosineproductintegration;
pub(crate) mod partition_integralflowwithmultipliers;
pub(crate) mod partition_knapsack;
pub(crate) mod partition_multiprocessorscheduling;
pub(crate) mod partition_openshopscheduling;
pub(crate) mod partition_productionplanning;
pub(crate) mod partition_sequencingtominimizetardytaskweight;
pub(crate) mod partition_subsetsum;
pub(crate) mod partition_sumofsquarespartition;
pub(crate) mod partitionintocliques_minimumcoveringbycliques;
pub(crate) mod partitionintopathsoflength2_boundedcomponentspanningforest;
mod prizecollectingsteinerforest_casts;
pub(crate) mod prizecollectingsteinerforest_steinertree;
mod qubo_casts;
pub(crate) mod renamablehorn_ksatisfiability;
pub(crate) mod rootedtreearrangement_rootedtreestorageassignment;
pub(crate) mod sat_circuitsat;
pub(crate) mod sat_coloring;
pub(crate) mod sat_helpers;
pub(crate) mod sat_ksat;
pub(crate) mod sat_maximumindependentset;
pub(crate) mod sat_minimumdominatingset;
pub(crate) mod satisfiability_integralflowhomologousarcs;
pub(crate) mod satisfiability_maximum2satisfiability;
pub(crate) mod satisfiability_naesatisfiability;
pub(crate) mod satisfiability_nontautology;
pub(crate) mod setsplitting_betweenness;
pub(crate) mod setsplitting_naesatisfiability;
mod spinglass_casts;
pub(crate) mod spinglass_maxcut;
pub(crate) mod spinglass_qubo;
mod steinertree_casts;
pub(crate) mod subsetsum_closestvectorproblem;
pub(crate) mod subsetsum_integerexpressionmembership;
pub(crate) mod subsetsum_partition;
#[cfg(test)]
pub(crate) mod test_helpers;

#[cfg(test)]
#[path = "../unit_tests/rules/aggregate_contracts.rs"]
mod aggregate_contracts;
pub(crate) mod threedimensionalmatching_minimumweightdecoding;
pub(crate) mod threedimensionalmatching_threepartition;
pub(crate) mod threeedgecoloring_ksatisfiability;
pub(crate) mod threepartition_resourceconstrainedscheduling;
pub(crate) mod threepartition_sequencingwithreleasetimesanddeadlines;
mod traits;
pub(crate) mod travelingsalesman_qubo;

pub mod unitdiskmapping;

pub(crate) mod acyclicpartition_ilp;
pub(crate) mod balancedcompletebipartitesubgraph_ilp;
pub(crate) mod biconnectivityaugmentation_ilp;
pub(crate) mod binpacking_ilp;
pub(crate) mod bmf_ilp;
pub(crate) mod bottlenecktravelingsalesman_ilp;
pub(crate) mod boundedcomponentspanningforest_ilp;
pub(crate) mod capacityassignment_ilp;
pub(crate) mod circuit_ilp;
pub(crate) mod closeststring_ilp;
pub(crate) mod closestsubstring_ilp;
pub(crate) mod clustering_ilp;
pub(crate) mod coloring_ilp;
pub(crate) mod consecutiveblockminimization_ilp;
pub(crate) mod consecutiveonesmatrixaugmentation_ilp;
pub(crate) mod consecutiveonessubmatrix_ilp;
pub(crate) mod consistencyofdatabasefrequencytables_ilp;
pub(crate) mod directedhamiltonianpath_ilp;
pub(crate) mod directedtwocommodityintegralflow_ilp;
pub(crate) mod disjointconnectingpaths_ilp;
pub(crate) mod eulerianpath_ilp;
pub(crate) mod exactcoverby3sets_ilp;
pub(crate) mod expectedretrievalcost_ilp;
pub(crate) mod factoring_ilp;
pub(crate) mod feasibleregisterassignment_ilp;
pub(crate) mod flowshopscheduling_ilp;
pub(crate) mod graphpartitioning_ilp;
pub(crate) mod hamiltonianpath_ilp;
pub(crate) mod highlyconnecteddeletion_ilp;
mod ilp_bool_ilp_i64;
mod ilp_bounded_ilp;
pub(crate) mod ilp_helpers;
pub(crate) mod ilp_qubo;
pub(crate) mod integralflowbundles_ilp;
pub(crate) mod integralflowhomologousarcs_ilp;
pub(crate) mod integralflowwithmultipliers_ilp;
pub(crate) mod isomorphicspanningtree_ilp;
pub(crate) mod kclique_ilp;
pub(crate) mod kernel_ilp;
pub(crate) mod knapsack_ilp;
pub(crate) mod lengthboundeddisjointpaths_ilp;
pub(crate) mod longestcircuit_ilp;
pub(crate) mod longestcommonsubsequence_ilp;
pub(crate) mod longestpath_ilp;
pub(crate) mod maximalis_ilp;
pub(crate) mod maximum2satisfiability_ilp;
pub(crate) mod maximumclique_ilp;
pub(crate) mod maximumcokplex_ilp;
pub(crate) mod maximumcommonedgesubgraph_ilp;
pub(crate) mod maximumcontactmapoverlap_ilp;
pub(crate) mod maximumdomaticnumber_ilp;
pub(crate) mod maximumedgeweightedkclique_ilp;
pub(crate) mod maximumleafspanningtree_ilp;
pub(crate) mod maximumlikelihoodranking_ilp;
pub(crate) mod maximummatching_ilp;
pub(crate) mod maximumsetpacking_ilp;
pub(crate) mod minimumcapacitatedspanningtree_ilp;
pub(crate) mod minimumcoveringbycliques_ilp;
pub(crate) mod minimumcutintoboundedsets_ilp;
pub(crate) mod minimumdominatingset_ilp;
pub(crate) mod minimumedgecostflow_ilp;
pub(crate) mod minimumexternalmacrodatacompression_ilp;
pub(crate) mod minimumfaultdetectiontestset_ilp;
pub(crate) mod minimumfeedbackarcset_ilp;
pub(crate) mod minimumfeedbackvertexset_ilp;
pub(crate) mod minimumgraphbandwidth_ilp;
pub(crate) mod minimumhittingset_ilp;
pub(crate) mod minimuminternalmacrodatacompression_ilp;
pub(crate) mod minimummatrixcover_ilp;
pub(crate) mod minimummaximalmatching_ilp;
pub(crate) mod minimummetricdimension_ilp;
pub(crate) mod minimummultiwaycut_ilp;
pub(crate) mod minimumsetcovering_ilp;
pub(crate) mod minimumsummulticenter_ilp;
pub(crate) mod minimumtardinesssequencing_ilp;
pub(crate) mod minimumweightdecoding_ilp;
pub(crate) mod minmaxmulticenter_ilp;
pub(crate) mod mixedchinesepostman_ilp;
pub(crate) mod monochromatictriangle_ilp;
pub(crate) mod multiplechoicebranching_ilp;
pub(crate) mod multiplecopyfileallocation_ilp;
pub(crate) mod multiprocessorscheduling_ilp;
pub(crate) mod naesatisfiability_ilp;
pub(crate) mod numericalmatchingwithtargetsums_ilp;
pub(crate) mod oneinthreesatisfiability_ilp;
pub(crate) mod openshopscheduling_ilp;
pub(crate) mod optimallineararrangement_ilp;
pub(crate) mod optimumcommunicationspanningtree_ilp;
pub(crate) mod paintshop_ilp;
pub(crate) mod partiallyorderedknapsack_ilp;
pub(crate) mod partitionintocliques_ilp;
pub(crate) mod partitionintopathsoflength2_ilp;
pub(crate) mod partitionintotriangles_ilp;
pub(crate) mod pathconstrainednetworkflow_ilp;
pub(crate) mod precedenceconstrainedscheduling_ilp;
pub(crate) mod preemptivescheduling_ilp;
pub(crate) mod productionplanning_ilp;
pub(crate) mod quadraticassignment_ilp;
pub(crate) mod qubo_ilp;
pub(crate) mod rectilinearpicturecompression_ilp;
pub(crate) mod registersufficiency_ilp;
pub(crate) mod resourceconstrainedscheduling_ilp;
pub(crate) mod rootedtreestorageassignment_ilp;
pub(crate) mod ruralpostman_ilp;
pub(crate) mod schedulingtominimizeweightedcompletiontime_ilp;
pub(crate) mod schedulingwithindividualdeadlines_ilp;
pub(crate) mod sequencingtominimizemaximumcumulativecost_ilp;
pub(crate) mod sequencingtominimizetardytaskweight_ilp;
pub(crate) mod sequencingtominimizeweightedcompletiontime_ilp;
pub(crate) mod sequencingtominimizeweightedtardiness_ilp;
pub(crate) mod sequencingwithdeadlinesandsetuptimes_ilp;
pub(crate) mod sequencingwithinintervals_ilp;
pub(crate) mod sequencingwithreleasetimesanddeadlines_ilp;
pub(crate) mod setsplitting_ilp;
pub(crate) mod shortestcommonsupersequence_ilp;
pub(crate) mod shortestweightconstrainedpath_ilp;
pub(crate) mod sparsematrixcompression_ilp;
pub(crate) mod stackercrane_ilp;
pub(crate) mod steinertree_ilp;
pub(crate) mod stringtostringcorrection_ilp;
pub(crate) mod strongconnectivityaugmentation_ilp;
pub(crate) mod subgraphisomorphism_ilp;
pub(crate) mod sumofsquarespartition_ilp;
pub(crate) mod threedimensionalmatching_ilp;
pub(crate) mod threepartition_ilp;
pub(crate) mod timetabledesign_ilp;
pub(crate) mod travelingsalesman_ilp;
pub(crate) mod undirectedflowlowerbounds_ilp;
pub(crate) mod undirectedtwocommodityintegralflow_ilp;

#[cfg(test)]
pub(crate) use graph::ReductionEdgeData;
pub use graph::{
    AggregateReductionChain, ExecutePathsError, ExecutedPath, NeighborInfo, NeighborTree,
    PathParameterError, ReductionChain, ReductionEdgeInfo, ReductionGraph, ReductionMode,
    ReductionPath, ReductionStep, TraversalFlow,
};
pub use traits::{
    AggregateReductionResult, ExtractionError, ExtractionResult, ReduceTo, ReduceToAggregate,
    ReductionError, ReductionResult, VariantReductionResult,
};
pub(crate) use traits::{DynReductionResult, validate_target_solution};

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    let mut specs = Vec::new();
    specs.extend(partitionintoperfectmatchings_ilp::canonical_rule_example_specs());
    specs.extend(minimumweightandorgraph_ilp::canonical_rule_example_specs());
    specs.extend(boundeddiameterspanningtree_ilp::canonical_rule_example_specs());
    specs.extend(betweenness_ilp::canonical_rule_example_specs());
    specs.extend(minimumcodegenerationunlimitedregisters_ilp::canonical_rule_example_specs());
    specs.extend(cyclicordering_ilp::canonical_rule_example_specs());
    specs.extend(twodimensionalconsecutivesets_ilp::canonical_rule_example_specs());
    specs.extend(bicliquecover_bmf::canonical_rule_example_specs());
    specs.extend(bmf_bicliquecover::canonical_rule_example_specs());
    specs.extend(circuit_sat::canonical_rule_example_specs());
    specs.extend(circuit_spinglass::canonical_rule_example_specs());
    specs.extend(decisionminimumdominatingset_minmaxmulticenter::canonical_rule_example_specs());
    specs
        .extend(decisionminimumdominatingset_minimumsummulticenter::canonical_rule_example_specs());
    specs.extend(decisionminimumvertexcover_hamiltoniancircuit::canonical_rule_example_specs());
    specs.extend(exactcoverby3sets_satisfiability::canonical_rule_example_specs());
    specs.extend(exactcoverby3sets_staffscheduling::canonical_rule_example_specs());
    specs.extend(staffscheduling_qubo::canonical_rule_example_specs());
    specs.extend(binaryconstraintsatisfaction_ksatisfiability_k2::canonical_rule_example_specs());
    specs.extend(binaryconstraintsatisfaction_ksatisfiability_k3::canonical_rule_example_specs());
    specs.extend(binaryconstraintsatisfaction_satisfiability::canonical_rule_example_specs());
    specs.extend(booleancardinalityconstraints_satisfiability::canonical_rule_example_specs());
    specs.extend(boundedplanning_satisfiability::canonical_rule_example_specs());
    specs.extend(circuitinequivalence_ksatisfiability::canonical_rule_example_specs());
    specs.extend(minesweeperconsistency_satisfiability::canonical_rule_example_specs());
    specs.extend(closestvectorproblem_qubo::canonical_rule_example_specs());
    specs.extend(dominatinginducedmatching_satisfiability::canonical_rule_example_specs());
    specs.extend(efficientdominatingset_satisfiability::canonical_rule_example_specs());
    specs.extend(threeedgecoloring_ksatisfiability::canonical_rule_example_specs());
    specs.extend(generalizedexactcover_satisfiability::canonical_rule_example_specs());
    specs.extend(renamablehorn_ksatisfiability::canonical_rule_example_specs());
    specs.extend(coloring_qubo::canonical_rule_example_specs());
    specs.extend(sequencingtominimizeweightedcompletiontime_qubo::canonical_rule_example_specs());
    specs.extend(schedulingwithindividualdeadlines_qubo::canonical_rule_example_specs());
    specs.extend(precedenceconstrainedscheduling_qubo::canonical_rule_example_specs());
    specs.extend(cyclicordering_qubo::canonical_rule_example_specs());
    specs.extend(groupingbyswapping_qubo::canonical_rule_example_specs());
    specs.extend(partition_qubo::canonical_rule_example_specs());
    specs.extend(subsetsum_qubo::canonical_rule_example_specs());
    specs.extend(exactcoverby3sets_qubo::canonical_rule_example_specs());
    specs.extend(threepartition_qubo::canonical_rule_example_specs());
    specs.extend(threedimensionalmatching_qubo::canonical_rule_example_specs());
    specs.extend(minimumfeedbackarcset_qubo::canonical_rule_example_specs());
    specs.extend(stackercrane_qubo::canonical_rule_example_specs());
    specs.extend(shortestcommonsuperstring_qubo::canonical_rule_example_specs());
    specs.extend(maximumlikelihoodranking_qubo::canonical_rule_example_specs());
    specs.extend(minimumtardinesssequencingweighted_qubo::canonical_rule_example_specs());
    specs.extend(sequencingwithreleasetimesanddeadlines_qubo::canonical_rule_example_specs());
    specs.extend(dynamicstorageallocation_qubo::canonical_rule_example_specs());
    specs.extend(minimumtardinesssequencing_qubo::canonical_rule_example_specs());
    specs.extend(quadraticassignment_qubo::canonical_rule_example_specs());
    specs.extend(sumofsquarespartition_qubo::canonical_rule_example_specs());
    specs.extend(optimallineararrangement_qubo::canonical_rule_example_specs());
    specs.extend(sequencingwithinintervals_qubo::canonical_rule_example_specs());
    specs.extend(timetabledesign_qubo::canonical_rule_example_specs());

    specs.extend(exactcoverby3sets_algebraicequationsovergf2::canonical_rule_example_specs());
    specs.extend(exactcoverby3sets_boundeddiameterspanningtree::canonical_rule_example_specs());
    specs.extend(exactcoverby3sets_minimumfaultdetectiontestset::canonical_rule_example_specs());
    specs.extend(exactcoverby3sets_minimumaxiomset::canonical_rule_example_specs());
    specs.extend(exactcoverby3sets_subsetproduct::canonical_rule_example_specs());
    specs.extend(factoring_circuit::canonical_rule_example_specs());
    specs.extend(hamiltoniancircuit_biconnectivityaugmentation::canonical_rule_example_specs());
    specs.extend(hamiltoniancircuit_bottlenecktravelingsalesman::canonical_rule_example_specs());
    specs.extend(hamiltoniancircuit_hamiltonianpath::canonical_rule_example_specs());
    specs.extend(hamiltoniancircuit_ilp::canonical_rule_example_specs());
    specs.extend(hamiltoniancircuit_longestcircuit::canonical_rule_example_specs());
    specs.extend(hamiltoniancircuit_quadraticassignment::canonical_rule_example_specs());
    specs.extend(hamiltoniancircuit_ruralpostman::canonical_rule_example_specs());
    specs.extend(hamiltoniancircuit_stackercrane::canonical_rule_example_specs());
    specs.extend(hamiltoniancircuit_strongconnectivityaugmentation::canonical_rule_example_specs());
    specs.extend(hamiltoniancircuit_travelingsalesman::canonical_rule_example_specs());
    specs.extend(hamiltonianpath_degreeconstrainedspanningtree::canonical_rule_example_specs());
    specs.extend(graphpartitioning_maxcut::canonical_rule_example_specs());
    specs.extend(graphpartitioning_qubo::canonical_rule_example_specs());
    specs.extend(hamiltonianpathbetweentwovertices_longestpath::canonical_rule_example_specs());
    specs.extend(hamiltonianpath_isomorphicspanningtree::canonical_rule_example_specs());
    specs.extend(integerknapsack_ilp::canonical_rule_example_specs());
    specs.extend(kclique_balancedcompletebipartitesubgraph::canonical_rule_example_specs());
    specs.extend(kclique_conjunctivebooleanquery::canonical_rule_example_specs());
    specs.extend(kclique_subgraphisomorphism::canonical_rule_example_specs());
    specs.extend(kcoloring_bicliquecover::canonical_rule_example_specs());
    specs.extend(kcoloring_clustering::canonical_rule_example_specs());
    specs.extend(kcoloring_ksatisfiability_k2::canonical_rule_example_specs());
    specs.extend(kcoloring_ksatisfiability_k3::canonical_rule_example_specs());
    specs.extend(kcoloring_partitionintocliques::canonical_rule_example_specs());
    specs.extend(kcoloring_twodimensionalconsecutivesets::canonical_rule_example_specs());
    specs.extend(knapsack_qubo::canonical_rule_example_specs());
    specs.extend(longestcommonsubsequence_maximumindependentset::canonical_rule_example_specs());
    specs.extend(kernel_satisfiability::canonical_rule_example_specs());
    specs.extend(ksatisfiability_cyclicordering::canonical_rule_example_specs());
    specs.extend(ksatisfiability_acyclicpartition::canonical_rule_example_specs());
    specs.extend(ksatisfiability_bicliquecover::canonical_rule_example_specs());
    specs.extend(ksatisfiability_decisionminimumvertexcover::canonical_rule_example_specs());
    specs.extend(ksatisfiability_directedtwocommodityintegralflow::canonical_rule_example_specs());
    specs.extend(ksatisfiability_feasibleregisterassignment::canonical_rule_example_specs());
    specs.extend(ksatisfiability_kclique::canonical_rule_example_specs());
    specs.extend(ksatisfiability_kernel::canonical_rule_example_specs());
    specs.extend(ksatisfiability_monochromatictriangle::canonical_rule_example_specs());
    specs.extend(ksatisfiability_oneinthreesatisfiability::canonical_rule_example_specs());
    specs.extend(ksatisfiability_preemptivescheduling::canonical_rule_example_specs());
    specs.extend(ksatisfiability_quadraticcongruences::canonical_rule_example_specs());
    specs.extend(ksatisfiability_quadraticdiophantineequations::canonical_rule_example_specs());
    specs.extend(ksatisfiability_qubo::canonical_rule_example_specs());
    specs.extend(ksatisfiability_registersufficiency::canonical_rule_example_specs());
    specs.extend(ksatisfiability_simultaneousincongruences::canonical_rule_example_specs());
    specs.extend(ksatisfiability_subsetsum::canonical_rule_example_specs());
    specs.extend(ksatisfiability_timetabledesign::canonical_rule_example_specs());
    specs.extend(maximum2satisfiability_maxcut::canonical_rule_example_specs());
    specs.extend(maximumclique_maximumindependentset::canonical_rule_example_specs());
    specs.extend(decisionmaximumindependentset_integralflowbundles::canonical_rule_example_specs());
    specs.extend(maximumindependentset_maximumclique::canonical_rule_example_specs());
    specs.extend(maximumindependentset_maximumsetpacking::canonical_rule_example_specs());
    specs.extend(maximummatching_maximumsetpacking::canonical_rule_example_specs());
    specs.extend(maximumsetpacking_qubo::canonical_rule_example_specs());
    specs.extend(minimumcostmaximumflow_minimumcostcirculation::canonical_rule_example_specs());
    specs.extend(
        minimumcoveringbycliques_minimumintersectiongraphbasis::canonical_rule_example_specs(),
    );
    specs.extend(minimumdiscreteplanarinversekinematics_qubo::canonical_rule_example_specs());
    specs.extend(minimummultiwaycut_qubo::canonical_rule_example_specs());
    specs.extend(paintshop_qubo::canonical_rule_example_specs());
    specs.extend(prizecollectingsteinerforest_steinertree::canonical_rule_example_specs());
    specs.extend(partition_cosineproductintegration::canonical_rule_example_specs());
    specs.extend(partition_integralflowwithmultipliers::canonical_rule_example_specs());
    specs.extend(partition_knapsack::canonical_rule_example_specs());
    specs.extend(partition_openshopscheduling::canonical_rule_example_specs());
    specs.extend(partition_productionplanning::canonical_rule_example_specs());
    specs.extend(partition_sequencingtominimizetardytaskweight::canonical_rule_example_specs());
    specs.extend(
        partitionintopathsoflength2_boundedcomponentspanningforest::canonical_rule_example_specs(),
    );
    specs.extend(partition_multiprocessorscheduling::canonical_rule_example_specs());
    specs.extend(partitionintocliques_minimumcoveringbycliques::canonical_rule_example_specs());
    specs.extend(partition_subsetsum::canonical_rule_example_specs());
    specs.extend(partition_sumofsquarespartition::canonical_rule_example_specs());
    specs.extend(rootedtreearrangement_rootedtreestorageassignment::canonical_rule_example_specs());
    specs.extend(naesatisfiability_maxcut::canonical_rule_example_specs());
    specs.extend(naesatisfiability_partitionintoperfectmatchings::canonical_rule_example_specs());
    specs.extend(naesatisfiability_satisfiability::canonical_rule_example_specs());
    specs.extend(satisfiability_maximum2satisfiability::canonical_rule_example_specs());
    specs.extend(ensemblecomputation_ilp::canonical_rule_example_specs());
    specs.extend(exactcoverby3sets_maximumsetpacking::canonical_rule_example_specs());
    specs.extend(maxcut_minimumcutintoboundedsets::canonical_rule_example_specs());
    specs.extend(maxcut_minimummatrixcover::canonical_rule_example_specs());
    specs.extend(partition_binpacking::canonical_rule_example_specs());
    specs.extend(threedimensionalmatching_minimumweightdecoding::canonical_rule_example_specs());
    specs.extend(threedimensionalmatching_threepartition::canonical_rule_example_specs());
    specs.extend(threepartition_resourceconstrainedscheduling::canonical_rule_example_specs());
    specs.extend(
        threepartition_sequencingwithreleasetimesanddeadlines::canonical_rule_example_specs(),
    );
    specs.extend(minimumvertexcover_comparativecontainment::canonical_rule_example_specs());
    specs.extend(minimumvertexcover_ensemblecomputation::canonical_rule_example_specs());
    specs.extend(
        minimumfeedbackvertexset_minimumcodegenerationunlimitedregisters::canonical_rule_example_specs(),
    );
    specs.extend(minimumvertexcover_longestcommonsubsequence::canonical_rule_example_specs());
    specs.extend(minimumvertexcover_maximumindependentset::canonical_rule_example_specs());
    specs.extend(minimummaximalmatching_maximumachromaticnumber::canonical_rule_example_specs());
    specs.extend(minimummaximalmatching_minimummatrixdomination::canonical_rule_example_specs());
    specs.extend(minimumvertexcover_minimumfeedbackarcset::canonical_rule_example_specs());
    specs.extend(minimumvertexcover_minimumfeedbackvertexset::canonical_rule_example_specs());
    specs.extend(minimumvertexcover_minimumhittingset::canonical_rule_example_specs());
    specs.extend(minimumvertexcover_minimumsetcovering::canonical_rule_example_specs());
    specs.extend(minimumvertexcover_minimumweightandorgraph::canonical_rule_example_specs());
    specs.extend(naesatisfiability_setsplitting::canonical_rule_example_specs());
    specs.extend(monochromatictriangle_ksatisfiability::canonical_rule_example_specs());
    specs.extend(nontautology_satisfiability::canonical_rule_example_specs());
    specs.extend(oneinthreesatisfiability_ksatisfiability::canonical_rule_example_specs());
    specs.extend(
        numerical3dimensionalmatching_numericalmatchingwithtargetsums::canonical_rule_example_specs(
        ),
    );
    specs.extend(
        optimallineararrangement_consecutiveonesmatrixaugmentation::canonical_rule_example_specs(),
    );
    specs.extend(
        optimallineararrangement_sequencingtominimizeweightedcompletiontime::canonical_rule_example_specs(),
    );
    specs.extend(setsplitting_betweenness::canonical_rule_example_specs());
    specs.extend(setsplitting_naesatisfiability::canonical_rule_example_specs());
    specs.extend(satisfiability_integralflowhomologousarcs::canonical_rule_example_specs());
    specs.extend(satisfiability_naesatisfiability::canonical_rule_example_specs());
    specs.extend(sat_circuitsat::canonical_rule_example_specs());
    specs.extend(sat_coloring::canonical_rule_example_specs());
    specs.extend(sat_ksat::canonical_rule_example_specs());
    specs.extend(sat_maximumindependentset::canonical_rule_example_specs());
    specs.extend(sat_minimumdominatingset::canonical_rule_example_specs());
    specs.extend(satisfiability_nontautology::canonical_rule_example_specs());
    specs.extend(spinglass_maxcut::canonical_rule_example_specs());
    specs.extend(spinglass_qubo::canonical_rule_example_specs());
    specs.extend(subsetsum_closestvectorproblem::canonical_rule_example_specs());
    specs.extend(subsetsum_integerexpressionmembership::canonical_rule_example_specs());
    specs.extend(subsetsum_partition::canonical_rule_example_specs());
    specs.extend(travelingsalesman_qubo::canonical_rule_example_specs());
    specs.extend(
        crate::models::algebraic::closest_vector_problem::decision_canonical_rule_example_specs(),
    );
    specs.extend(
        crate::models::algebraic::quadratic_assignment::decision_canonical_rule_example_specs(),
    );
    specs.extend(crate::models::algebraic::qubo::decision_canonical_rule_example_specs());
    specs.extend(decisionilp_sat::canonical_rule_example_specs());
    specs.extend(
        crate::models::formula::maximum_2_satisfiability::decision_canonical_rule_example_specs(),
    );
    specs.extend(crate::models::graph::longest_circuit::decision_canonical_rule_example_specs());
    specs.extend(crate::models::graph::longest_path::decision_canonical_rule_example_specs());
    specs.extend(crate::models::graph::max_cut::decision_canonical_rule_example_specs());
    specs
        .extend(crate::models::graph::min_max_multicenter::decision_canonical_rule_example_specs());
    specs.extend(
        crate::models::graph::minimum_covering_by_cliques::decision_canonical_rule_example_specs(),
    );
    specs.extend(
        crate::models::graph::minimum_sum_multicenter::decision_canonical_rule_example_specs(),
    );
    specs.extend(crate::models::graph::rural_postman::decision_canonical_rule_example_specs());
    specs.extend(crate::models::graph::spin_glass::decision_canonical_rule_example_specs());
    specs
        .extend(crate::models::misc::open_shop_scheduling::decision_canonical_rule_example_specs());
    specs.extend(crate::models::misc::sequencing_to_minimize_tardy_task_weight::decision_canonical_rule_example_specs());
    specs.extend(crate::models::misc::stacker_crane::decision_canonical_rule_example_specs());
    specs.extend(
        crate::models::graph::minimum_vertex_cover::decision_canonical_rule_example_specs(),
    );
    specs.extend(
        crate::models::graph::maximum_independent_set::decision_canonical_rule_example_specs(),
    );
    specs.extend(
        crate::models::graph::minimum_dominating_set::decision_canonical_rule_example_specs(),
    );
    specs.extend(
        crate::models::graph::optimal_linear_arrangement::decision_canonical_rule_example_specs(),
    );
    {
        specs.extend(acyclicpartition_ilp::canonical_rule_example_specs());
        specs.extend(balancedcompletebipartitesubgraph_ilp::canonical_rule_example_specs());
        specs.extend(biconnectivityaugmentation_ilp::canonical_rule_example_specs());
        specs.extend(binpacking_ilp::canonical_rule_example_specs());
        specs.extend(bmf_ilp::canonical_rule_example_specs());
        specs.extend(bottlenecktravelingsalesman_ilp::canonical_rule_example_specs());
        specs.extend(boundedcomponentspanningforest_ilp::canonical_rule_example_specs());
        specs.extend(capacityassignment_ilp::canonical_rule_example_specs());
        specs.extend(circuit_ilp::canonical_rule_example_specs());
        specs.extend(closeststring_ilp::canonical_rule_example_specs());
        specs.extend(closestsubstring_ilp::canonical_rule_example_specs());
        specs.extend(clustering_ilp::canonical_rule_example_specs());
        specs.extend(coloring_ilp::canonical_rule_example_specs());
        specs.extend(consecutiveblockminimization_ilp::canonical_rule_example_specs());
        specs.extend(consecutiveonesmatrixaugmentation_ilp::canonical_rule_example_specs());
        specs.extend(consecutiveonessubmatrix_ilp::canonical_rule_example_specs());
        specs.extend(consistencyofdatabasefrequencytables_ilp::canonical_rule_example_specs());
        specs.extend(directedhamiltonianpath_ilp::canonical_rule_example_specs());
        specs.extend(directedtwocommodityintegralflow_ilp::canonical_rule_example_specs());
        specs.extend(disjointconnectingpaths_ilp::canonical_rule_example_specs());
        specs.extend(eulerianpath_ilp::canonical_rule_example_specs());
        specs.extend(exactcoverby3sets_ilp::canonical_rule_example_specs());
        specs.extend(expectedretrievalcost_ilp::canonical_rule_example_specs());
        specs.extend(feasibleregisterassignment_ilp::canonical_rule_example_specs());
        specs.extend(factoring_ilp::canonical_rule_example_specs());
        specs.extend(flowshopscheduling_ilp::canonical_rule_example_specs());
        specs.extend(graphpartitioning_ilp::canonical_rule_example_specs());
        specs.extend(hamiltonianpath_ilp::canonical_rule_example_specs());
        specs.extend(highlyconnecteddeletion_ilp::canonical_rule_example_specs());
        specs.extend(ilp_qubo::canonical_rule_example_specs());
        specs.extend(integralflowbundles_ilp::canonical_rule_example_specs());
        specs.extend(integralflowhomologousarcs_ilp::canonical_rule_example_specs());
        specs.extend(integralflowwithmultipliers_ilp::canonical_rule_example_specs());
        specs.extend(isomorphicspanningtree_ilp::canonical_rule_example_specs());
        specs.extend(kclique_ilp::canonical_rule_example_specs());
        specs.extend(knapsack_ilp::canonical_rule_example_specs());
        specs.extend(maximumlikelihoodranking_ilp::canonical_rule_example_specs());
        specs.extend(lengthboundeddisjointpaths_ilp::canonical_rule_example_specs());
        specs.extend(longestcircuit_ilp::canonical_rule_example_specs());
        specs.extend(longestcommonsubsequence_ilp::canonical_rule_example_specs());
        specs.extend(longestpath_ilp::canonical_rule_example_specs());
        specs.extend(maximalis_ilp::canonical_rule_example_specs());
        specs.extend(maximum2satisfiability_ilp::canonical_rule_example_specs());
        specs.extend(maximumclique_ilp::canonical_rule_example_specs());
        specs.extend(maximumcokplex_ilp::canonical_rule_example_specs());
        specs.extend(maximumcommonedgesubgraph_ilp::canonical_rule_example_specs());
        specs.extend(maximumcontactmapoverlap_ilp::canonical_rule_example_specs());
        specs.extend(maximumdomaticnumber_ilp::canonical_rule_example_specs());
        specs.extend(maximumedgeweightedkclique_ilp::canonical_rule_example_specs());
        specs.extend(maximumleafspanningtree_ilp::canonical_rule_example_specs());
        specs.extend(maximummatching_ilp::canonical_rule_example_specs());
        specs.extend(maximumsetpacking_ilp::canonical_rule_example_specs());
        specs.extend(minimumcutintoboundedsets_ilp::canonical_rule_example_specs());
        specs.extend(minimumdominatingset_ilp::canonical_rule_example_specs());
        specs.extend(minimummetricdimension_ilp::canonical_rule_example_specs());
        specs.extend(minimummatrixcover_ilp::canonical_rule_example_specs());
        specs.extend(minimummaximalmatching_ilp::canonical_rule_example_specs());
        specs.extend(minimumcapacitatedspanningtree_ilp::canonical_rule_example_specs());
        specs.extend(minimumcoveringbycliques_ilp::canonical_rule_example_specs());
        specs.extend(minimumedgecostflow_ilp::canonical_rule_example_specs());
        specs.extend(minimumexternalmacrodatacompression_ilp::canonical_rule_example_specs());
        specs.extend(minimumfaultdetectiontestset_ilp::canonical_rule_example_specs());
        specs.extend(minimuminternalmacrodatacompression_ilp::canonical_rule_example_specs());
        specs.extend(minimumfeedbackarcset_ilp::canonical_rule_example_specs());
        specs.extend(minimumfeedbackvertexset_ilp::canonical_rule_example_specs());
        specs.extend(minimumgraphbandwidth_ilp::canonical_rule_example_specs());
        specs.extend(minimumhittingset_ilp::canonical_rule_example_specs());
        specs.extend(minimummultiwaycut_ilp::canonical_rule_example_specs());
        specs.extend(minimumsetcovering_ilp::canonical_rule_example_specs());
        specs.extend(minimumweightdecoding_ilp::canonical_rule_example_specs());
        specs.extend(minimumtardinesssequencing_ilp::canonical_rule_example_specs());
        specs.extend(minimumsummulticenter_ilp::canonical_rule_example_specs());
        specs.extend(minmaxmulticenter_ilp::canonical_rule_example_specs());
        specs.extend(mixedchinesepostman_ilp::canonical_rule_example_specs());
        specs.extend(monochromatictriangle_ilp::canonical_rule_example_specs());
        specs.extend(multiplecopyfileallocation_ilp::canonical_rule_example_specs());
        specs.extend(multiplechoicebranching_ilp::canonical_rule_example_specs());
        specs.extend(multiprocessorscheduling_ilp::canonical_rule_example_specs());
        specs.extend(naesatisfiability_ilp::canonical_rule_example_specs());
        specs.extend(oneinthreesatisfiability_ilp::canonical_rule_example_specs());
        specs.extend(productionplanning_ilp::canonical_rule_example_specs());
        specs.extend(threepartition_ilp::canonical_rule_example_specs());
        specs.extend(kernel_ilp::canonical_rule_example_specs());
        specs.extend(numericalmatchingwithtargetsums_ilp::canonical_rule_example_specs());
        specs.extend(openshopscheduling_ilp::canonical_rule_example_specs());
        specs.extend(optimumcommunicationspanningtree_ilp::canonical_rule_example_specs());
        specs.extend(optimallineararrangement_ilp::canonical_rule_example_specs());
        specs.extend(paintshop_ilp::canonical_rule_example_specs());
        specs.extend(partiallyorderedknapsack_ilp::canonical_rule_example_specs());
        specs.extend(partitionintocliques_ilp::canonical_rule_example_specs());
        specs.extend(partitionintopathsoflength2_ilp::canonical_rule_example_specs());
        specs.extend(partitionintotriangles_ilp::canonical_rule_example_specs());
        specs.extend(pathconstrainednetworkflow_ilp::canonical_rule_example_specs());
        specs.extend(precedenceconstrainedscheduling_ilp::canonical_rule_example_specs());
        specs.extend(preemptivescheduling_ilp::canonical_rule_example_specs());
        specs.extend(quadraticassignment_ilp::canonical_rule_example_specs());
        specs.extend(qubo_ilp::canonical_rule_example_specs());
        specs.extend(rectilinearpicturecompression_ilp::canonical_rule_example_specs());
        specs.extend(registersufficiency_ilp::canonical_rule_example_specs());
        specs.extend(resourceconstrainedscheduling_ilp::canonical_rule_example_specs());
        specs.extend(rootedtreestorageassignment_ilp::canonical_rule_example_specs());
        specs.extend(ruralpostman_ilp::canonical_rule_example_specs());
        specs
            .extend(schedulingtominimizeweightedcompletiontime_ilp::canonical_rule_example_specs());
        specs.extend(schedulingwithindividualdeadlines_ilp::canonical_rule_example_specs());
        specs.extend(sequencingtominimizemaximumcumulativecost_ilp::canonical_rule_example_specs());
        specs.extend(sequencingtominimizetardytaskweight_ilp::canonical_rule_example_specs());
        specs.extend(sequencingwithdeadlinesandsetuptimes_ilp::canonical_rule_example_specs());
        specs
            .extend(sequencingtominimizeweightedcompletiontime_ilp::canonical_rule_example_specs());
        specs.extend(sequencingtominimizeweightedtardiness_ilp::canonical_rule_example_specs());
        specs.extend(sequencingwithinintervals_ilp::canonical_rule_example_specs());
        specs.extend(sequencingwithreleasetimesanddeadlines_ilp::canonical_rule_example_specs());
        specs.extend(shortestcommonsupersequence_ilp::canonical_rule_example_specs());
        specs.extend(setsplitting_ilp::canonical_rule_example_specs());
        specs.extend(shortestweightconstrainedpath_ilp::canonical_rule_example_specs());
        specs.extend(sparsematrixcompression_ilp::canonical_rule_example_specs());
        specs.extend(stackercrane_ilp::canonical_rule_example_specs());
        specs.extend(steinertree_ilp::canonical_rule_example_specs());
        specs.extend(stringtostringcorrection_ilp::canonical_rule_example_specs());
        specs.extend(strongconnectivityaugmentation_ilp::canonical_rule_example_specs());
        specs.extend(subgraphisomorphism_ilp::canonical_rule_example_specs());
        specs.extend(sumofsquarespartition_ilp::canonical_rule_example_specs());
        specs.extend(timetabledesign_ilp::canonical_rule_example_specs());
        specs.extend(threedimensionalmatching_ilp::canonical_rule_example_specs());
        specs.extend(travelingsalesman_ilp::canonical_rule_example_specs());
        specs.extend(undirectedflowlowerbounds_ilp::canonical_rule_example_specs());
        specs.extend(undirectedtwocommodityintegralflow_ilp::canonical_rule_example_specs());
    }
    specs
}

/// Generates an explicit same-model variant `ReduceTo` implementation.
///
/// Variant reductions convert a problem from one variant to another (e.g.,
/// `MIS<KingsSubgraph, i64>` -> `MIS<UnitDiskGraph, i64>`). The solution
/// mapping is identity -- vertex/element indices are preserved.
///
/// The problem name is specified once, followed by `<SourceParams> => <TargetParams>`.
/// This works with any number of type parameters.
///
/// # Example
///
/// ```text
/// impl_variant_reduction!(
///     MaximumIndependentSet,
///     <KingsSubgraph, i64> => <UnitDiskGraph, i64>,
///     fields: [num_vertices, num_edges],
///     |src| MaximumIndependentSet::new(
///         SimpleGraph::new(src.num_vertices(), Graph::edges(src.graph())),
///         src.weights())
/// );
/// ```
#[macro_export]
macro_rules! impl_variant_reduction {
    ($problem:ident,
     < $($src_param:ty),+ > => < $($dst_param:ty),+ >,
     fields: [$($field:ident),+],
     |$src:ident| $body:expr) => {
        #[$crate::reduction(
            transform = exact {
                $($field = $field),+
            }
        )]
        impl $crate::rules::ReduceTo<$problem<$($dst_param),+>>
            for $problem<$($src_param),+>
        {
            type Result = $crate::rules::VariantReductionResult<
                $problem<$($src_param),+>,
                $problem<$($dst_param),+>,
            >;
            fn reduce_to(&self) -> Result<Self::Result, $crate::rules::ReductionError> {
                let $src = self;
                Ok($crate::rules::VariantReductionResult::new($body))
            }
        }
    };
}

#[cfg(test)]
#[path = "../unit_tests/rules/direct_qubo.rs"]
mod direct_qubo_tests;

pub(crate) mod maximumlikelihoodranking_qubo;
pub(crate) mod minimumtardinesssequencing_qubo;
pub(crate) mod optimallineararrangement_qubo;
pub(crate) mod quadraticassignment_qubo;
mod qubo_helpers;
pub(crate) mod sequencingtominimizeweightedcompletiontime_qubo;
pub(crate) mod sequencingwithinintervals_qubo;
pub(crate) mod sumofsquarespartition_qubo;
pub(crate) mod timetabledesign_qubo;

#[cfg(test)]
#[path = "../unit_tests/rules/direct_qubo_followups.rs"]
mod direct_qubo_followup_tests;

pub(crate) mod cyclicordering_qubo;
pub(crate) mod exactcoverby3sets_qubo;
pub(crate) mod groupingbyswapping_qubo;
pub(crate) mod minimumfeedbackarcset_qubo;
pub(crate) mod partition_qubo;
pub(crate) mod precedenceconstrainedscheduling_qubo;
pub(crate) mod schedulingwithindividualdeadlines_qubo;
pub(crate) mod shortestcommonsuperstring_qubo;
pub(crate) mod stackercrane_qubo;
pub(crate) mod subsetsum_qubo;
pub(crate) mod threedimensionalmatching_qubo;
pub(crate) mod threepartition_qubo;
mod unit_schedule_qubo;

#[cfg(test)]
#[path = "../unit_tests/rules/direct_qubo_conditional.rs"]
mod direct_qubo_conditional_tests;

#[cfg(test)]
#[path = "../unit_tests/rules/staffscheduling_qubo.rs"]
mod staffscheduling_qubo_tests;

pub(crate) mod staffscheduling_qubo;

pub(crate) mod dynamicstorageallocation_qubo;
pub(crate) mod minimumtardinesssequencingweighted_qubo;
pub(crate) mod sequencingwithreleasetimesanddeadlines_qubo;
mod start_time_qubo;
