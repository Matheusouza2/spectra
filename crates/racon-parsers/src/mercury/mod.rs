//! MercuryScript (Mercury Scripting Language, MSL) parser.
//!
//! Extracts the *structure* of the script's SPN model — places, initial
//! marking, timed/immediate transitions, weighted input/output arcs and
//! inhibitor arcs (weights inline as `P(k)` or as Mercury's parallel
//! `inputWeights`/`outputWeights`/`inhibitorWeights` lists). The rest of the language is understood well enough to be
//! skipped safely:
//!
//! - global assignments (`k = 5;`) are evaluated and may be used wherever a
//!   structural number is expected (`tokens = k`, `inputs = [P(k - 1)]`);
//! - non-SPN model blocks (`RBD`, `CTMC`, `EFM`, ...) and `main { ... }` are
//!   skipped; assignments inside `main` do not affect the structure;
//! - stochastic annotations (`delay`, phase-type tuples such as
//!   `( type = "Erlang", parameters = (...) )`, `solve(...)`, `weight`,
//!   metrics, guards such as `enablingFunction`) are ignored by
//!   [`MercuryParser::parse_string`]. A
//!   phase-type transition stays a single transition: Mercury's internal
//!   phase subnet is a solver artifact, not part of the modelled net.
//!
//! Ignoring a guard only adds behaviour, so the structural net stays an
//! over-approximation of the script — except through immediate precedence: an
//! immediate transition whose guard is dropped is enabled more often and then
//! pre-empts timed transitions that Mercury would let fire. When any immediate
//! transition has a guard, precedence is therefore dropped as well (every
//! transition becomes an ordinary one). [`MercuryParserImpl::import`] reports
//! both simplifications as [`ImportNote`]s so the UI can tell the user.

mod lexer;
mod syntax;

use std::collections::HashMap;
use std::path::Path;

use racon_core::{
    ArcEndpoint, PetriNet, PetriNetBuilder, PlaceId, RaconError, TokenValue, TransitionId,
    TransitionKind,
};
use racon_gspn::{GspnSpec, TransitionType};

use syntax::{err, eval, render, Env, Param, TransDecl, TransKind};

/// Result from parsing MercuryScript, optionally including GSPN data.
#[derive(Debug, Clone)]
pub struct MercuryParseResult {
    pub net: PetriNet,
    pub gspn_spec: Option<GspnSpec>,
}

/// A simplification made while importing a script, for the user to see.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportNote {
    /// `enablingFunction` guards were ignored on these transitions.
    GuardsIgnored { transitions: Vec<String> },
    /// Immediate-transition precedence was dropped because these immediate
    /// transitions have guards: every transition is analysed as an ordinary one.
    ImmediatePrecedenceDropped { guarded_immediates: Vec<String> },
}

/// A structural import: the net plus what the importer had to simplify.
#[derive(Debug, Clone)]
pub struct MercuryImport {
    pub net: PetriNet,
    /// The SPN block's name (`SPN Name { … }`), if it has one.
    pub model_name: Option<String>,
    pub notes: Vec<ImportNote>,
}

/// Configuration for MercuryScript parsing.
#[derive(Debug, Clone)]
pub struct MercuryParserConfig {
    pub validate_math: bool,
    pub max_arc_weight: u32,
    pub max_initial_marking: u64,
}

impl Default for MercuryParserConfig {
    fn default() -> Self {
        Self {
            validate_math: true,
            max_arc_weight: 1_000_000,
            max_initial_marking: 1_000_000_000,
        }
    }
}

/// Trait for MercuryScript format parsers.
pub trait MercuryParser {
    fn parse_string(&self, input: &str) -> Result<PetriNet, RaconError>;
    fn parse_file(&self, path: &Path) -> Result<PetriNet, RaconError>;
}

/// Default MercuryScript parser implementation.
pub struct MercuryParserImpl {
    config: MercuryParserConfig,
}

/// How transition annotations are interpreted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Qualitative extended P/T semantics: immediates get precedence, a
    /// non-zero numeric priority is rejected (spec §1.7).
    Structural,
    /// GSPN annotations are collected into a [`GspnSpec`] instead.
    Gspn,
}

impl MercuryParserImpl {
    pub fn new(config: MercuryParserConfig) -> Self {
        Self { config }
    }

    /// Parse MercuryScript with GSPN support.
    /// Returns both the PetriNet and optional GspnSpec.
    ///
    /// # Errors
    /// Same as [`MercuryParser::parse_string`], plus a timed transition whose
    /// `delay`/`rate` is not a numeric constant (phase-type tuples,
    /// `solve(...)`), or a non-positive `rate`.
    pub fn parse_gspn(&self, input: &str) -> Result<MercuryParseResult, RaconError> {
        let (net, types) = self.build(input, Mode::Gspn)?;
        let gspn_spec = (!types.is_empty()).then_some(GspnSpec {
            transition_types: types,
        });
        Ok(MercuryParseResult { net, gspn_spec })
    }

    /// Structural import with the simplifications it made.
    ///
    /// # Errors
    /// Same as [`MercuryParser::parse_string`].
    pub fn import(&self, input: &str) -> Result<MercuryImport, RaconError> {
        let tokens = lexer::tokenize(input)?;
        let script = syntax::parse_script(&tokens)?;
        let guarded: Vec<&TransDecl> = script
            .spn
            .transitions
            .iter()
            .filter(|decl| find_param(&decl.params, "enablingFunction").is_some())
            .collect();
        let mut notes = Vec::new();
        if !guarded.is_empty() {
            notes.push(ImportNote::GuardsIgnored {
                transitions: guarded.iter().map(|decl| decl.name.clone()).collect(),
            });
        }
        let guarded_immediates: Vec<String> = guarded
            .iter()
            .filter(|decl| decl.kind == TransKind::Immediate)
            .map(|decl| decl.name.clone())
            .collect();
        let has_immediates = script.spn.transitions.iter().any(|decl| decl.kind == TransKind::Immediate);
        if !guarded_immediates.is_empty() && has_immediates {
            notes.push(ImportNote::ImmediatePrecedenceDropped { guarded_immediates });
        }
        let model_name = script.spn.name.clone();
        let (net, _) = self.build_script(&script, Mode::Structural)?;
        Ok(MercuryImport { net, model_name, notes })
    }

    fn build(
        &self,
        input: &str,
        mode: Mode,
    ) -> Result<(PetriNet, HashMap<TransitionId, TransitionType>), RaconError> {
        let tokens = lexer::tokenize(input)?;
        let script = syntax::parse_script(&tokens)?;
        self.build_script(&script, mode)
    }

    fn build_script(
        &self,
        script: &syntax::Script,
        mode: Mode,
    ) -> Result<(PetriNet, HashMap<TransitionId, TransitionType>), RaconError> {
        let env = &script.env;
        // A guarded immediate would pre-empt timed transitions it should not
        // (see the module docs), so precedence only applies without such guards.
        let keep_precedence = !script.spn.transitions.iter().any(|decl| {
            decl.kind == TransKind::Immediate && find_param(&decl.params, "enablingFunction").is_some()
        });

        let mut builder = PetriNetBuilder::default();
        let mut places: HashMap<String, PlaceId> = HashMap::new();
        let mut marking = Vec::with_capacity(script.spn.places.len());
        for decl in &script.spn.places {
            if places.contains_key(&decl.name) {
                return Err(err(decl.line, format!("Duplicate place '{}'", decl.name)));
            }
            let tokens = match find_param(&decl.params, "tokens") {
                None => 0,
                Some(p) => self.integer(
                    &p.value,
                    env,
                    0,
                    self.config.max_initial_marking,
                    &format!("initial marking of place '{}'", decl.name),
                    decl.line,
                )?,
            };
            let pid = builder.add_place(decl.name.clone(), None);
            places.insert(decl.name.clone(), pid);
            marking.push(TokenValue::Finite(tokens));
        }

        let mut seen: HashMap<&str, usize> = HashMap::new();
        let mut types = HashMap::new();
        for decl in &script.spn.transitions {
            if let Some(first) = seen.insert(&decl.name, decl.line) {
                return Err(err(
                    decl.line,
                    format!("Duplicate transition '{}' (first declared at line {first})", decl.name),
                ));
            }
            let tid = builder.add_transition(decl.name.clone(), None);
            for (pid, w) in self.arc_list(decl, "inputs", &places, env)? {
                builder.add_arc(ArcEndpoint::Place(pid), ArcEndpoint::Transition(tid), w);
            }
            for (pid, w) in self.arc_list(decl, "outputs", &places, env)? {
                builder.add_arc(ArcEndpoint::Transition(tid), ArcEndpoint::Place(pid), w);
            }
            for (pid, threshold) in self.inhibitor_list(decl, &places, env)? {
                builder.add_inhibitor_arc(pid, tid, threshold);
            }
            match mode {
                Mode::Structural => {
                    if decl.kind == TransKind::Immediate {
                        reject_numeric_priority(decl, env)?;
                        if keep_precedence {
                            builder.set_transition_kind(tid, TransitionKind::Immediate);
                        }
                    }
                }
                Mode::Gspn => {
                    if let Some(tt) = gspn_type(decl, env)? {
                        types.insert(tid, tt);
                    }
                }
            }
        }

        Ok((builder.build(marking)?, types))
    }

    /// Evaluate `value` as an integer in `min..=max`.
    fn integer(
        &self,
        value: &[lexer::Token],
        env: &Env,
        min: u64,
        max: u64,
        what: &str,
        line: usize,
    ) -> Result<u64, RaconError> {
        let v = eval(value, env).ok_or_else(|| {
            err(line, format!("The {what} is not a numeric constant: '{}'", render(value)))
        })?;
        if v.fract() != 0.0 || v < min as f64 || v > max as f64 {
            return Err(err(
                line,
                format!("The {what} must be an integer in {min}..={max}, got {v}"),
            ));
        }
        Ok(v as u64)
    }

    /// Parse `inputs`/`outputs`; repeated places are merged by summing weights.
    fn arc_list(
        &self,
        decl: &TransDecl,
        key: &str,
        places: &HashMap<String, PlaceId>,
        env: &Env,
    ) -> Result<Vec<(PlaceId, u32)>, RaconError> {
        let max = u64::from(self.config.max_arc_weight);
        let mut arcs: Vec<(PlaceId, u32)> = Vec::new();
        for (name, weight) in weighted_entries(decl, key)? {
            let what = format!("weight of arc {name} in '{}'.{key}", decl.name);
            let w = match weight {
                None => 1,
                Some(expr) => self.integer(expr, env, 1, max, &what, decl.line)?,
            };
            let pid = lookup(places, name, decl, key)?;
            match arcs.iter_mut().find(|(p, _)| *p == pid) {
                Some((_, acc)) => {
                    let total = u64::from(*acc) + w;
                    if total > max {
                        return Err(err(decl.line, format!("The total {what} exceeds {max}")));
                    }
                    *acc = total as u32;
                }
                None => arcs.push((pid, w as u32)),
            }
        }
        Ok(arcs)
    }

    /// Parse `inhibitors`. A missing `(k)` means threshold 1 (`M(P) = 0`);
    /// `P(k)` means `M(P) < k`.
    fn inhibitor_list(
        &self,
        decl: &TransDecl,
        places: &HashMap<String, PlaceId>,
        env: &Env,
    ) -> Result<Vec<(PlaceId, u64)>, RaconError> {
        let mut out = Vec::new();
        for (name, threshold) in weighted_entries(decl, "inhibitors")? {
            let what = format!("inhibitor threshold of {name} in '{}'", decl.name);
            let k = match threshold {
                None => 1,
                Some(expr) => {
                    self.integer(expr, env, 1, self.config.max_initial_marking, &what, decl.line)?
                }
            };
            out.push((lookup(places, name, decl, "inhibitors")?, k));
        }
        Ok(out)
    }
}

impl MercuryParser for MercuryParserImpl {
    fn parse_string(&self, input: &str) -> Result<PetriNet, RaconError> {
        self.build(input, Mode::Structural).map(|(net, _)| net)
    }

    fn parse_file(&self, path: &Path) -> Result<PetriNet, RaconError> {
        let content = std::fs::read_to_string(path).map_err(RaconError::Io)?;
        self.parse_string(&content)
    }
}

fn find_param<'a>(params: &'a [Param], key: &str) -> Option<&'a Param> {
    params.iter().find(|p| p.key == key)
}

fn lookup(
    places: &HashMap<String, PlaceId>,
    name: &str,
    decl: &TransDecl,
    key: &str,
) -> Result<PlaceId, RaconError> {
    places.get(name).copied().ok_or_else(|| {
        err(
            decl.line,
            format!("Place '{name}' in '{}'.{key} is not declared", decl.name),
        )
    })
}

/// Entries of `inputs`/`outputs`/`inhibitors` with their multiplicities.
///
/// MSL accepts two spellings, which must not be mixed in one list:
/// inline `[P(2), Q]`, or Mercury's parallel list
/// `inputs = [P, Q], inputWeights = [2, 1]` (likewise `outputWeights`,
/// `inhibitorWeights`), matched by position.
fn weighted_entries<'a>(decl: &'a TransDecl, key: &str) -> Result<Vec<ListEntry<'a>>, RaconError> {
    let mut entries = list_entries(decl, key)?;
    let weights_key = format!("{}Weights", key.trim_end_matches('s'));
    let Some(param) = find_param(&decl.params, &weights_key) else {
        return Ok(entries);
    };
    let weights = bracket_items(decl, &weights_key, &param.value)?;
    if weights.len() != entries.len() {
        return Err(err(
            decl.line,
            format!(
                "'{}'.{weights_key} has {} entries but '{}'.{key} has {}",
                decl.name,
                weights.len(),
                decl.name,
                entries.len()
            ),
        ));
    }
    for ((name, inline), w) in entries.iter_mut().zip(weights) {
        if inline.is_some() {
            return Err(err(
                decl.line,
                format!(
                    "Arc {name} in '{}'.{key} has both an inline weight and {weights_key}",
                    decl.name
                ),
            ));
        }
        *inline = Some(w);
    }
    Ok(entries)
}

/// Non-empty top-level items of a `[a, b, ...]` value.
fn bracket_items<'a>(
    decl: &TransDecl,
    key: &str,
    v: &'a [lexer::Token],
) -> Result<Vec<&'a [lexer::Token]>, RaconError> {
    let wrapped = v.first().is_some_and(|t| t.is_sym("["))
        && syntax::find_close(v, 0) == Some(v.len() - 1);
    if !wrapped {
        return Err(err(
            decl.line,
            format!("'{}'.{key} must be a list '[...]', got '{}'", decl.name, render(v)),
        ));
    }
    Ok(syntax::split_top_level(&v[1..v.len() - 1], ",")
        .into_iter()
        .filter(|e| !e.is_empty())
        .collect())
}

/// One `P` or `P(expr)` list entry: place name and optional multiplicity.
type ListEntry<'a> = (&'a str, Option<&'a [lexer::Token]>);

/// Entries of a `[P, Q(expr), ...]` list as `(place, optional expr)`.
fn list_entries<'a>(decl: &'a TransDecl, key: &str) -> Result<Vec<ListEntry<'a>>, RaconError> {
    let Some(param) = find_param(&decl.params, key) else {
        return Ok(Vec::new());
    };
    let v = &param.value;
    let malformed = |what: &[lexer::Token]| {
        err(
            decl.line,
            format!("Malformed {key} entry '{}' in '{}'", render(what), decl.name),
        )
    };
    let mut out = Vec::new();
    for entry in bracket_items(decl, key, v)? {
        let name = entry[0].ident().ok_or_else(|| malformed(entry))?;
        match entry.get(1) {
            None => out.push((name, None)),
            Some(t) if t.is_sym("(") && syntax::find_close(entry, 1) == Some(entry.len() - 1) => {
                out.push((name, Some(&entry[2..entry.len() - 1])));
            }
            Some(_) => return Err(malformed(entry)),
        }
    }
    Ok(out)
}

/// The qualitative extended semantics has a single precedence level for
/// immediates (spec §1.7): numeric priorities cannot be represented, so a
/// non-zero `priority` is rejected instead of being silently flattened.
/// `weight` is ignored by design (conflicts are non-deterministic).
fn reject_numeric_priority(decl: &TransDecl, env: &Env) -> Result<(), RaconError> {
    if let Some(p) = find_param(&decl.params, "priority") {
        if eval(&p.value, env) != Some(0.0) {
            return Err(err(
                decl.line,
                format!(
                    "Numeric immediate priority '{}' is not supported by racon-extended-pt-v1",
                    render(&p.value)
                ),
            ));
        }
    }
    Ok(())
}

/// GSPN annotation of one transition. A timed transition with `delay <= 0`
/// (or neither `delay` nor `rate`) carries no timing.
fn gspn_type(decl: &TransDecl, env: &Env) -> Result<Option<TransitionType>, RaconError> {
    let numeric = |p: &Param| {
        eval(&p.value, env).ok_or_else(|| {
            err(
                decl.line,
                format!(
                    "The {} of '{}' is not a numeric constant ('{}'); phase-type and solve() delays are not supported for GSPN",
                    p.key,
                    decl.name,
                    render(&p.value)
                ),
            )
        })
    };
    match decl.kind {
        TransKind::Immediate => {
            let weight = find_param(&decl.params, "weight")
                .and_then(|p| eval(&p.value, env))
                .unwrap_or(1.0);
            let priority = find_param(&decl.params, "priority")
                .and_then(|p| eval(&p.value, env))
                .filter(|v| *v >= 0.0 && v.fract() == 0.0)
                .map_or(0, |v| v as u32);
            Ok(Some(TransitionType::Immediate { weight, priority }))
        }
        TransKind::Timed => {
            if let Some(p) = find_param(&decl.params, "delay") {
                let delay = numeric(p)?;
                return Ok((delay > 0.0).then(|| TransitionType::Timed { rate: 1.0 / delay }));
            }
            if let Some(p) = find_param(&decl.params, "rate") {
                let rate = numeric(p)?;
                if rate <= 0.0 {
                    return Err(err(decl.line, format!("Rate of '{}' must be positive", decl.name)));
                }
                return Ok(Some(TransitionType::Timed { rate }));
            }
            Ok(None)
        }
    }
}
