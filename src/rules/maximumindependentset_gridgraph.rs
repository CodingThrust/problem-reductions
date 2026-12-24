//! Reduction from unweighted MaximumIndependentSet on SimpleGraph to KingsSubgraph
//! using the King's Subgraph (KSG) unit disk mapping.
//!
//! Maps an arbitrary graph's MIS problem to an equivalent MIS on a grid graph.
//! The vertex order decides only the size of the grid. `reduce_to()` uses the default
//! path decomposition; [`ReductionISSimpleOneToGridOne::with_order`] accepts any order.

use crate::models::graph::MaximumIndependentSet;
use crate::reduction;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::rules::unitdiskmapping::ksg;
use crate::rules::unitdiskmapping::pathdecomposition::{
    PathDecompositionMethod, pathwidth, vertex_order_from_layout,
};
use crate::topology::{Graph, KingsSubgraph, SimpleGraph};
use crate::types::{Max, One};

/// Result of reducing MIS<SimpleGraph, One> to MIS<KingsSubgraph, One>.
#[derive(Debug, Clone)]
pub struct ReductionISSimpleOneToGridOne {
    target: MaximumIndependentSet<KingsSubgraph, One>,
    /// Absent for the empty graph, which has no copy lines to lay out.
    mapping_result: Option<ksg::MappingResult<ksg::KsgTapeEntry>>,
}

impl ReductionISSimpleOneToGridOne {
    /// Reduce with the given vertex order.
    ///
    /// Every order gives a correct reduction. A vertex is live from
    /// its own step until the step of its last neighbor. If at most `h` vertices are live
    /// at once, a graph with `n > 0` vertices maps to at most `(4h + 6)(4n + 2)` grid
    /// vertices.
    ///
    /// # Errors
    ///
    /// Returns [`ReductionError`](crate::rules::ReductionError) unless `vertex_order`
    /// contains every vertex exactly once.
    pub fn with_order(
        source: &MaximumIndependentSet<SimpleGraph, One>,
        vertex_order: &[usize],
    ) -> Result<Self, crate::rules::ReductionError> {
        let n = source.graph().num_vertices();
        let mapping_result = if n == 0 && vertex_order.is_empty() {
            None
        } else {
            let edges = source.graph().edges();
            Some(
                ksg::map_unweighted_with_order(n, &edges, vertex_order).map_err(|error| {
                    error.for_reduction::<
                        MaximumIndependentSet<SimpleGraph, One>,
                        MaximumIndependentSet<KingsSubgraph, One>,
                    >()
                })?,
            )
        };
        let grid = mapping_result.as_ref().map_or_else(
            || KingsSubgraph::new(Vec::new()),
            ksg::MappingResult::to_kings_subgraph,
        );
        let weights = vec![One; grid.num_vertices()];
        Ok(Self {
            target: MaximumIndependentSet::new(grid, weights),
            mapping_result,
        })
    }
}

impl ReductionResult for ReductionISSimpleOneToGridOne {
    type Source = MaximumIndependentSet<SimpleGraph, One>;
    type Target = MaximumIndependentSet<KingsSubgraph, One>;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_solution(self.target_problem(), target_solution)?;

        let Some(mapping_result) = &self.mapping_result else {
            return Ok(Vec::new());
        };
        let encoded = crate::config::bits_to_config(target_solution);
        let mapped = mapping_result.map_config_back(&encoded)?;
        Ok(crate::config::config_to_bits(&mapped))
    }
}

#[crate::aggregate_reduction]
impl crate::rules::AggregateReductionResult for ReductionISSimpleOneToGridOne {
    type Source = MaximumIndependentSet<SimpleGraph, One>;
    type Target = MaximumIndependentSet<KingsSubgraph, One>;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    /// The grid optimum exceeds the source optimum by the fixed mapping overhead.
    fn extract_value(&self, target_value: Max<i64>) -> Max<i64> {
        let overhead = self
            .mapping_result
            .as_ref()
            .map_or(0, |mapping| mapping.mis_overhead);
        Max(target_value.0.map(|value| value - overhead))
    }
}

// At order position i, vertical slot span is <=i and horizontal span
// <=n-1-i. With spacing four, copy lines contain <=4n(n-1)+n cells.
// Only disconnected crossing gadgets increase counts: +2 vertices and
// +10 internal edges, consuming one doubled cell each. There are at most
// n(n-1)/2 doubled cells; all gadget boundary nodes are retained source
// nodes, so no outside edges are added. Other gadgets only decrease counts.
// Copy-line edges total <=4n(n-1)+5(n-1) (five extra corner contacts),
// with at most four extra contacts per pair of crossing lines. Thus final
// V<=5n^2-4n and E<=11n(n-1)+5(n-1)<=11n^2. Positive-coefficient
// relaxations preserve monotonic composition; n=0 maps to the empty graph. The
// argument uses no property of the vertex order.
#[reduction(
    transform = upper_bound {
        num_vertices = "5 * num_vertices^2",
        num_edges = "11 * num_vertices^2",
    }
)]
impl ReduceTo<MaximumIndependentSet<KingsSubgraph, One>>
    for MaximumIndependentSet<SimpleGraph, One>
{
    type Result = ReductionISSimpleOneToGridOne;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let layout = pathwidth(
            self.graph().num_vertices(),
            &self.graph().edges(),
            PathDecompositionMethod::Auto,
        );
        ReductionISSimpleOneToGridOne::with_order(self, &vertex_order_from_layout(&layout))
    }
}

#[cfg(test)]
#[path = "../unit_tests/rules/maximumindependentset_gridgraph.rs"]
mod tests;
