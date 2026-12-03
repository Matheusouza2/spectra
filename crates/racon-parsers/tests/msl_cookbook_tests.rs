//! Structural parsing of full Mercury Scripting Language scripts, taken from
//! the MSL Cookbook (Recipes #5 and #6). Only the SPN structure matters:
//! delays, phase-type distributions, RBD sub-models, metrics and `main` are
//! skipped.

use racon_core::{PetriNet, PlaceId, TokenValue, TransitionId, TransitionKind};
use racon_parsers::{MercuryParser, MercuryParserConfig, MercuryParserImpl};

fn parse(input: &str) -> Result<PetriNet, racon_core::RaconError> {
    MercuryParserImpl::new(MercuryParserConfig::default()).parse_string(input)
}

fn place(net: &PetriNet, name: &str) -> PlaceId {
    PlaceId(net.places().iter().position(|p| p.name == name).unwrap() as u32)
}

fn trans(net: &PetriNet, name: &str) -> TransitionId {
    TransitionId(net.transitions().iter().position(|t| t.name == name).unwrap() as u32)
}

/// Cookbook Listing 6 — timed transition with an Erlang (phase-type) delay.
const LISTING_6: &str = r#"
k = 5;
arrivalTime = 1.5;
serviceTime = 0.1;
phases = 6;

SPN Model{

  place buffer( tokens = k );
  place generated;
  place queue;


  immediateTransition drop(
    inputs = [generated],
    inhibitors = [buffer]
  );

  immediateTransition enter(
    inputs = [generated, buffer],
    outputs = [queue]
  );

  timedTransition generate(
    outputs = [generated],
    delay = arrivalTime
  );

  timedTransition service(
    inputs = [queue],
    outputs = [buffer],
    delay = (
      type="Erlang",
      parameters = (
        meanDelay=serviceTime,
        shape=phases
      )
    )
  );

  // The expected number of tokens in the "queue" place
  metric equeue = stationaryAnalysis( expression = "E{#queue}" );

}

main {
  e = solve( Model, equeue );
  println( e );
}
"#;

/// Cookbook Listing 7 — RBD sub-model feeding SPN delays via `solve`.
const LISTING_7: &str = r#"
arrivalTime = 1.5;
serviceTime = 1.2;
k= 5;

mttf_hw = 1000;
mttr_hw = 4;
mttf_os = 700;
mttr_os = 1;
mttf_app = 500;
mttr_app = 0.1;

RBD DependModel{
  block HW( MTTF = mttf_hw, MTTR = mttr_hw );
  block OS( MTTF = mttf_os, MTTR = mttr_os );
  block APP( MTTF = mttf_app, MTTR = mttr_app );

  series s1( HW, OS, APP );

  top s1;

  metric mttf_ = mttf;
  metric mttr_ = mttr;
}

SPN Model{

  place buffer( tokens = k );
  place generated;
  place queue;

  place server_up( tokens = 1 );
  place server_down;


  immediateTransition drop(
    inputs = [generated],
    inhibitors = [buffer]
  );

  immediateTransition enter(
    inputs = [generated, buffer],
    outputs = [queue]
  );

  timedTransition generate(
    outputs = [generated],
    delay = arrivalTime
  );

  timedTransition service(
    inhibitors = [server_down],
    inputs = [queue],
    outputs = [buffer],
    delay = serviceTime
  );

  timedTransition fail(
    inputs = [server_up],
    outputs = [server_down],
    delay = solve( DependModel, mttf_ )
  );

  timedTransition repair(
    inputs = [server_down],
    outputs = [server_up],
    delay = solve( DependModel, mttr_ )
  );

  metric m1 = stationaryAnalysis( expression = "P{(#queue>0)AND(#server_up=1)}" );
  metric tp( m1 / serviceTime );

}

main {
  for mttf_hw in [1000, 1200, 1300, 1400, 1500] {
    tp = solve( Model, tp );
    println( tp );
  }
}
"#;

#[test]
fn listing_6_phase_type_transition_is_a_single_structural_transition() {
    let net = parse(LISTING_6).unwrap();
    assert_eq!(net.place_count(), 3);
    assert_eq!(net.transition_count(), 4, "Erlang must not expand into a subnet");

    let m = net.initial_marking();
    assert_eq!(m.get(place(&net, "buffer").0 as usize), Some(&TokenValue::Finite(5)));
    assert_eq!(m.get(place(&net, "queue").0 as usize), Some(&TokenValue::Finite(0)));

    let drop = trans(&net, "drop");
    assert_eq!(net.transition_kind(drop), TransitionKind::Immediate);
    assert_eq!(net.inhibitors(drop), &[(place(&net, "buffer"), 1)]);
    assert_eq!(net.transition_kind(trans(&net, "service")), TransitionKind::Normal);
    // generated→drop, generated→enter, buffer→enter, enter→queue,
    // generate→generated, queue→service, service→buffer
    assert_eq!(net.arcs().len(), 7);
}

#[test]
fn listing_7_rbd_block_and_solve_delays_are_skipped() {
    let net = parse(LISTING_7).unwrap();
    assert_eq!(net.place_count(), 5);
    assert_eq!(net.transition_count(), 6);
    let up = place(&net, "server_up").0 as usize;
    assert_eq!(net.initial_marking().get(up), Some(&TokenValue::Finite(1)));
    assert_eq!(
        net.inhibitors(trans(&net, "service")),
        &[(place(&net, "server_down"), 1)]
    );
    assert_eq!(net.arcs().len(), 11);
}

#[test]
fn listing_7_gspn_rejects_solve_delays_explicitly() {
    let parser = MercuryParserImpl::new(MercuryParserConfig::default());
    let e = parser.parse_gspn(LISTING_7).unwrap_err().to_string();
    assert!(e.contains("fail") && e.contains("not a numeric constant"), "{e}");
}

#[test]
fn listing_6_gspn_resolves_variable_delays() {
    let parser = MercuryParserImpl::new(MercuryParserConfig::default());
    // service has an Erlang tuple → rejected for GSPN; without it, variables resolve.
    let src = LISTING_6.replace(
        "delay = (\n      type=\"Erlang\",\n      parameters = (\n        meanDelay=serviceTime,\n        shape=phases\n      )\n    )",
        "delay = serviceTime * 2",
    );
    let spec = parser.parse_gspn(&src).unwrap().gspn_spec.unwrap();
    let net = parser.parse_gspn(&src).unwrap().net;
    match spec.transition_types[&trans(&net, "service")] {
        racon_gspn::TransitionType::Timed { rate } => assert!((rate - 5.0).abs() < 1e-9),
        _ => panic!("expected timed"),
    }
}

#[test]
fn expressions_and_whitespace_free_syntax() {
    let net = parse(
        "n=2;/* block\ncomment */SPN Net{place a(tokens=n*3);place b;
         timedTransition t(inputs=[a(n)],outputs=[b(n+1)],inhibitors=[b(n^2)]);}main{}",
    )
    .unwrap();
    assert_eq!(net.initial_marking().get(0), Some(&TokenValue::Finite(6)));
    assert_eq!(net.inhibitors(TransitionId(0)), &[(PlaceId(1), 4)]);
    assert_eq!(net.arcs().iter().map(|a| a.weight).collect::<Vec<_>>(), vec![2, 3]);
}

#[test]
fn repeated_list_entries_merge_into_one_weighted_arc() {
    let net = parse(
        "SPN M { place a(tokens = 2); place b; timedTransition t(inputs = [a, a], outputs = [b]); }",
    )
    .unwrap();
    assert_eq!(net.arcs().len(), 2);
    assert_eq!(net.arcs()[0].weight, 2);
}

#[test]
fn structural_errors_are_reported_not_dropped() {
    let cases = [
        // unknown place in an ordinary arc list
        "SPN M { place a(tokens=1); timedTransition t(inputs=[a], outputs=[zz]); }",
        // unresolved variable as initial marking
        "SPN M { place a(tokens=k); timedTransition t(inputs=[a], outputs=[a]); }",
        // fractional marking
        "x = 1.5; SPN M { place a(tokens=x); timedTransition t(inputs=[a], outputs=[a]); }",
        // duplicate place
        "SPN M { place a; place a; timedTransition t(inputs=[a], outputs=[a]); }",
        // duplicate transition
        "SPN M { place a(tokens=1); timedTransition t(inputs=[a]); timedTransition t(outputs=[a]); }",
        // unknown statement
        "SPN M { place a(tokens=1); arc a -> t; timedTransition t(inputs=[a], outputs=[a]); }",
        // unclosed block
        "SPN M { place a(tokens=1); timedTransition t(inputs=[a], outputs=[a]);",
        // transition without a parameter list
        "SPN M { place a(tokens=1); timedTransition t; }",
        // no SPN block at all
        "RBD R { top x; } main { }",
    ];
    for src in cases {
        assert!(parse(src).is_err(), "should reject: {src}");
    }
}

#[test]
fn main_block_reassignments_do_not_change_structure() {
    let net = parse(
        "k = 3; SPN M { place a(tokens = k); timedTransition t(inputs=[a], outputs=[a]); }
         main { k = 99; for k in [1, 2] { println(k); } }",
    )
    .unwrap();
    assert_eq!(net.initial_marking().get(0), Some(&TokenValue::Finite(3)));
}

#[test]
fn mercury_parallel_weight_lists_set_multiplicities() {
    let net = parse(
        r##"SPN M {
          place a(tokens = 3); place b; place c;
          timedTransition t(
            inputs = [a, c], inputWeights = [2, 1],
            outputs = [b], outputWeights = [4],
            inhibitors = [c], inhibitorWeights = [3],
            enablingFunction = "#a > 1",
            delay = ( type = "Erlang", parameters = ( meanDelay = 1, shape = 2 ) )
          );
        }"##,
    )
    .unwrap();
    let weights: Vec<u32> = net.arcs().iter().map(|a| a.weight).collect();
    assert_eq!(weights, vec![2, 1, 4]);
    assert_eq!(net.inhibitors(TransitionId(0)), &[(PlaceId(2), 3)]);
}

#[test]
fn malformed_parallel_weight_lists_are_rejected() {
    let cases = [
        // length mismatch
        "SPN M { place a(tokens=1); timedTransition t(inputs=[a], inputWeights=[1, 2]); }",
        // inline and parallel weight on the same arc
        "SPN M { place a(tokens=1); timedTransition t(inputs=[a(2)], inputWeights=[2]); }",
        // zero weight
        "SPN M { place a(tokens=1); timedTransition t(outputs=[a], outputWeights=[0]); }",
        // not a list
        "SPN M { place a(tokens=1); timedTransition t(inputs=[a], inputWeights=2); }",
    ];
    for src in cases {
        assert!(parse(src).is_err(), "should reject: {src}");
    }
}

/// Every script in `examples/msl/` must parse, with the expected structure.
#[test]
fn examples_msl_scripts_parse_structurally() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/msl");
    // (file, places, transitions)
    let expected = [
        ("01_producer_consumer.mercury", 6, 4),
        ("02_mm1k_immediate.mercury", 3, 4),
        ("03_phase_type_delays.mercury", 4, 4),
        ("04_guards.mercury", 4, 4),
        ("05_conditionals_in_main.mercury", 4, 3),
        ("06_weighted_arcs.mercury", 5, 4),
        ("07_immediate_conflicts.mercury", 5, 7),
        ("08_performability_rbd.mercury", 4, 4),
        ("09_parameter_sweep.mercury", 5, 4),
        ("10_mutual_exclusion.mercury", 5, 4),
    ];
    let parser = MercuryParserImpl::new(MercuryParserConfig::default());
    for (file, places, transitions) in expected {
        let net = parser
            .parse_file(&dir.join(file))
            .unwrap_or_else(|e| panic!("{file}: {e}"));
        assert_eq!(net.place_count(), places, "{file} places");
        assert_eq!(net.transition_count(), transitions, "{file} transitions");
    }
    let count = std::fs::read_dir(&dir)
        .unwrap()
        .filter(|e| e.as_ref().unwrap().path().extension().is_some_and(|x| x == "mercury"))
        .count();
    assert_eq!(count, expected.len(), "every example must be listed here");

    // Spot-check the weight spellings in example 06.
    let net = parser.parse_file(&dir.join("06_weighted_arcs.mercury")).unwrap();
    let mut weights: Vec<u32> = net.arcs().iter().map(|a| a.weight).collect();
    weights.sort_unstable();
    assert_eq!(weights, vec![1, 1, 1, 1, 1, 1, 2, 2, 3, 6]);
    assert_eq!(net.inhibitors(TransitionId(2)), &[(PlaceId(0), 6)]);
}

/// Guards are ignored; a guarded immediate would then pre-empt timed
/// transitions Mercury lets fire, so precedence is dropped too and the import
/// says so (examples/msl/04_guards.mercury).
#[test]
fn guarded_immediates_drop_precedence_and_are_reported() {
    use racon_parsers::ImportNote;
    let script = include_str!("../../../examples/msl/04_guards.mercury");
    let import = MercuryParserImpl::new(MercuryParserConfig::default()).import(script).unwrap();

    assert_eq!(import.model_name.as_deref(), Some("Reservoir"));
    fn names(list: &[String]) -> Vec<&str> {
        list.iter().map(String::as_str).collect()
    }
    match &import.notes[..] {
        [ImportNote::GuardsIgnored { transitions }, ImportNote::ImmediatePrecedenceDropped { guarded_immediates }] => {
            assert_eq!(names(transitions), ["switch_on", "switch_off", "pump"]);
            assert_eq!(names(guarded_immediates), ["switch_on", "switch_off"]);
        }
        other => panic!("unexpected notes: {other:?}"),
    }
    for t in import.net.transitions() {
        assert_eq!(import.net.transition_kind(t.id), TransitionKind::Normal, "{}", t.name);
    }
}

/// Without guards on immediates, precedence is kept and nothing is reported.
#[test]
fn unguarded_immediates_keep_precedence() {
    let script = include_str!("../../../examples/msl/07_immediate_conflicts.mercury");
    let import = MercuryParserImpl::new(MercuryParserConfig::default()).import(script).unwrap();
    assert!(import.notes.is_empty());
    assert_eq!(import.model_name.as_deref(), Some("Router"));
    let net = &import.net;
    assert_eq!(net.transition_kind(trans(net, "to_a")), TransitionKind::Immediate);
}

/// Syntax errors say where they are.
#[test]
fn parse_errors_report_their_line() {
    let script = "SPN M {\n  place P0(tokens=1)\n  timedTransition T0(inputs=[P0], outputs=[P0], delay=1.0);\n}";
    let message = parse(script).unwrap_err().to_string();
    assert!(message.starts_with("Parsing failed (mercury, line 2):"), "{message}");
}
