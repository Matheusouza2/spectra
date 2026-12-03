//! Regression tests for infinite (lasso) witnesses and counterexamples.
//!
//! The EG/AF/AU path used to treat any BFS revisit as a cycle and rebuilt the
//! path out of order, so the UI showed non-edges and `tnull` transitions.

use racon_core::execution::{AnalysisConfig, AnalysisContext};
use racon_core::graph::{NodeId, StateSpace};
use racon_core::marking::{Marking, TokenValue};
use racon_core::net::{PlaceId, TransitionId};
use racon_ctl::*;

/// A state space with labelled edges; place 0 marks the "target" states.
struct EdgeSpace {
    successors: Vec<Vec<NodeId>>,
    predecessors: Vec<Vec<NodeId>>,
    edges: Vec<Vec<(NodeId, TransitionId)>>,
    markings: Vec<Marking>,
}

impl EdgeSpace {
    fn new(node_count: usize, edges: &[(usize, usize, u32)], targets: &[usize]) -> Self {
        let mut successors = vec![Vec::new(); node_count];
        let mut predecessors = vec![Vec::new(); node_count];
        let mut labelled = vec![Vec::new(); node_count];
        for &(from, to, transition) in edges {
            successors[from].push(NodeId(to as u32));
            predecessors[to].push(NodeId(from as u32));
            labelled[from].push((NodeId(to as u32), TransitionId(transition)));
        }
        let markings = (0..node_count)
            .map(|node| {
                let value = if targets.contains(&node) { 1 } else { 0 };
                Marking::new(vec![TokenValue::Finite(value)])
            })
            .collect();
        Self { successors, predecessors, edges: labelled, markings }
    }

    fn edge(&self, from: NodeId, to: NodeId) -> Option<TransitionId> {
        self.edges[from.0 as usize].iter().find(|(target, _)| *target == to).map(|(_, t)| *t)
    }
}

impl StateSpace for EdgeSpace {
    fn successors(&self, node: NodeId) -> &[NodeId] {
        &self.successors[node.0 as usize]
    }
    fn predecessors(&self, node: NodeId) -> &[NodeId] {
        &self.predecessors[node.0 as usize]
    }
    fn outgoing_edges(&self, node: NodeId) -> Vec<(NodeId, TransitionId)> {
        self.edges[node.0 as usize].clone()
    }
    fn marking(&self, node: NodeId) -> &Marking {
        &self.markings[node.0 as usize]
    }
    fn node_count(&self) -> usize {
        self.successors.len()
    }
    fn edge_count(&self) -> usize {
        self.successors.iter().map(Vec::len).sum()
    }
    fn initial_node(&self) -> NodeId {
        NodeId(0)
    }
    fn is_finite(&self) -> bool {
        true
    }
}

fn engine() -> CTLEngineImpl {
    CTLEngineImpl { config: CTLConfig { max_iterations: 100, extract_witness: true } }
}

fn target() -> CTLFormula {
    CTLFormula::AtomicProposition(AtomicPredicate {
        terms: vec![PredicateTerm { place_id: PlaceId(0), coefficient: 1 }],
        operator: ComparisonOp::Gt,
        constant: 0,
    })
}

/// Every step is a real edge labelled with its transition, and the path closes its cycle.
fn assert_valid_lasso(ss: &EdgeSpace, nodes: &[NodeId], transitions: &[TransitionId], cycle_start: Option<usize>) {
    assert_eq!(nodes.first(), Some(&NodeId(0)), "the path starts at M0");
    assert_eq!(transitions.len(), nodes.len() - 1, "one transition per step");
    for (index, pair) in nodes.windows(2).enumerate() {
        assert_eq!(ss.edge(pair[0], pair[1]), Some(transitions[index]), "step {index} must be an edge: {pair:?}");
    }
    let start = cycle_start.expect("an infinite path names where its cycle starts");
    assert!(start < nodes.len());
    let last = *nodes.last().unwrap();
    let deadlock = ss.successors(last).is_empty();
    assert!(deadlock || last == nodes[start], "the cycle returns to its entry node");
}

#[test]
fn af_counterexample_is_a_real_lasso_despite_cross_edges() {
    // 0→1, 0→2, 1→2 (cross edge, not a cycle), 2⇄3 (the real cycle), 2→4 (target).
    let ss = EdgeSpace::new(5, &[(0, 1, 10), (0, 2, 11), (1, 2, 12), (2, 3, 13), (3, 2, 14), (2, 4, 15)], &[4]);
    let ctx = AnalysisContext::new(AnalysisConfig::default());
    let result = engine().evaluate(&CTLFormula::AF(Box::new(target())), &ss, &ctx).unwrap();

    assert!(!result.satisfied);
    let ce = result.counterexample.expect("AF violation must have a counterexample");
    assert!(ce.is_infinite);
    assert_valid_lasso(&ss, &ce.nodes, &ce.transitions, ce.cycle_start);
    assert!(ce.nodes.iter().all(|node| node.0 != 4), "the path never visits the AF target");
    assert_eq!(ce.nodes, vec![NodeId(0), NodeId(2), NodeId(3), NodeId(2)]);
    assert_eq!(ce.violation_point, NodeId(2));
}

#[test]
fn eg_witness_is_a_real_lasso() {
    // EG ¬target: 0→1→2→1 stays outside the target; 0→3 reaches it.
    let ss = EdgeSpace::new(4, &[(0, 1, 1), (1, 2, 2), (2, 1, 3), (0, 3, 4)], &[3]);
    let ctx = AnalysisContext::new(AnalysisConfig::default());
    let formula = CTLFormula::EG(Box::new(CTLFormula::Not(Box::new(target()))));
    let result = engine().evaluate(&formula, &ss, &ctx).unwrap();

    assert!(result.satisfied);
    let witness = result.witness.expect("EG holds, so a witness is expected");
    assert_valid_lasso(&ss, &witness.nodes, &witness.transitions, witness.cycle_start);
    assert_eq!(witness.nodes, vec![NodeId(0), NodeId(1), NodeId(2), NodeId(1)]);
    assert_eq!(witness.cycle_start, Some(1));
}

#[test]
fn af_counterexample_ending_in_a_deadlock_stutters_there() {
    // 0→1 and 1 is a deadlock: the maximal path stays in 1 forever.
    let ss = EdgeSpace::new(3, &[(0, 1, 7), (0, 2, 8)], &[2]);
    let ctx = AnalysisContext::new(AnalysisConfig::default());
    let result = engine().evaluate(&CTLFormula::AF(Box::new(target())), &ss, &ctx).unwrap();

    let ce = result.counterexample.expect("AF violation must have a counterexample");
    assert_valid_lasso(&ss, &ce.nodes, &ce.transitions, ce.cycle_start);
    assert_eq!(ce.nodes, vec![NodeId(0), NodeId(1)]);
    assert_eq!(ce.cycle_start, Some(1));
}
