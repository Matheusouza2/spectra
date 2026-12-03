//! The Karp–Miller tree accelerates against every ancestor, the parent included.

use racon_core::execution::{AnalysisConfig, AnalysisContext};
use racon_core::{ArcEndpoint, PetriNetBuilder, TokenValue};
use racon_coverability::{CoverabilityEngine, CoverabilityEngineImpl, CoverabilityStrategy};

/// `t: P0 → P0 + P1` from `[1, 0]`: the first firing gives `[1, 1] > [1, 0]`
/// (the parent), so P1 becomes ω right away: `[1,0] → [1,ω]`, no `[1,1]` node.
#[test]
fn successor_is_accelerated_against_its_parent() {
    let mut b = PetriNetBuilder::default();
    let p0 = b.add_place("P0".into(), None);
    let p1 = b.add_place("P1".into(), None);
    let t = b.add_transition("T0".into(), None);
    b.add_arc(ArcEndpoint::Place(p0), ArcEndpoint::Transition(t), 1);
    b.add_arc(ArcEndpoint::Transition(t), ArcEndpoint::Place(p0), 1);
    b.add_arc(ArcEndpoint::Transition(t), ArcEndpoint::Place(p1), 1);
    let net = b.build(vec![TokenValue::Finite(1), TokenValue::Finite(0)]).unwrap();

    let graph = CoverabilityEngineImpl::default()
        .build_complete(&net, CoverabilityStrategy::KarpMiller, &AnalysisContext::new(AnalysisConfig::default()))
        .unwrap();
    let markings: Vec<Vec<TokenValue>> = graph.nodes.iter().map(|n| n.marking.tokens.clone()).collect();
    assert_eq!(
        markings,
        vec![
            vec![TokenValue::Finite(1), TokenValue::Finite(0)],
            vec![TokenValue::Finite(1), TokenValue::Omega],
        ]
    );
}
