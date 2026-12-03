//! T-invariants of the water-pump net: INA reports the net as covered by
//! semipositive T-invariants (CTI). SS_DOWN only appears in
//! SS_DOWN + MP1_START + MP2_START, which must be among the minimal semiflows.

use racon_core::execution::{AnalysisConfig, AnalysisContext};
use racon_core::PetriNet;
use racon_invariants::{InvariantEngine, InvariantEngineImpl};
use racon_parsers::{
    MercuryParser, MercuryParserConfig, MercuryParserImpl, PntParser, PntParserConfig, PntParserImpl,
};

const MERCURY: &str = include_str!("fixtures/water_pumps.mercury");
const INA: &str = include_str!("fixtures/water_pumps_ina.pnt");

fn support_names(net: &PetriNet) -> Vec<Vec<String>> {
    let ctx = AnalysisContext::new(AnalysisConfig::default());
    let flows = InvariantEngineImpl.compute_t_semiflows(net, &ctx).unwrap();
    flows
        .iter()
        .map(|f| {
            f.support
                .iter()
                .map(|t| net.transitions()[t.0 as usize].name.clone())
                .collect()
        })
        .collect()
}

fn check(net: &PetriNet) {
    let supports = support_names(net);
    for s in &supports {
        eprintln!("{s:?}");
    }
    assert!(
        supports.iter().any(|s| s.iter().any(|n| n == "SS_DOWN")),
        "SS_DOWN is not covered by any T-semiflow: {supports:?}"
    );
    assert_eq!(supports.len(), 10);
}

#[test]
fn mercury_net_is_covered_by_t_semiflows() {
    check(&MercuryParserImpl::new(MercuryParserConfig::default()).parse_string(MERCURY).unwrap());
}

#[test]
fn ina_export_is_covered_by_t_semiflows() {
    check(&PntParserImpl::new(PntParserConfig::default()).parse_string(INA).unwrap());
}


/// INA reports "The net has not a non-blocking multiplicity" (and NBM = N) for the export:
/// IR_BUFFER receives arcs of weight 1 but feeds arcs of weight 3 (Starke Def. 15.3).
#[test]
fn nbm_matches_ina_on_the_exported_net() {
    use racon_structural::StructuralAnalyzer;
    let net = PntParserImpl::new(PntParserConfig::default()).parse_string(INA).unwrap();
    assert!(!StructuralAnalyzer::analyze(&net).is_non_blocking);
}
