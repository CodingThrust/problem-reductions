use super::*;
use crate::rules::test_helpers::assert_certificates_decode_to_source_solutions as check;

fn coloring(n: usize, edges: &[(usize, usize)], k: usize) -> KColoring<KN, SimpleGraph> {
    KColoring::with_k(SimpleGraph::new(n, edges.to_vec()), k)
}

#[test]
fn test_kcoloring_to_maximumindependentset_closed_loop() {
    let k4 = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
    assert!(check(&coloring(4, &k4, 4)));
    assert!(!check(&coloring(4, &k4, 3)));
    assert!(!check(&coloring(4, &[(0, 1), (1, 2), (0, 2)], 2)));
    // More colors than vertices.
    assert!(check(&coloring(3, &[(0, 1), (1, 2), (0, 2)], 5)));
    assert!(check(&coloring(1, &[], 4)));
    // Isolated vertices, one color, and no colors.
    assert!(check(&coloring(3, &[], 1)));
    assert!(!check(&coloring(3, &[(0, 2)], 1)));
    assert!(!check(&coloring(2, &[], 0)));
    assert!(check(&coloring(0, &[], 0)));
    assert!(check(&coloring(0, &[], 3)));
}

#[test]
fn test_kcoloring_to_maximumindependentset_all_four_vertex_graphs() {
    let pairs = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
    for mask in 0..1_usize << pairs.len() {
        let edges: Vec<_> = (0..pairs.len())
            .filter(|index| mask & (1 << index) != 0)
            .map(|index| pairs[index])
            .collect();
        for k in 1..=3 {
            check(&coloring(4, &edges, k));
        }
    }
}

#[test]
fn test_kcoloring_to_maximumindependentset_caps_the_palette() {
    let source = coloring(2, &[(0, 1)], usize::MAX);
    let reduction =
        ReduceTo::<Decision<MaximumIndependentSet<SimpleGraph, One>>>::reduce_to(&source).unwrap();
    assert_eq!(reduction.target_problem().num_vertices(), 4);
    let coloring = reduction
        .extract_solution(&vec![true, false, false, true])
        .unwrap();
    assert_eq!(coloring, vec![0, 1]);
}
