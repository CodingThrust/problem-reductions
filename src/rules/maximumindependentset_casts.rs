//! Variant reductions for MaximumIndependentSet.
//!
//! Each rule converts one registered graph or weight representation.

use crate::impl_variant_reduction;
use crate::models::Decision;
use crate::models::graph::MaximumIndependentSet;
use crate::rules::{ReduceTo, ReductionResult, weight_casts::exact_float_weights};
use crate::topology::{Graph, KingsSubgraph, SimpleGraph, TriangularSubgraph, UnitDiskGraph};
use crate::types::One;

impl_variant_reduction!(
    MaximumIndependentSet,
    <KingsSubgraph, i64> => <UnitDiskGraph, i64>,
    fields: [num_vertices, num_edges],
    |src| MaximumIndependentSet::new(
        src.graph().try_to_unit_disk_graph().map_err(
            crate::rules::ReductionError::construction::<
                MaximumIndependentSet<KingsSubgraph, i64>,
                MaximumIndependentSet<UnitDiskGraph, i64>,
            >,
        )?,
        src.weights().to_vec())
);

impl_variant_reduction!(
    MaximumIndependentSet,
    <TriangularSubgraph, i64> => <UnitDiskGraph, i64>,
    fields: [num_vertices, num_edges],
    |src| MaximumIndependentSet::new(
        src.graph().try_to_unit_disk_graph().map_err(
            crate::rules::ReductionError::construction::<
                MaximumIndependentSet<TriangularSubgraph, i64>,
                MaximumIndependentSet<UnitDiskGraph, i64>,
            >,
        )?,
        src.weights().to_vec())
);

impl_variant_reduction!(
    MaximumIndependentSet,
    <UnitDiskGraph, i64> => <SimpleGraph, i64>,
    fields: [num_vertices, num_edges],
    |src| MaximumIndependentSet::new(
        SimpleGraph::new(src.num_vertices(), Graph::edges(src.graph())),
        src.weights().to_vec())
);

// Graph representation reductions with unit weights
impl_variant_reduction!(
    MaximumIndependentSet,
    <KingsSubgraph, One> => <UnitDiskGraph, One>,
    fields: [num_vertices, num_edges],
    |src| MaximumIndependentSet::new(
        src.graph().try_to_unit_disk_graph().map_err(
            crate::rules::ReductionError::construction::<
                MaximumIndependentSet<KingsSubgraph, One>,
                MaximumIndependentSet<UnitDiskGraph, One>,
            >,
        )?,
        src.weights().to_vec())
);

impl_variant_reduction!(
    MaximumIndependentSet,
    <UnitDiskGraph, One> => <SimpleGraph, One>,
    fields: [num_vertices, num_edges],
    |src| MaximumIndependentSet::new(
        SimpleGraph::new(src.num_vertices(), Graph::edges(src.graph())),
        src.weights().to_vec())
);

// Unit-to-integer weight reductions
impl_variant_reduction!(
    MaximumIndependentSet,
    <SimpleGraph, One> => <SimpleGraph, i64>,
    fields: [num_vertices, num_edges],
    |src| MaximumIndependentSet::new(
        src.graph().clone(), vec![1_i64; src.num_vertices()])
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{ReduceTo, ReductionError};
    use crate::types::MAX_EXACT_F64_INTEGER;

    #[test]
    fn kings_to_unit_disk_exposes_coordinate_conversion_error() {
        let source = MaximumIndependentSet::new(
            KingsSubgraph::new(vec![(MAX_EXACT_F64_INTEGER + 1, 0)]),
            vec![1_i64],
        );

        assert!(matches!(
            ReduceTo::<MaximumIndependentSet<UnitDiskGraph, i64>>::reduce_to(&source),
            Err(ReductionError::Construction { .. })
        ));
    }

    #[test]
    fn triangular_to_unit_disk_exposes_adjacency_conversion_error() {
        let source = MaximumIndependentSet::new(
            TriangularSubgraph::new(vec![(MAX_EXACT_F64_INTEGER, 0), (MAX_EXACT_F64_INTEGER, 1)]),
            vec![1_i64, 1_i64],
        );

        assert!(matches!(
            ReduceTo::<MaximumIndependentSet<UnitDiskGraph, i64>>::reduce_to(&source),
            Err(ReductionError::Construction { .. })
        ));
    }
}

impl_variant_reduction!(
    MaximumIndependentSet,
    <KingsSubgraph, One> => <KingsSubgraph, i64>,
    fields: [num_vertices, num_edges],
    |src| MaximumIndependentSet::new(
        src.graph().clone(), vec![1_i64; src.num_vertices()])
);

impl_variant_reduction!(
    MaximumIndependentSet,
    <TriangularSubgraph, One> => <TriangularSubgraph, i64>,
    fields: [num_vertices, num_edges],
    |src| MaximumIndependentSet::new(
        src.graph().clone(), vec![1_i64; src.num_vertices()])
);

impl_variant_reduction!(
    MaximumIndependentSet,
    <UnitDiskGraph, One> => <UnitDiskGraph, i64>,
    fields: [num_vertices, num_edges],
    |src| MaximumIndependentSet::new(
        src.graph().clone(), vec![1_i64; src.num_vertices()])
);

crate::register_aggregate_reduction!(
    crate::rules::VariantReductionResult<
        MaximumIndependentSet<KingsSubgraph, i64>,
        MaximumIndependentSet<UnitDiskGraph, i64>,
    >
);
crate::register_aggregate_reduction!(
    crate::rules::VariantReductionResult<
        MaximumIndependentSet<TriangularSubgraph, i64>,
        MaximumIndependentSet<UnitDiskGraph, i64>,
    >
);
crate::register_aggregate_reduction!(
    crate::rules::VariantReductionResult<
        MaximumIndependentSet<UnitDiskGraph, i64>,
        MaximumIndependentSet<SimpleGraph, i64>,
    >
);
crate::register_aggregate_reduction!(
    crate::rules::VariantReductionResult<
        MaximumIndependentSet<KingsSubgraph, One>,
        MaximumIndependentSet<UnitDiskGraph, One>,
    >
);
crate::register_aggregate_reduction!(
    crate::rules::VariantReductionResult<
        MaximumIndependentSet<UnitDiskGraph, One>,
        MaximumIndependentSet<SimpleGraph, One>,
    >
);
crate::register_aggregate_reduction!(
    crate::rules::VariantReductionResult<
        MaximumIndependentSet<SimpleGraph, One>,
        MaximumIndependentSet<SimpleGraph, i64>,
    >
);
crate::register_aggregate_reduction!(
    crate::rules::VariantReductionResult<
        MaximumIndependentSet<KingsSubgraph, One>,
        MaximumIndependentSet<KingsSubgraph, i64>,
    >
);
crate::register_aggregate_reduction!(
    crate::rules::VariantReductionResult<
        MaximumIndependentSet<TriangularSubgraph, One>,
        MaximumIndependentSet<TriangularSubgraph, i64>,
    >
);
crate::register_aggregate_reduction!(
    crate::rules::VariantReductionResult<
        MaximumIndependentSet<UnitDiskGraph, One>,
        MaximumIndependentSet<UnitDiskGraph, i64>,
    >
);

impl_variant_reduction!(
    Decision,
    <MaximumIndependentSet<SimpleGraph, One>> => <MaximumIndependentSet<SimpleGraph, i64>>,
    fields: [num_vertices, num_edges],
    |src| Decision::new(
        ReduceTo::<MaximumIndependentSet<SimpleGraph, i64>>::reduce_to(src.inner())?.target_problem().clone(),
        *src.bound())
);
type DecisionWeightCast = crate::rules::VariantReductionResult<
    Decision<MaximumIndependentSet<SimpleGraph, One>>,
    Decision<MaximumIndependentSet<SimpleGraph, i64>>,
>;
crate::register_aggregate_reduction!(DecisionWeightCast);

impl_variant_reduction!(
    MaximumIndependentSet,
    <SimpleGraph, i64> => <SimpleGraph, f64>,
    fields: [num_vertices, num_edges],
    |src| MaximumIndependentSet::new(
        src.graph().clone(),
        exact_float_weights::<MaximumIndependentSet<SimpleGraph, i64>, MaximumIndependentSet<SimpleGraph, f64>>(src.weights())?,
    )
);
