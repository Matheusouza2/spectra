use racon_core::marking::{Marking, TokenValue};
use racon_core::net::{ArcEndpoint, PetriNet, TransitionId};
use racon_core::StateSpace;
use racon_coverability::CoverabilityGraph;
use racon_invariants::types::InvariantAnalysisResult;
use racon_reachability::ReachabilityGraph;
use racon_structural::topology::StructuralProperties;
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EvidenceStatus {
    Proven,
    Disproven,
    Inconclusive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PropertyId {
    B,
    Dst,
    Dtr,
    Rev,
    L,
    Ls,
    Dcf,
    Ord,
    Hom,
    Con,
    Sc,
    Pur,
    Scf,
    Mg,
    Fc,
    Efc,
    PInvariants,
    TInvariants,
    Cpi,
    Cti,
    Csv,
    Sb,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MathematicalDefinition {
    pub name: String,
    pub formula_latex: String,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EvidenceMethod {
    ReachabilityGraph,
    KarpMillerCoverability,
    StructuralTopology,
    IncidenceAlgebra,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceMetadata {
    pub analyzer_version: String,
    pub algorithm: String,
    pub exact_state_space: bool,
    pub node_count: Option<usize>,
    pub edge_count: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MathReference {
    pub author: String,
    pub title: String,
    pub year: Option<u16>,
    pub page: Option<String>,
    pub definition: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProofKind {
    Proof,
    Counterproof,
    AlgebraicCertificate,
    Inconclusive,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofFact {
    pub label: String,
    pub value: String,
    #[serde(default)]
    pub formula_latex: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofStep {
    pub text: String,
    #[serde(default)]
    pub formula_latex: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofTable {
    pub title: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// Human-readable mathematical derivation, kept separate from the typed
/// technical certificate so the same result can feed the UI, Markdown and a
/// future verifier without making the UI interpret analyzer internals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MathematicalCertificate {
    pub kind: ProofKind,
    pub proposition: String,
    pub assumptions: Vec<String>,
    pub facts: Vec<ProofFact>,
    pub derivation: Vec<ProofStep>,
    pub conclusion: String,
    pub completeness: String,
    #[serde(default)]
    pub tables: Vec<ProofTable>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiringWitness {
    pub start: usize,
    pub transitions: Vec<usize>,
    pub markings: Vec<Vec<String>>,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundedCertificate {
    pub state_count: usize,
    pub place_bounds: Vec<String>,
    pub exact: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OmegaCertificate {
    pub node: usize,
    pub marking: Vec<String>,
    pub path: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeadStateCertificate {
    pub node: usize,
    pub marking: Vec<String>,
    pub path: Vec<usize>,
    pub enabled_transitions: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeadTransitionCertificate {
    pub transition: usize,
    pub enabled_nodes: Vec<usize>,
    pub state_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReversibilityCertificate {
    pub state_count: usize,
    pub initial_node: usize,
    pub non_reversible_node: Option<usize>,
    pub path: Option<FiringWitness>,
    #[serde(default)]
    pub return_paths: Vec<FiringWitness>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LivenessCertificate {
    pub transition: usize,
    pub enabled_nodes: Vec<usize>,
    pub predecessor_closure_size: usize,
    pub state_space_size: usize,
    pub counterexample_node: Option<usize>,
    #[serde(default)]
    pub per_transition: Vec<LivenessTransitionCertificate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LivenessTransitionCertificate {
    pub transition: usize,
    pub enabled_nodes: Vec<usize>,
    pub predecessor_closure_size: usize,
    pub state_space_size: usize,
    pub holds: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConflictCertificate {
    pub state_count: usize,
    pub enabled_pairs: usize,
    pub conflicts: Vec<(usize, usize, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructuralCertificate {
    pub property: PropertyId,
    pub details: Vec<String>,
    pub counterexample: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvariantCertificate {
    pub coefficients: Vec<String>,
    pub product: Vec<String>,
    pub constant: Option<String>,
    pub support: Vec<usize>,
    #[serde(default)]
    pub realizability: Option<bool>,
    #[serde(default)]
    pub realization_witness: Option<Vec<usize>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverageCertificate {
    pub covered: Vec<usize>,
    pub uncovered: Vec<usize>,
    pub strictly_positive: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Certificate {
    Bounded(BoundedCertificate),
    Omega(OmegaCertificate),
    DeadState(DeadStateCertificate),
    DeadTransition(DeadTransitionCertificate),
    Reversibility(ReversibilityCertificate),
    Liveness(LivenessCertificate),
    DynamicConflictFree(ConflictCertificate),
    Structural(StructuralCertificate),
    Invariant(InvariantCertificate),
    Coverage(CoverageCertificate),
}

impl Certificate {
    pub fn summary(&self) -> String {
        match self {
            Self::Bounded(c) => format!(
                "{} estados; limites por lugar: {}",
                c.state_count,
                c.place_bounds.join(", ")
            ),
            Self::Omega(c) => format!(
                "nó {} contém ω; caminho com {} disparos",
                c.node,
                c.path.len()
            ),
            Self::DeadState(c) => format!(
                "nó {}; habilitadas: {}",
                c.node,
                c.enabled_transitions.len()
            ),
            Self::DeadTransition(c) => format!(
                "t{} habilitada em {} de {} estados",
                c.transition,
                c.enabled_nodes.len(),
                c.state_count
            ),
            Self::Reversibility(c) => {
                format!("{} estados; nó inicial {}", c.state_count, c.initial_node)
            }
            Self::Liveness(c) => format!(
                "t{}: closure {}/{}",
                c.transition, c.predecessor_closure_size, c.state_space_size
            ),
            Self::DynamicConflictFree(c) => format!(
                "{} pares habilitados; {} conflitos",
                c.enabled_pairs,
                c.conflicts.len()
            ),
            Self::Structural(c) => c.details.join("; "),
            Self::Invariant(c) => format!(
                "coeficientes [{}]; produto [{}]",
                c.coefficients.join(", "),
                c.product.join(", ")
            ),
            Self::Coverage(c) => format!(
                "{} cobertos; {} descobertos",
                c.covered.len(),
                c.uncovered.len()
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MathematicalEvidence {
    pub property: PropertyId,
    #[serde(default)]
    pub sequence: Option<usize>,
    pub result: Option<bool>,
    pub status: EvidenceStatus,
    pub definition: MathematicalDefinition,
    pub proof: MathematicalCertificate,
    pub method: EvidenceMethod,
    pub certificate: Option<Certificate>,
    pub counterexample: Option<Certificate>,
    pub assumptions: Vec<String>,
    pub references: Vec<MathReference>,
    pub metadata: EvidenceMetadata,
}

fn definition(property: PropertyId) -> MathematicalDefinition {
    let (name, formula, explanation) = match property {
        PropertyId::B => (
            "Bounded",
            r"\forall p\in P,\exists k_p:\forall M\in R(M_0), M(p)\le k_p",
            "Cada lugar possui um limite finito em todas as marcações alcançáveis.",
        ),
        PropertyId::Dst => (
            "Dead State",
            r"\exists M\in R(M_0): Enabled(M)=\varnothing",
            "Existe uma marcação alcançável sem transições habilitadas.",
        ),
        PropertyId::Dtr => (
            "Dead Transition",
            r"\exists t\in T:\forall M\in R(M_0),\neg M[t\rangle",
            "Existe uma transição que nunca é habilitada.",
        ),
        PropertyId::Rev => (
            "Reversibility",
            r"\forall M\in R(M_0): M\rightarrow^*M_0",
            "Toda marcação alcançável retorna à marcação inicial.",
        ),
        PropertyId::L => (
            "Liveness",
            r"\forall t\in T,\forall M\in R(M_0),\exists M'\in R(M):M'[t\rangle",
            "Toda transição pode voltar a ser habilitada a partir de qualquer estado.",
        ),
        PropertyId::Ls => (
            "Live and Safe",
            r"L\land Safe",
            "A rede é viva e segura simultaneamente.",
        ),
        PropertyId::Dcf => (
            "Dynamic Conflict Free",
            r"\forall M\in R(M_0):\neg Conflict(M)",
            "Nenhuma marcação alcançável possui conflito dinâmico.",
        ),
        PropertyId::Ord => (
            "Ordinary",
            r"\forall f\in F: V(f)=1",
            "Todos os arcos têm peso unitário.",
        ),
        PropertyId::Hom => (
            "Homogeneous",
            r"\forall p,\forall t_1,t_2\in p^\bullet: V(p,t_1)=V(p,t_2)",
            "Arcos de saída de cada lugar têm o mesmo peso.",
        ),
        PropertyId::Con => (
            "Connected",
            r"\forall x,y\in P\cup T:x(F\cup F^{-1})^*y",
            "O grafo estrutural subjacente é conectado.",
        ),
        PropertyId::Sc => (
            "Strongly Connected",
            r"\forall x,y\in P\cup T:xF^*y",
            "Todo nó estrutural alcança todo outro nó.",
        ),
        PropertyId::Pur => (
            "Pure",
            r"\forall t:{}^\bullet t\cap t^\bullet=\varnothing",
            "Nenhum lugar é simultaneamente pré e pós-lugar da mesma transição.",
        ),
        PropertyId::Scf => (
            "Static Conflict Free",
            r"\forall p:|p^\bullet|\le 1",
            "Nenhum lugar possui mais de uma transição de saída.",
        ),
        PropertyId::Mg => (
            "Marked Graph",
            r"\forall p:|{}^\bullet p|=|p^\bullet|=1",
            "Cada lugar tem exatamente uma entrada e uma saída.",
        ),
        PropertyId::Fc => (
            "Free Choice",
            r"t,t'\in p^\bullet\Rightarrow{}^\bullet t={}^\bullet t'={p}",
            "Escolhas que compartilham lugar têm pré-conjunto unitário.",
        ),
        PropertyId::Efc => (
            "Extended Free Choice",
            r"{}^\bullet t_1\cap{}^\bullet t_2\ne\varnothing\Rightarrow{}^\bullet t_1={}^\bullet t_2",
            "Transições com pré-conjunto compartilhado têm pré-conjuntos iguais.",
        ),
        PropertyId::PInvariants => (
            "P-Invariants",
            r"y^TC=0",
            "Os vetores exibidos são P-semifluxos verificados pela matriz de incidência.",
        ),
        PropertyId::TInvariants => (
            "T-Invariants",
            r"Cx=0",
            "Os vetores exibidos são T-semifluxos verificados pela matriz de incidência.",
        ),
        PropertyId::Cpi => (
            "CPI",
            r"\bigcup_y supp(y)=P",
            "Todos os lugares são cobertos por P-semifluxos positivos.",
        ),
        PropertyId::Cti => (
            "CTI",
            r"\bigcup_x supp(x)=T",
            "Todas as transições são cobertas por T-semifluxos positivos.",
        ),
        PropertyId::Csv => (
            "CSV",
            r"\exists y>0:y^TC=0",
            "Existe um P-invariante estritamente positivo.",
        ),
        PropertyId::Sb => (
            "Structurally Bounded",
            r"\exists y\ge 0, y\ne0: C^Ty\le0",
            "A limitação estrutural é certificada por CPI/CSV ou pelo certificado de Murata.",
        ),
    };
    MathematicalDefinition {
        name: name.into(),
        formula_latex: formula.into(),
        explanation: explanation.into(),
    }
}

fn reference(method: EvidenceMethod) -> MathReference {
    MathReference {
        author: "Peter H. Starke".into(),
        title: "Analyse von Petri-Netz-Modellen".into(),
        year: None,
        page: None,
        definition: Some(format!("Método: {:?}", method)),
    }
}

fn proof_kind(result: Option<bool>, status: EvidenceStatus) -> ProofKind {
    match (result, status) {
        (Some(true), EvidenceStatus::Proven) => ProofKind::Proof,
        (Some(false), EvidenceStatus::Disproven) => ProofKind::Counterproof,
        (_, EvidenceStatus::Inconclusive) => ProofKind::Inconclusive,
        _ => ProofKind::AlgebraicCertificate,
    }
}

fn default_proof(
    property: PropertyId,
    result: Option<bool>,
    status: EvidenceStatus,
    certificate: Option<&Certificate>,
    counterexample: Option<&Certificate>,
) -> MathematicalCertificate {
    let selected = certificate.or(counterexample);
    let conclusion = match result {
        Some(true) => format!("{} = TRUE", definition(property).name),
        Some(false) => format!("{} = FALSE", definition(property).name),
        None => format!("{} permanece INCONCLUSIVO", definition(property).name),
    };
    MathematicalCertificate {
        kind: proof_kind(result, status),
        proposition: definition(property).formula_latex,
        assumptions: vec![
            "A conclusão é restrita ao espaço de estados informado pelo método.".into(),
        ],
        facts: selected
            .map(|item| {
                vec![ProofFact {
                    label: "Artefato verificado".into(),
                    value: item.summary(),
                    formula_latex: None,
                }]
            })
            .unwrap_or_default(),
        derivation: vec![ProofStep {
            text: match status {
                EvidenceStatus::Proven => {
                    "O certificado satisfaz a definição da propriedade.".into()
                }
                EvidenceStatus::Disproven => {
                    "O contraexemplo viola a definição da propriedade.".into()
                }
                EvidenceStatus::Inconclusive => {
                    "Os dados disponíveis não permitem concluir a propriedade.".into()
                }
            },
            formula_latex: None,
        }],
        conclusion,
        completeness: "A completude deve ser lida junto da proveniência do espaço analisado."
            .into(),
        tables: Vec::new(),
    }
}

fn evidence(
    property: PropertyId,
    _result: Option<bool>,
    method: EvidenceMethod,
    certificate: Option<Certificate>,
    counterexample: Option<Certificate>,
    metadata: EvidenceMetadata,
) -> MathematicalEvidence {
    let status = if certificate.is_some() {
        EvidenceStatus::Proven
    } else if counterexample.is_some() {
        EvidenceStatus::Disproven
    } else {
        EvidenceStatus::Inconclusive
    };
    MathematicalEvidence {
        property,
        sequence: None,
        result: _result,
        status,
        definition: definition(property),
        proof: default_proof(
            property,
            _result,
            status,
            certificate.as_ref(),
            counterexample.as_ref(),
        ),
        method: method.clone(),
        certificate,
        counterexample,
        assumptions: Vec::new(),
        references: vec![reference(method)],
        metadata,
    }
}

fn structural_meta() -> EvidenceMetadata {
    EvidenceMetadata {
        analyzer_version: "0.1.0".into(),
        algorithm: "Structural topology analysis".into(),
        exact_state_space: false,
        node_count: None,
        edge_count: None,
    }
}

fn structural_value(properties: &StructuralProperties, id: PropertyId) -> bool {
    match id {
        PropertyId::Ord => properties.is_ordinary,
        PropertyId::Hom => properties.is_homogeneous,
        PropertyId::Con => properties.is_connected,
        PropertyId::Pur => properties.is_pure,
        PropertyId::Scf => properties.is_static_conflict_free,
        PropertyId::Mg => properties.is_marked_graph,
        PropertyId::Fc => properties.is_free_choice,
        PropertyId::Efc => properties.is_extended_free_choice,
        _ => false,
    }
}

fn structural_details(net: &PetriNet, id: PropertyId, value: bool) -> StructuralCertificate {
    let mut details = Vec::new();
    let mut counterexample = None;
    match id {
        PropertyId::Ord => {
            let bad: Vec<_> = net
                .arcs()
                .iter()
                .filter(|arc| arc.weight != 1)
                .collect();
            details.push(format!(
                "{} arcos; {} arcos com peso diferente de 1",
                net.arcs().len(),
                bad.len()
            ));
            counterexample = bad.first().map(|arc| {
                let description = match (arc.source, arc.target) {
                    (ArcEndpoint::Place(place), ArcEndpoint::Transition(transition)) => format!(
                        "no arco do lugar {} para a transição {}",
                        place_name(net, place.0 as usize),
                        net.transitions()
                            .get(transition.0 as usize)
                            .map(|item| item.name.as_str())
                            .unwrap_or("t?")
                    ),
                    (ArcEndpoint::Transition(transition), ArcEndpoint::Place(place)) => format!(
                        "no arco da transição {} para o lugar {}",
                        net.transitions()
                            .get(transition.0 as usize)
                            .map(|item| item.name.as_str())
                            .unwrap_or("t?"),
                        place_name(net, place.0 as usize)
                    ),
                    _ => "em um arco".to_string(),
                };
                format!("peso {} {}", arc.weight, description)
            });
        }
        PropertyId::Pur => {
            for t in net.transitions() {
                let pre: HashSet<_> = net.preset(t.id).iter().map(|(p, _)| p.0).collect();
                let post: HashSet<_> = net.postset(t.id).iter().map(|(p, _)| p.0).collect();
                let overlap: Vec<_> = pre.intersection(&post).copied().collect();
                if !overlap.is_empty() {
                    let names = overlap
                        .iter()
                        .map(|id| place_name(net, *id as usize))
                        .collect::<Vec<_>>();
                    counterexample = Some(format!(
                        "{} intersection = {{{}}}",
                        t.name,
                        names.join(", ")
                    ));
                }
            }
            details.push(format!("{} transições verificadas", net.transition_count()));
        }
        PropertyId::Scf => {
            for p in net.places() {
                let outs = net
                    .transitions()
                    .iter()
                    .filter(|t| net.preset(t.id).iter().any(|(x, _)| *x == p.id))
                    .count();
                if outs > 1 {
                    counterexample = Some(format!("{} possui {} saídas", p.name, outs));
                }
            }
            details.push("grau de saída de todos os lugares verificado".into());
        }
        PropertyId::Mg => {
            for p in net.places() {
                let ins = net
                    .transitions()
                    .iter()
                    .filter(|t| net.postset(t.id).iter().any(|(x, _)| *x == p.id))
                    .count();
                let outs = net
                    .transitions()
                    .iter()
                    .filter(|t| net.preset(t.id).iter().any(|(x, _)| *x == p.id))
                    .count();
                details.push(format!("{}: in={} out={}", p.name, ins, outs));
                if ins != 1 || outs != 1 {
                    counterexample = Some(details.last().unwrap().clone());
                }
            }
        }
        _ => details.push(if value {
            "todos os elementos satisfazem o predicado".into()
        } else {
            "foi encontrado elemento que viola o predicado".into()
        }),
    }
    StructuralCertificate {
        property: id,
        details,
        counterexample,
    }
}

fn structural_strongly_connected(net: &PetriNet) -> bool {
    let n = net.place_count() + net.transition_count();
    if n == 0 {
        return true;
    }
    let mut adj = vec![Vec::new(); n];
    let mut rev = vec![Vec::new(); n];
    for arc in net.arcs() {
        let (a, b) = match (arc.source, arc.target) {
            (ArcEndpoint::Place(p), ArcEndpoint::Transition(t)) => {
                (p.0 as usize, net.place_count() + t.0 as usize)
            }
            (ArcEndpoint::Transition(t), ArcEndpoint::Place(p)) => {
                (net.place_count() + t.0 as usize, p.0 as usize)
            }
            _ => continue,
        };
        adj[a].push(b);
        rev[b].push(a);
    }
    fn reach(start: usize, graph: &[Vec<usize>]) -> usize {
        let mut seen = vec![false; graph.len()];
        let mut q = VecDeque::from([start]);
        seen[start] = true;
        while let Some(v) = q.pop_front() {
            for &u in &graph[v] {
                if !seen[u] {
                    seen[u] = true;
                    q.push_back(u)
                }
            }
        }
        seen.into_iter().filter(|x| *x).count()
    }
    reach(0, &adj) == n && reach(0, &rev) == n
}

pub fn build_structural_evidence(
    net: &PetriNet,
    properties: &StructuralProperties,
) -> Vec<MathematicalEvidence> {
    let ids = [
        PropertyId::Ord,
        PropertyId::Hom,
        PropertyId::Con,
        PropertyId::Sc,
        PropertyId::Pur,
        PropertyId::Scf,
        PropertyId::Mg,
        PropertyId::Fc,
        PropertyId::Efc,
    ];
    ids.into_iter()
        .map(|id| {
            let value = if id == PropertyId::Sc {
                structural_strongly_connected(net)
            } else {
                structural_value(properties, id)
            };
            let cert = Certificate::Structural(structural_details(net, id, value));
            let (c, x) = if value {
                (Some(cert), None)
            } else {
                (None, Some(cert))
            };
            let mut item = evidence(
                id,
                Some(value),
                EvidenceMethod::StructuralTopology,
                c,
                x,
                structural_meta(),
            );
            let details = match item.certificate.as_ref().or(item.counterexample.as_ref()) {
                Some(Certificate::Structural(cert)) => cert.details.clone(),
                _ => Vec::new(),
            };
            item.proof = MathematicalCertificate {
                kind: if value { ProofKind::Proof } else { ProofKind::Counterproof },
                proposition: item.definition.formula_latex.clone(),
                assumptions: vec!["A propriedade é estrutural e foi verificada diretamente na rede, sem usar o grafo de cobertura.".into()],
                facts: details.into_iter().map(|detail| ProofFact { label: "Verificação estrutural".into(), value: detail, formula_latex: None }).collect(),
                derivation: vec![ProofStep {
                    text: if value { "Todos os elementos relevantes satisfazem o predicado estrutural.".into() } else { "Foi encontrado um elemento que viola o predicado estrutural.".into() },
                    formula_latex: None,
                }],
                conclusion: format!("{} = {}", item.definition.name, if value { "TRUE" } else { "FALSE" }),
                completeness: "Todos os elementos da rede relevantes para esta definição foram verificados.".into(),
                tables: vec![structural_proof_table(net, id)],
            };
            item
        })
        .collect()
}

fn structural_node_name(net: &PetriNet, node: usize) -> String {
    if node < net.place_count() {
        place_name(net, node)
    } else {
        transition_name(net, node - net.place_count())
    }
}

fn structural_node_index(endpoint: ArcEndpoint, place_count: usize) -> usize {
    match endpoint {
        ArcEndpoint::Place(place) => place.0 as usize,
        ArcEndpoint::Transition(transition) => place_count + transition.0 as usize,
    }
}

fn structural_adjacencies(net: &PetriNet, directed: bool) -> (Vec<Vec<usize>>, Vec<Vec<usize>>) {
    let node_count = net.place_count() + net.transition_count();
    let mut forward = vec![Vec::new(); node_count];
    let mut reverse = vec![Vec::new(); node_count];
    for arc in net.arcs() {
        let source = structural_node_index(arc.source, net.place_count());
        let target = structural_node_index(arc.target, net.place_count());
        forward[source].push(target);
        reverse[target].push(source);
        if !directed {
            forward[target].push(source);
            reverse[source].push(target);
        }
    }
    (forward, reverse)
}

fn reachable_nodes(start: usize, adjacency: &[Vec<usize>]) -> HashSet<usize> {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([start]);
    seen.insert(start);
    while let Some(node) = queue.pop_front() {
        for &next in &adjacency[node] {
            if seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    seen
}

fn structural_proof_table(net: &PetriNet, property: PropertyId) -> ProofTable {
    let pass = "✓".to_string();
    let fail = "✗".to_string();
    let (title, columns, rows) = match property {
        PropertyId::Ord => (
            "Verificação dos pesos dos arcos",
            vec!["Origem", "Destino", "Peso", "Peso unitário"],
            net.arcs().iter().map(|arc| {
                let unit = if arc.weight == 1 { &pass } else { &fail };
                vec![
                    structural_node_name(net, structural_node_index(arc.source, net.place_count())),
                    structural_node_name(net, structural_node_index(arc.target, net.place_count())),
                    arc.weight.to_string(),
                    unit.clone(),
                ]
            }).collect(),
        ),
        PropertyId::Hom => (
            "Pesos dos arcos de saída por lugar",
            vec!["Lugar", "Transições de saída e pesos", "Pesos iguais"],
            net.places().iter().map(|place| {
                let outgoing: Vec<_> = net.arcs().iter().filter_map(|arc| match (arc.source, arc.target) {
                    (ArcEndpoint::Place(source), ArcEndpoint::Transition(target)) if source == place.id => Some((target, arc.weight)),
                    _ => None,
                }).collect();
                let weights: HashSet<_> = outgoing.iter().map(|(_, weight)| *weight).collect();
                let arcs = if outgoing.is_empty() { "∅".into() } else {
                    outgoing.iter().map(|(transition, weight)| format!("{}: {}", transition_name(net, transition.0 as usize), weight)).collect::<Vec<_>>().join(", ")
                };
                vec![place.name.clone(), arcs, if weights.len() <= 1 { pass.clone() } else { fail.clone() }]
            }).collect(),
        ),
        PropertyId::Con => {
            let (adjacency, _) = structural_adjacencies(net, false);
            let mut assigned = HashSet::new();
            let mut components = Vec::new();
            for node in 0..adjacency.len() {
                if assigned.contains(&node) { continue; }
                let component = reachable_nodes(node, &adjacency);
                assigned.extend(component.iter().copied());
                components.push(component.into_iter().collect::<Vec<_>>());
            }
            ("Componentes conexos", vec!["Componente", "Nós da rede"], components.iter().enumerate().map(|(index, component)| vec![
                (index + 1).to_string(),
                component.iter().map(|node| structural_node_name(net, *node)).collect::<Vec<_>>().join(", "),
            ]).collect())
        },
        PropertyId::Sc => {
            let (forward, reverse) = structural_adjacencies(net, true);
            let from_root = if forward.is_empty() { HashSet::new() } else { reachable_nodes(0, &forward) };
            let to_root = if reverse.is_empty() { HashSet::new() } else { reachable_nodes(0, &reverse) };
            ("Alcançabilidade a partir do nó de referência", vec!["Nó", "Alcançável a partir da referência", "Alcança a referência", "Fortemente conectado"],
                (0..forward.len()).map(|node| {
                    let a = from_root.contains(&node);
                    let b = to_root.contains(&node);
                    vec![structural_node_name(net, node), if a { pass.clone() } else { fail.clone() }, if b { pass.clone() } else { fail.clone() }, if a && b { pass.clone() } else { fail.clone() }]
                }).collect())
        },
        PropertyId::Pur => (
            "Interseção entre pré e pós-lugares",
            vec!["Transição", "Lugares compartilhados", "Puro"],
            net.transitions().iter().map(|transition| {
                let pre: HashSet<_> = net.preset(transition.id).iter().map(|(place, _)| place.0).collect();
                let post: HashSet<_> = net.postset(transition.id).iter().map(|(place, _)| place.0).collect();
                let shared: Vec<_> = pre.intersection(&post).copied().collect();
                vec![transition.name.clone(), if shared.is_empty() { "∅".into() } else { shared.iter().map(|place| place_name(net, *place as usize)).collect::<Vec<_>>().join(", ") }, if shared.is_empty() { pass.clone() } else { fail.clone() }]
            }).collect(),
        ),
        PropertyId::Scf => (
            "Transições de saída por lugar",
            vec!["Lugar", "Transições que consomem", "Quantidade", "Sem conflito estático"],
            net.places().iter().map(|place| {
                let outgoing: Vec<_> = net.arcs().iter().filter_map(|arc| match (arc.source, arc.target) {
                    (ArcEndpoint::Place(source), ArcEndpoint::Transition(target)) if source == place.id => Some(transition_name(net, target.0 as usize)),
                    _ => None,
                }).collect();
                vec![place.name.clone(), if outgoing.is_empty() { "∅".into() } else { outgoing.join(", ") }, outgoing.len().to_string(), if outgoing.len() <= 1 { pass.clone() } else { fail.clone() }]
            }).collect(),
        ),
        PropertyId::Mg => (
            "Entradas e saídas por lugar",
            vec!["Lugar", "Transições de entrada", "Transições de saída", "Grafo marcado"],
            net.places().iter().map(|place| {
                let incoming: Vec<_> = net.arcs().iter().filter_map(|arc| match (arc.source, arc.target) {
                    (ArcEndpoint::Transition(source), ArcEndpoint::Place(target)) if target == place.id => Some(transition_name(net, source.0 as usize)),
                    _ => None,
                }).collect();
                let outgoing: Vec<_> = net.arcs().iter().filter_map(|arc| match (arc.source, arc.target) {
                    (ArcEndpoint::Place(source), ArcEndpoint::Transition(target)) if source == place.id => Some(transition_name(net, target.0 as usize)),
                    _ => None,
                }).collect();
                let good = incoming.len() == 1 && outgoing.len() == 1;
                vec![place.name.clone(), if incoming.is_empty() { "∅".into() } else { incoming.join(", ") }, if outgoing.is_empty() { "∅".into() } else { outgoing.join(", ") }, if good { pass.clone() } else { fail.clone() }]
            }).collect(),
        ),
        PropertyId::Fc | PropertyId::Efc => {
            let mut rows = Vec::new();
            for place in net.places() {
                let outgoing: Vec<_> = net.arcs().iter().filter_map(|arc| match (arc.source, arc.target) {
                    (ArcEndpoint::Place(source), ArcEndpoint::Transition(target)) if source == place.id => Some(target),
                    _ => None,
                }).collect();
                if outgoing.len() < 2 { continue; }
                for i in 0..outgoing.len() {
                    for j in (i + 1)..outgoing.len() {
                        let first = outgoing[i];
                        let second = outgoing[j];
                        let first_pre: Vec<_> = net.preset(first).iter().map(|(p, _)| place_name(net, p.0 as usize)).collect();
                        let second_pre: Vec<_> = net.preset(second).iter().map(|(p, _)| place_name(net, p.0 as usize)).collect();
                        let good = if property == PropertyId::Fc {
                            net.preset(first).len() == 1 && net.preset(first)[0].0 == place.id
                                && net.preset(second).len() == 1 && net.preset(second)[0].0 == place.id
                        } else {
                            let first_set: HashSet<_> = net.preset(first).iter().map(|(p, _)| p.0).collect();
                            let second_set: HashSet<_> = net.preset(second).iter().map(|(p, _)| p.0).collect();
                            first_set == second_set
                        };
                        rows.push(vec![
                            place.name.clone(),
                            transition_name(net, first.0 as usize),
                            first_pre.join(", "),
                            transition_name(net, second.0 as usize),
                            second_pre.join(", "),
                            if good { pass.clone() } else { fail.clone() },
                        ]);
                    }
                }
            }
            if rows.is_empty() {
                rows.push(vec!["—".into(), "Nenhum par com pré-lugar compartilhado".into(), "—".into(), "—".into(), "—".into(), pass.clone()]);
            }
            let title = if property == PropertyId::Fc { "Escolhas livres por lugar compartilhado" } else { "Pré-conjuntos das transições que compartilham lugar" };
            (title, vec!["Lugar compartilhado", "Transição", "Pré-conjunto", "Transição comparada", "Pré-conjunto comparado", "Condição satisfeita"], rows)
        },
        _ => ("Verificação estrutural", vec!["Elemento", "Resultado"], Vec::new()),
    };
    ProofTable { title: title.into(), columns: columns.into_iter().map(str::to_string).collect(), rows }
}

fn token_text(t: &TokenValue) -> String {
    match t {
        TokenValue::Finite(n) => n.to_string(),
        TokenValue::Exact(n) => n.to_string(),
        TokenValue::Omega => "ω".into(),
    }
}

fn place_name(net: &PetriNet, id: usize) -> String {
    net.places()
        .get(id)
        .map(|place| place.name.clone())
        .unwrap_or_else(|| format!("p{}", id))
}

fn transition_name(net: &PetriNet, id: usize) -> String {
    net.transitions()
        .get(id)
        .map(|transition| transition.name.clone())
        .unwrap_or_else(|| format!("t{}", id))
}

fn marking_text(m: &Marking) -> Vec<String> {
    m.tokens.iter().map(token_text).collect()
}
fn path_witness_between(graph: &ReachabilityGraph, start: usize, end: usize) -> FiringWitness {
    let nodes = graph.bfs_path(start, end).unwrap_or_else(|| vec![start]);
    let mut transitions = Vec::new();
    let mut markings = Vec::new();
    for &n in &nodes {
        markings.push(marking_text(&graph.nodes[n].marking));
    }
    for pair in nodes.windows(2) {
        transitions.push(
            graph.edge_adjacency[pair[0]]
                .iter()
                .find(|(target, _)| target.0 as usize == pair[1])
                .map(|(_, t)| t.0 as usize)
                .unwrap_or(usize::MAX),
        );
    }
    FiringWitness {
        start: nodes[0],
        transitions,
        markings,
        end: *nodes.last().unwrap(),
    }
}

fn path_witness(graph: &ReachabilityGraph, node: usize) -> FiringWitness {
    path_witness_between(graph, graph.initial_node.0 as usize, node)
}
fn graph_meta(graph: &ReachabilityGraph, algorithm: &str) -> EvidenceMetadata {
    EvidenceMetadata {
        analyzer_version: "0.1.0".into(),
        algorithm: algorithm.into(),
        exact_state_space: graph.is_exact(),
        node_count: Some(graph.node_count()),
        edge_count: Some(graph.edge_count()),
    }
}

pub fn bounded_evidence(
    graph: Option<&ReachabilityGraph>,
    coverability: Option<&CoverabilityGraph>,
) -> MathematicalEvidence {
    if let Some(g) = graph.filter(|g| g.is_exact()) {
        let bounds: Vec<String> = (0..g.net.place_count())
            .map(|p| {
                g.nodes
                    .iter()
                    .filter_map(|n| n.marking.tokens.get(p).and_then(|t| t.as_biguint()))
                    .max()
                    .map(|x| x.to_string())
                    .unwrap_or_else(|| "0".into())
            })
            .collect();
        let cert = Certificate::Bounded(BoundedCertificate {
            state_count: g.node_count(),
            place_bounds: bounds.clone(),
            exact: true,
        });
        let mut item = evidence(
            PropertyId::B,
            Some(true),
            EvidenceMethod::ReachabilityGraph,
            Some(cert),
            None,
            graph_meta(g, "Reachability BFS"),
        );
        item.proof = MathematicalCertificate {
            kind: ProofKind::Proof,
            proposition: item.definition.formula_latex.clone(),
            assumptions: vec!["O grafo de alcançabilidade é completo e exato.".into()],
            facts: vec![
                ProofFact { label: "Espaço analisado".into(), value: format!("{} estados", g.node_count()), formula_latex: Some(r"|R(M_0)|".into()) },
                ProofFact { label: "Limites observados por lugar".into(), value: bounds.join(", "), formula_latex: Some(r"k=(k_{p_1},\ldots,k_{p_n})".into()) },
            ],
            derivation: vec![
                ProofStep { text: "Em cada lugar foi tomado o maior número de tokens observado no grafo completo.".into(), formula_latex: Some(r"k_p=\max_{M\in R(M_0)}M(p)".into()) },
                ProofStep { text: "Nenhuma marcação enumerada excede o vetor de limites.".into(), formula_latex: Some(r"\forall M\in R(M_0),\ M\le k".into()) },
            ],
            conclusion: "B(N,M₀) = TRUE".into(),
            completeness: format!("Os {} estados alcançáveis foram enumerados.", g.node_count()),
            tables: vec![ProofTable {
                title: "Máximos observados por lugar".into(),
                columns: vec!["Lugar".into(), "Máximo observado".into(), "Marcação testemunha".into(), "Limite kₚ".into()],
                rows: bounds.iter().enumerate().map(|(p, bound)| {
                    let witness = g.nodes.iter().find(|node| {
                        node.marking.tokens.get(p).and_then(|token| token.as_biguint()).map(|value| value.to_string()).as_deref() == Some(bound.as_str())
                    });
                    vec![
                        place_name(&g.net, p),
                        bound.clone(),
                        witness.map(|node| format!("M{} = [{}]", node.id.0, marking_text(&node.marking).join(", "))).unwrap_or_else(|| "—".into()),
                        bound.clone(),
                    ]
                }).collect(),
            }],
        };
        return item;
    }
    if let Some(c) = coverability {
        if c.bounded_status() == Some(true) {
            let bounds: Vec<_> = (0..c.net.place_count()).map(|place| {
                c.nodes.iter().filter_map(|node| node.marking.tokens.get(place).and_then(TokenValue::as_biguint)).max().map(|value| value.to_string()).unwrap_or_else(|| "0".into())
            }).collect();
            let certificate = Certificate::Bounded(BoundedCertificate { state_count: c.node_count(), place_bounds: bounds.clone(), exact: false });
            let mut item = evidence(
                PropertyId::B,
                Some(true),
                EvidenceMethod::KarpMillerCoverability,
                Some(certificate),
                None,
                EvidenceMetadata { analyzer_version: "0.1.0".into(), algorithm: "Karp-Miller coverability tree".into(), exact_state_space: false, node_count: Some(c.node_count()), edge_count: Some(c.edge_count()) },
            );
            item.proof = MathematicalCertificate {
                kind: ProofKind::Proof,
                proposition: item.definition.formula_latex.clone(),
                assumptions: vec!["A construção da árvore de cobertura certifica exaustivamente o resultado de limitação.".into()],
                facts: vec![ProofFact { label: "Árvore de cobertura".into(), value: format!("{} nós; nenhum lugar recebeu ω", c.node_count()), formula_latex: None }],
                derivation: vec![ProofStep { text: "A árvore completa terminou sem ω; os máximos finitos listados limitam cada lugar.".into(), formula_latex: Some(r"\forall p\in P,\exists k_p<\infty".into()) }],
                conclusion: "B(N,M₀) = TRUE".into(),
                completeness: "A construção Karp–Miller encerrou com prova de limitação e sem nós com ω.".into(),
                tables: vec![ProofTable {
                    title: "Máximos por lugar na árvore de cobertura".into(),
                    columns: vec!["Lugar".into(), "Máximo".into(), "Nó testemunha".into(), "Limite".into()],
                    rows: bounds.iter().enumerate().map(|(place, bound)| {
                        let witness = c.nodes.iter().find(|node| node.marking.tokens.get(place).and_then(TokenValue::as_biguint).map(|value| value.to_string()).as_deref() == Some(bound.as_str()));
                        vec![place_name(&c.net, place), bound.clone(), witness.map(|node| format!("M{} = [{}]", node.id.0, marking_text(&node.marking).join(", "))).unwrap_or_else(|| "—".into()), bound.clone()]
                    }).collect(),
                }],
            };
            return item;
        }
        if let Some(node) = if c.bounded_status() == Some(false) { c.nodes.iter().find(|n| n.has_omega) } else { None } {
            let cert = Certificate::Omega(OmegaCertificate {
                node: node.id.0 as usize,
                marking: marking_text(&node.marking),
                path: c
                    .get_path_to_root(node.id)
                    .into_iter()
                    .map(|n| n.0 as usize)
                    .collect(),
            });
            let mut item = evidence(
                PropertyId::B,
                Some(false),
                EvidenceMethod::KarpMillerCoverability,
                None,
                Some(cert.clone()),
                EvidenceMetadata {
                    analyzer_version: "0.1.0".into(),
                    algorithm: "Karp-Miller".into(),
                    exact_state_space: false,
                    node_count: Some(c.node_count()),
                    edge_count: Some(c.edge_count()),
                },
            );
            let mut path = c.get_path_to_root(node.id);
            path.push(node.id);
            let omega_places: Vec<_> = node.marking.tokens.iter().enumerate().filter_map(|(place, value)| {
                matches!(value, TokenValue::Omega).then(|| place_name(&c.net, place))
            }).collect();
            let rows = path.iter().map(|path_node| {
                let current = &c.nodes[path_node.0 as usize];
                let via = c.parent.get(path_node).and_then(|parent| {
                    c.edge_adjacency.get(parent.0 as usize)?.iter().find(|(target, _)| target == path_node).map(|(_, transition)| transition_name(&c.net, transition.0 as usize))
                }).unwrap_or_else(|| "—".into());
                let omega: Vec<_> = current.marking.tokens.iter().enumerate().filter_map(|(place, value)| {
                    matches!(value, TokenValue::Omega).then(|| place_name(&c.net, place))
                }).collect();
                vec![
                    format!("M{}", current.id.0),
                    via,
                    marking_text(&current.marking).join(", "),
                    if omega.is_empty() { "—".into() } else { omega.join(", ") },
                ]
            }).collect();
            item.proof = MathematicalCertificate {
                kind: ProofKind::Counterproof,
                proposition: item.definition.formula_latex.clone(),
                assumptions: vec!["A árvore de cobertura usa aceleração Karp–Miller e cobre todos os comportamentos da rede.".into()],
                facts: vec![ProofFact {
                    label: "Lugares sem limite finito".into(),
                    value: if omega_places.is_empty() { "—".into() } else { omega_places.join(", ") },
                    formula_latex: Some("\\omega".into()),
                }],
                derivation: vec![ProofStep {
                    text: format!("O caminho até M{} contém aceleração para ω nos lugares listados.", node.id.0),
                    formula_latex: Some(r"\exists p\in P:\ M(p)=\omega".into()),
                }],
                conclusion: "B(N,M₀) = FALSE".into(),
                completeness: "A árvore de cobertura fornece um testemunho de crescimento ilimitado para cada lugar com ω.".into(),
                tables: vec![ProofTable {
                    title: "Caminho até a marcação com ω".into(),
                    columns: vec!["Nó".into(), "Transição disparada".into(), "Marcação".into(), "Lugares com ω".into()],
                    rows,
                }],
            };
            return item;
        }
    }
    let mut item = evidence(
        PropertyId::B,
        None,
        EvidenceMethod::ReachabilityGraph,
        None,
        None,
        EvidenceMetadata {
            analyzer_version: "0.1.0".into(),
            algorithm: "Espaço de estados não exato ou incompleto".into(),
            exact_state_space: false,
            node_count: None,
            edge_count: None,
        },
    );
    item.proof.facts.push(ProofFact {
        label: "Dados necessários".into(),
        value: if coverability.is_some() {
            "A árvore disponível não contém um testemunho de ω ativo nem prova completa de limitação.".into()
        } else {
            "Gere um grafo completo ou uma árvore de cobertura com conclusão de limitação.".into()
        },
        formula_latex: None,
    });
    item.proof.completeness = "Os dados atuais não certificam limitação nem crescimento ilimitado.".into();
    item
}

pub fn build_behavioral_evidence(
    graph: Option<&ReachabilityGraph>,
    coverability: Option<&CoverabilityGraph>,
) -> Vec<MathematicalEvidence> {
    let mut out = vec![bounded_evidence(graph, coverability)];
    let Some(g) = graph.filter(|x| x.is_exact()) else {
        for id in [
            PropertyId::Dst,
            PropertyId::Dtr,
            PropertyId::Rev,
            PropertyId::L,
            PropertyId::Ls,
            PropertyId::Dcf,
        ] {
            let mut item = evidence(
                id,
                None,
                EvidenceMethod::ReachabilityGraph,
                None,
                None,
                EvidenceMetadata {
                    analyzer_version: "0.1.0".into(),
                    algorithm: "Reachability Graph completo necessário".into(),
                    exact_state_space: false,
                    node_count: None,
                    edge_count: None,
                },
            );
            item.proof.facts = vec![ProofFact {
                label: "Dados necessários".into(),
                value: "É necessário gerar um grafo de alcançabilidade completo para verificar esta propriedade.".into(),
                formula_latex: None,
            }];
            item.proof.assumptions = vec!["Um grafo parcial não permite provar nem refutar propriedades universais sobre todas as marcações alcançáveis.".into()];
            item.proof.completeness = "Nenhum grafo completo e exato foi fornecido para esta análise.".into();
            out.push(item);
        }
        return out;
    };
    let terminal: Vec<_> = g
        .nodes
        .iter()
        .filter(|n| g.successors(n.id).is_empty())
        .collect();
    let dst_cert = terminal.first().map(|n| {
        Certificate::DeadState(DeadStateCertificate {
            node: n.id.0 as usize,
            marking: marking_text(&n.marking),
            path: path_witness(g, n.id.0 as usize).transitions,
            enabled_transitions: Vec::new(),
        })
    });
    let dst = dst_cert.is_some();
    let dst_certificate = if dst {
        dst_cert.clone()
    } else {
        Some(Certificate::Structural(StructuralCertificate {
            property: PropertyId::Dst,
            details: vec![format!(
                "RG completo: {}; estados terminais: 0",
                g.node_count()
            )],
            counterexample: None,
        }))
    };
    let mut dst_evidence = evidence(
        PropertyId::Dst,
        Some(dst),
        EvidenceMethod::ReachabilityGraph,
        dst_certificate,
        None,
        graph_meta(g, "Reachability BFS"),
    );
    let dst_rows = g
        .nodes
        .iter()
        .map(|node| {
            let enabled: Vec<_> = (0..g.net.transition_count())
                .filter(|t| g.net.is_enabled(TransitionId(*t as u32), &node.marking))
                .map(|t| transition_name(&g.net, t))
                .collect();
            vec![
                format!("M{}", node.id.0),
                marking_text(&node.marking).join(", "),
                if enabled.is_empty() {
                    "∅".into()
                } else {
                    enabled.join(", ")
                },
            ]
        })
        .collect();
    dst_evidence.proof = MathematicalCertificate {
        kind: if dst {
            ProofKind::Proof
        } else {
            ProofKind::Counterproof
        },
        proposition: dst_evidence.definition.formula_latex.clone(),
        assumptions: vec!["O grafo de alcançabilidade é completo e exato.".into()],
        facts: vec![ProofFact {
            label: "Estados terminais".into(),
            value: terminal.len().to_string(),
            formula_latex: Some(r"|\{M\in R(M_0)\mid Enabled(M)=\varnothing\}|".into()),
        }],
        derivation: if dst {
            vec![ProofStep {
                text: "Foi encontrada uma marcação alcançável sem transições habilitadas.".into(),
                formula_latex: Some(r"\exists M\in R(M_0):Enabled(M)=\varnothing".into()),
            }]
        } else {
            vec![ProofStep {
                text: "Cada marcação enumerada possui pelo menos uma transição habilitada.".into(),
                formula_latex: Some(r"\forall M\in R(M_0):Enabled(M)\ne\varnothing".into()),
            }]
        },
        conclusion: format!("DSt = {}", if dst { "TRUE" } else { "FALSE" }),
        completeness: format!(
            "{} marcações foram enumeradas e verificadas.",
            g.node_count()
        ),
        tables: vec![ProofTable {
            title: "Marcações e transições habilitadas".into(),
            columns: vec![
                "Marcação".into(),
                "Vetor".into(),
                "Transições habilitadas".into(),
            ],
            rows: dst_rows,
        }],
    };
    out.push(dst_evidence);
    let mut dead = Vec::new();
    for t in 0..g.net.transition_count() {
        let enabled: Vec<_> = g
            .nodes
            .iter()
            .filter(|n| g.net.is_enabled(TransitionId(t as u32), &n.marking))
            .map(|n| n.id.0 as usize)
            .collect();
        if enabled.is_empty() {
            dead.push((t, enabled));
        }
    }
    let dtr = !dead.is_empty();
    let dc = dead.first().map(|(t, e)| {
        Certificate::DeadTransition(DeadTransitionCertificate {
            transition: *t,
            enabled_nodes: e.clone(),
            state_count: g.node_count(),
        })
    });
    let dtr_certificate = if dtr {
        None
    } else {
        Some(Certificate::Structural(StructuralCertificate {
            property: PropertyId::Dtr,
            details: vec![format!(
                "RG completo: cada transição possui marcação habilitadora; {} estados",
                g.node_count()
            )],
            counterexample: None,
        }))
    };
    let mut dtr_evidence = evidence(
        PropertyId::Dtr,
        Some(dtr),
        EvidenceMethod::ReachabilityGraph,
        dtr_certificate,
        dc,
        graph_meta(g, "Reachability BFS"),
    );
    let dtr_rows: Vec<_> = (0..g.net.transition_count())
        .map(|t| {
            let enabled_nodes: Vec<_> = g
                .nodes
                .iter()
                .filter(|n| g.net.is_enabled(TransitionId(t as u32), &n.marking))
                .map(|n| format!("M{}", n.id.0))
                .collect();
            vec![
                transition_name(&g.net, t),
                if enabled_nodes.is_empty() {
                    "—".into()
                } else {
                    enabled_nodes.iter().map(|state| {
                        let index = state.trim_start_matches('M').parse::<usize>().unwrap_or(usize::MAX);
                        g.nodes.get(index).map(|node| format!("M{} [{}]", node.id.0, marking_text(&node.marking).join(", "))).unwrap_or_else(|| state.clone())
                    }).collect::<Vec<_>>().join("; ")
                },
                if enabled_nodes.is_empty() {
                    "✗".into()
                } else {
                    "✓".into()
                },
            ]
        })
        .collect();
    dtr_evidence.proof = MathematicalCertificate {
        kind: if dtr {
            ProofKind::Proof
        } else {
            ProofKind::Counterproof
        },
        proposition: dtr_evidence.definition.formula_latex.clone(),
        assumptions: vec!["O grafo de alcançabilidade é completo e exato.".into()],
        facts: vec![ProofFact {
            label: "Transições verificadas".into(),
            value: g.net.transition_count().to_string(),
            formula_latex: Some(r"|T|".into()),
        }],
        derivation: vec![ProofStep {
            text: if dtr {
                "Existe uma transição sem qualquer marcação habilitadora.".into()
            } else {
                "Cada transição possui ao menos uma marcação alcançável que a habilita.".into()
            },
            formula_latex: Some(if dtr {
                r"\exists t\in T,\ \forall M\in R(M_0):\neg M[t\rangle".into()
            } else {
                r"\forall t\in T,\ \exists M\in R(M_0):M[t\rangle".into()
            }),
        }],
        conclusion: format!("DTr = {}", if dtr { "TRUE" } else { "FALSE" }),
        completeness: format!(
            "Todas as {} transições foram verificadas contra as {} marcações.",
            g.net.transition_count(),
            g.node_count()
        ),
        tables: vec![ProofTable {
            title: "Witness por transição".into(),
            columns: vec![
                "Transição".into(),
                "Marcações habilitadoras".into(),
                "Habilitada".into(),
            ],
            rows: dtr_rows,
        }],
    };
    out.push(dtr_evidence);
    let initial = g.initial_node;
    let mut nonrev = None;
    for n in &g.nodes {
        if g.bfs_path(n.id.0 as usize, initial.0 as usize).is_none() {
            nonrev = Some(n.id.0 as usize);
            break;
        }
    }
    let rev = nonrev.is_none();
    let rc = Certificate::Reversibility(ReversibilityCertificate {
        state_count: g.node_count(),
        initial_node: initial.0 as usize,
        non_reversible_node: nonrev,
        path: nonrev.map(|n| path_witness(g, n)),
        return_paths: if rev {
            g.nodes
                .iter()
                .map(|node| path_witness_between(g, node.id.0 as usize, initial.0 as usize))
                .collect()
        } else {
            Vec::new()
        },
    });
    let mut reversibility = evidence(
        PropertyId::Rev,
        Some(rev),
        EvidenceMethod::ReachabilityGraph,
        if rev { Some(rc.clone()) } else { None },
        if rev { None } else { Some(rc) },
        graph_meta(g, "Reachability BFS"),
    );
    let returning = g
        .nodes
        .iter()
        .filter(|node| g.bfs_path(node.id.0 as usize, initial.0 as usize).is_some())
        .count();
    reversibility.proof = MathematicalCertificate {
        kind: if rev {
            ProofKind::Proof
        } else {
            ProofKind::Counterproof
        },
        proposition: reversibility.definition.formula_latex.clone(),
        assumptions: vec!["O grafo de alcançabilidade é completo e exato.".into()],
        facts: vec![
            ProofFact {
                label: "Estados alcançáveis".into(),
                value: g.node_count().to_string(),
                formula_latex: Some(r"|R(M_0)|".into()),
            },
            ProofFact {
                label: "Estados que alcançam M₀".into(),
                value: returning.to_string(),
                formula_latex: Some(r"|\{M\in R(M_0)\mid M\rightarrow^*M_0\}|".into()),
            },
            ProofFact {
                label: "Estados sem caminho de retorno".into(),
                value: (g.node_count() - returning).to_string(),
                formula_latex: None,
            },
        ],
        derivation: if rev {
            vec![ProofStep {
                text: "Todos os estados alcançáveis possuem caminho de retorno para M₀.".into(),
                formula_latex: Some(r"\forall M\in R(M_0):M\rightarrow^*M_0".into()),
            }]
        } else {
            vec![ProofStep {
                text: format!(
                    "O estado M{} é alcançável, mas não possui caminho de retorno para M₀.",
                    nonrev.unwrap()
                ),
                formula_latex: Some(r"\exists M\in R(M_0):M\not\rightarrow^*M_0".into()),
            }]
        },
        conclusion: format!("REV = {}", if rev { "TRUE" } else { "FALSE" }),
        completeness: format!(
            "{}/{} estados foram verificados no grafo completo.",
            g.node_count(),
            g.node_count()
        ),
        tables: if rev {
            vec![ProofTable {
                title: "Caminhos de retorno para M₀".into(),
                columns: vec!["Estado".into(), "Sequência de disparos".into()],
                rows: g
                    .nodes
                    .iter()
                    .map(|node| {
                        let witness =
                            path_witness_between(g, node.id.0 as usize, initial.0 as usize);
                        vec![
                            format!("M{} = [{}]", node.id.0, marking_text(&node.marking).join(", ")),
                            if witness.transitions.is_empty() {
                                "ε".into()
                            } else {
                                witness
                                    .transitions
                                    .iter()
                                    .map(|t| transition_name(&g.net, *t))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            },
                        ]
                    })
                    .collect(),
            }]
        } else {
            let target = nonrev.unwrap();
            let witness = path_witness(g, target);
            vec![ProofTable {
                title: "Marcação alcançável sem caminho de retorno".into(),
                columns: vec!["Marcação inicial".into(), "Sequência de disparos".into(), "Marcação sem retorno".into()],
                rows: vec![vec![
                    format!("M{} = [{}]", initial.0, marking_text(&g.nodes[initial.0 as usize].marking).join(", ")),
                    if witness.transitions.is_empty() { "ε".into() } else { witness.transitions.iter().map(|transition| transition_name(&g.net, *transition)).collect::<Vec<_>>().join(", ") },
                    format!("M{} = [{}]", target, marking_text(&g.nodes[target].marking).join(", ")),
                ]],
            }]
        },
    };
    out.push(reversibility);
    let mut liveness = Vec::new();
    for t in 0..g.net.transition_count() {
        let enabled: HashSet<_> = g
            .nodes
            .iter()
            .filter(|n| g.net.is_enabled(TransitionId(t as u32), &n.marking))
            .map(|n| n.id)
            .collect();
        let mut closure = enabled.clone();
        let mut q: VecDeque<_> = enabled.iter().copied().collect();
        while let Some(n) = q.pop_front() {
            for &p in g.predecessors(n) {
                if closure.insert(p) {
                    q.push_back(p)
                }
            }
        }
        liveness.push((t, enabled, closure));
    }
    let live = liveness.iter().all(|(_, _, closure)| closure.len() == g.node_count());
    let bad = liveness.iter().find(|(_, _, closure)| closure.len() != g.node_count());
    let per_transition: Vec<_> = liveness
        .iter()
        .map(|(t, enabled, closure)| LivenessTransitionCertificate {
            transition: *t,
            enabled_nodes: g.nodes.iter().filter(|node| enabled.contains(&node.id)).map(|node| node.id.0 as usize).collect(),
            predecessor_closure_size: closure.len(),
            state_space_size: g.node_count(),
            holds: closure.len() == g.node_count(),
        })
        .collect();
    let lc = bad.map(|(t, e, c)| {
        Certificate::Liveness(LivenessCertificate {
            transition: *t,
            enabled_nodes: e.iter().map(|n| n.0 as usize).collect(),
            predecessor_closure_size: c.len(),
            state_space_size: g.node_count(),
            counterexample_node: g.nodes.iter().find(|node| !c.contains(&node.id)).map(|node| node.id.0 as usize),
            per_transition: per_transition.clone(),
        })
    });
    let good = if live && !liveness.is_empty() {
        Some(Certificate::Liveness(LivenessCertificate {
            transition: 0,
            enabled_nodes: liveness
                .first()
                .map(|x| g.nodes.iter().filter(|node| x.1.contains(&node.id)).map(|node| node.id.0 as usize).collect())
                .unwrap_or_default(),
            predecessor_closure_size: g.node_count(),
            state_space_size: g.node_count(),
            counterexample_node: None,
            per_transition: per_transition.clone(),
        }))
    } else if live {
        Some(Certificate::Structural(StructuralCertificate {
            property: PropertyId::L,
            details: vec!["Rede sem transições: a condição universal é satisfeita vacuamente".into()],
            counterexample: None,
        }))
    } else {
        None
    };
    let mut liveness_evidence = evidence(
        PropertyId::L,
        Some(live),
        EvidenceMethod::ReachabilityGraph,
        good,
        lc,
        graph_meta(g, "Reachability BFS"),
    );
    liveness_evidence.proof = MathematicalCertificate {
        kind: if live {
            ProofKind::Proof
        } else {
            ProofKind::Counterproof
        },
        proposition: liveness_evidence.definition.formula_latex.clone(),
        assumptions: vec!["O grafo de alcançabilidade é completo e exato.".into()],
        facts: vec![ProofFact {
            label: "Estados alcançáveis".into(),
            value: g.node_count().to_string(),
            formula_latex: Some(r"|R(M_0)|".into()),
        }],
        derivation: vec![ProofStep {
            text: if live {
                "Para cada transição, o fecho de predecessores dos estados habilitadores cobre todos os estados alcançáveis.".into()
            } else {
                "Foi encontrada uma transição cujo fecho de predecessores não cobre todos os estados alcançáveis.".into()
            },
            formula_latex: Some(r"\forall t\in T:Pred^*(E_t)=R(M_0)".into()),
        }],
        conclusion: format!("L = {}", if live { "TRUE" } else { "FALSE" }),
        completeness: format!(
            "{} transições e {} estados foram verificados.",
            g.net.transition_count(),
            g.node_count()
        ),
        tables: vec![ProofTable {
            title: "Fechos de predecessores por transição".into(),
            columns: vec![
                "Transição".into(),
                "Estados habilitadores".into(),
                "Estados que alcançam habilitação".into(),
                "Estados sem caminho até habilitação".into(),
                "Resultado".into(),
            ],
            rows: liveness.iter().map(|(transition, enabled, closure)| {
                let closure_nodes: Vec<_> = g.nodes.iter().filter(|node| closure.contains(&node.id)).map(|node| format!("M{} [{}]", node.id.0, marking_text(&node.marking).join(", "))).collect();
                let missing_nodes: Vec<_> = g.nodes.iter().filter(|node| !closure.contains(&node.id)).map(|node| {
                    format!("M{} [{}]", node.id.0, marking_text(&node.marking).join(", "))
                }).collect();
                vec![
                    transition_name(&g.net, *transition),
                    if enabled.is_empty() { "∅".into() } else { g.nodes.iter().filter(|node| enabled.contains(&node.id)).map(|node| format!("M{} [{}]", node.id.0, marking_text(&node.marking).join(", "))).collect::<Vec<_>>().join("; ") },
                    if closure_nodes.is_empty() { "∅".into() } else { closure_nodes.join(", ") },
                    if missing_nodes.is_empty() { "∅".into() } else { missing_nodes.join("; ") },
                    if closure.len() == g.node_count() { "✓".into() } else { "✗".into() },
                ]
            }).collect(),
        }],
    };
    out.push(liveness_evidence);
    let safe = g.nodes.iter().all(|node| {
        node.marking.tokens.iter().all(|token| token.as_biguint().map(|value| value <= 1u32.into()).unwrap_or(false))
    });
    let ls = live && safe;
    let safety_rows: Vec<_> = (0..g.net.place_count()).map(|place| {
        let maximum = g.nodes.iter().filter_map(|node| node.marking.tokens.get(place).and_then(TokenValue::as_biguint)).max();
        let witness = maximum.as_ref().and_then(|maximum| g.nodes.iter().find(|node| node.marking.tokens.get(place).and_then(TokenValue::as_biguint).as_ref() == Some(maximum)));
        vec![
            place_name(&g.net, place),
            maximum.as_ref().map(ToString::to_string).unwrap_or_else(|| "—".into()),
            witness.map(|node| format!("M{} = [{}]", node.id.0, marking_text(&node.marking).join(", "))).unwrap_or_else(|| "—".into()),
            if maximum.as_ref().map(|value| value <= &1u32.into()).unwrap_or(false) { "✓".into() } else { "✗".into() },
        ]
    }).collect();
    let liveness_rows: Vec<_> = liveness.iter().map(|(transition, enabled, closure)| {
        let missing = g.nodes.iter().filter(|node| !closure.contains(&node.id)).map(|node| {
            format!("M{} [{}]", node.id.0, marking_text(&node.marking).join(", "))
        }).collect::<Vec<_>>();
        vec![
            transition_name(&g.net, *transition),
            if enabled.is_empty() { "∅".into() } else { g.nodes.iter().filter(|node| enabled.contains(&node.id)).map(|node| format!("M{}", node.id.0)).collect::<Vec<_>>().join(", ") },
            format!("{}/{}", closure.len(), g.node_count()),
            if missing.is_empty() { "∅".into() } else { missing.join("; ") },
            if closure.len() == g.node_count() { "✓".into() } else { "✗".into() },
        ]
    }).collect();
    let ls_counterexample = if !live {
        liveness.iter().find(|(_, _, closure)| closure.len() != g.node_count()).map(|(transition, _, closure)| {
            let state = g.nodes.iter().find(|node| !closure.contains(&node.id));
            format!("{} não pode voltar a habilitar-se a partir de {}", transition_name(&g.net, *transition), state.map(|node| format!("M{} [{}]", node.id.0, marking_text(&node.marking).join(", "))).unwrap_or_else(|| "uma marcação".into()))
        })
    } else if !safe {
        g.nodes.iter().find_map(|node| node.marking.tokens.iter().enumerate().find_map(|(place, token)| {
            token.as_biguint().filter(|value| value > &1u32.into()).map(|value| format!("{} contém {} tokens em M{}", place_name(&g.net, place), value, node.id.0))
        }))
    } else { None };
    let lsc = Certificate::Structural(StructuralCertificate {
        property: PropertyId::Ls,
        details: vec![format!("Liveness: {}", live), format!("Safe: {}", safe)],
        counterexample: ls_counterexample.clone(),
    });
    let mut ls_evidence = evidence(
        PropertyId::Ls,
        Some(ls),
        EvidenceMethod::ReachabilityGraph,
        if ls { Some(lsc.clone()) } else { None },
        if ls { None } else { Some(lsc) },
        graph_meta(g, "Reachability BFS"),
    );
    ls_evidence.proof = MathematicalCertificate {
        kind: if ls { ProofKind::Proof } else { ProofKind::Counterproof },
        proposition: ls_evidence.definition.formula_latex.clone(),
        assumptions: vec!["O grafo de alcançabilidade é completo e exato.".into()],
        facts: vec![
            ProofFact { label: "Vivacidade verificada".into(), value: if live { "TRUE".into() } else { "FALSE".into() }, formula_latex: Some("L".into()) },
            ProofFact { label: "Segurança verificada".into(), value: if safe { "TRUE".into() } else { "FALSE".into() }, formula_latex: Some("Safe".into()) },
            ProofFact { label: "Contraexemplo".into(), value: ls_counterexample.clone().unwrap_or_else(|| "Nenhum".into()), formula_latex: None },
        ],
        derivation: vec![ProofStep {
            text: if ls { "Cada transição permanece viva a partir de toda marcação alcançável, e nenhum lugar ultrapassa um token.".into() }
                else { "A tabela identifica a transição ou o lugar e a marcação que viola a vivacidade ou a segurança.".into() },
            formula_latex: Some(r"L\land\forall M\in R(M_0),\forall p\in P:M(p)\le1".into()),
        }],
        conclusion: format!("L&S = {}", if ls { "TRUE" } else { "FALSE" }),
        completeness: format!("Foram verificadas {} transições em {} marcações e todos os lugares.", g.net.transition_count(), g.node_count()),
        tables: vec![
            ProofTable { title: "Limite de tokens e marcações testemunha".into(), columns: vec!["Lugar".into(), "Máximo de tokens".into(), "Marcação testemunha".into(), "No máximo um token".into()], rows: safety_rows },
            ProofTable { title: "Vivacidade por transição".into(), columns: vec!["Transição".into(), "Estados habilitadores".into(), "Estados que alcançam habilitação".into(), "Estados sem caminho até habilitação".into(), "Resultado".into()], rows: liveness_rows },
        ],
    };
    out.push(ls_evidence);
    let mut conflicts = Vec::new();
    let mut pairs = 0;
    let mut conflict_checks = Vec::new();
    for n in &g.nodes {
        let enabled = g.net.fireable_transitions(&n.marking);
        for (i, &a) in enabled.iter().enumerate() {
            for &b in enabled.iter().skip(i + 1) {
                pairs += 1;
                let conflict = g.net.is_dynamic_conflict(a, b, &n.marking);
                conflict_checks.push((n.id.0 as usize, a.0 as usize, b.0 as usize, conflict));
                if conflict {
                    conflicts.push((n.id.0 as usize, a.0 as usize, b.0 as usize));
                }
            }
        }
    }
    let cc = Certificate::DynamicConflictFree(ConflictCertificate {
        state_count: g.node_count(),
        enabled_pairs: pairs,
        conflicts: conflicts.clone(),
    });
    let mut dcf_evidence = evidence(
        PropertyId::Dcf,
        Some(conflicts.is_empty()),
        EvidenceMethod::ReachabilityGraph,
        if conflicts.is_empty() {
            Some(cc.clone())
        } else {
            None
        },
        if conflicts.is_empty() { None } else { Some(cc) },
        graph_meta(g, "Reachability BFS"),
    );
    let check_rows: Vec<_> = conflict_checks.iter().map(|(node, first, second, conflict)| vec![
        format!("M{}", node),
        format!("[{}]", marking_text(&g.nodes[*node].marking).join(", ")),
        transition_name(&g.net, *first),
        transition_name(&g.net, *second),
        if *conflict { "✗".into() } else { "✓".into() },
    ]).collect();
    let check_rows = if check_rows.is_empty() {
        vec![vec!["—".into(), "—".into(), "Nenhum par de transições fireáveis".into(), "—".into(), "✓".into()]]
    } else { check_rows };
    dcf_evidence.proof = MathematicalCertificate {
        kind: if conflicts.is_empty() { ProofKind::Proof } else { ProofKind::Counterproof },
        proposition: dcf_evidence.definition.formula_latex.clone(),
        assumptions: vec!["O grafo de alcançabilidade é completo e exato; conflitos são verificados com a semântica de disparo fireable da rede.".into()],
        facts: vec![
            ProofFact { label: "Pares de transições verificados".into(), value: pairs.to_string(), formula_latex: Some("\\binom{|Enabled(M)|}{2}".into()) },
            ProofFact { label: "Pares em conflito".into(), value: conflicts.len().to_string(), formula_latex: None },
        ],
        derivation: vec![ProofStep {
            text: if conflicts.is_empty() { "Nenhum par de transições fireáveis entra em conflito em qualquer marcação alcançável.".into() }
                else { "A tabela identifica a marcação e o par de transições fireáveis que entram em conflito.".into() },
            formula_latex: Some(r"\forall M\in R(M_0),\forall t_1\ne t_2\in Fireable(M):\neg Conflict(t_1,t_2,M)".into()),
        }],
        conclusion: format!("DCF = {}", if conflicts.is_empty() { "TRUE" } else { "FALSE" }),
        completeness: format!("Foram verificados {} pares fireáveis em {} marcações alcançáveis.", pairs, g.node_count()),
        tables: vec![ProofTable {
            title: "Pares fireáveis por marcação".into(),
            columns: vec!["Marcação".into(), "Vetor de tokens".into(), "Primeira transição".into(), "Segunda transição".into(), "Conflito".into()],
            rows: check_rows,
        }],
    };
    out.push(dcf_evidence);
    out
}

fn invariant_meta() -> EvidenceMetadata {
    EvidenceMetadata {
        analyzer_version: "0.1.0".into(),
        algorithm: "Incidence matrix exact integer arithmetic".into(),
        exact_state_space: false,
        node_count: None,
        edge_count: None,
    }
}

fn invariant_coverage_table(net: &PetriNet, result: &InvariantAnalysisResult, places: bool, strictly_positive: bool) -> ProofTable {
    let rows = if places {
        net.places().iter().enumerate().map(|(index, place)| {
            let vectors: Vec<_> = result.p_semiflows.iter().enumerate().filter(|(_, invariant)| invariant.support.iter().any(|supported| supported.0 as usize == index)).map(|(vector, _)| format!("y{}", vector + 1)).collect();
            vec![place.name.clone(), if vectors.is_empty() { "∅".into() } else { vectors.join(", ") }, if vectors.is_empty() { "✗".into() } else { "✓".into() }]
        }).collect()
    } else {
        net.transitions().iter().enumerate().map(|(index, transition)| {
            let vectors: Vec<_> = result.t_semiflows.iter().enumerate().filter(|(_, invariant)| invariant.support.iter().any(|supported| supported.0 as usize == index)).map(|(vector, _)| format!("x{}", vector + 1)).collect();
            vec![transition.name.clone(), if vectors.is_empty() { "∅".into() } else { vectors.join(", ") }, if vectors.is_empty() { "✗".into() } else { "✓".into() }]
        }).collect()
    };
    ProofTable {
        title: if places {
            if strictly_positive { "Cobertura positiva dos lugares".into() } else { "Cobertura de lugares por P-semifluxos".into() }
        } else { "Cobertura de transições por T-semifluxos".into() },
        columns: vec![if places { "Lugar".into() } else { "Transição".into() }, "Vetores que cobrem".into(), if strictly_positive { "Cobertura positiva".into() } else { "Coberto".into() }],
        rows,
    }
}

fn set_coverage_proof(item: &mut MathematicalEvidence, count: usize, total: usize, target: &str, table: ProofTable) {
    let covered = item.result == Some(true);
    let (singular, plural, subject) = if target == "Lugares" { ("lugar", "lugares", "os lugares") } else { ("transição", "transições", "as transições") };
    item.proof = MathematicalCertificate {
        kind: if covered { ProofKind::Proof } else { ProofKind::Counterproof },
        proposition: item.definition.formula_latex.clone(),
        assumptions: vec!["Os suportes são calculados a partir dos vetores de incidência certificados por aritmética inteira exata.".into()],
        facts: vec![ProofFact {
            label: format!("{} {}", target, if target == "Lugares" { "cobertos" } else { "cobertas" }),
            value: format!("{}/{}", count, total),
            formula_latex: None,
        }],
        derivation: vec![ProofStep {
            text: if covered {
                format!("Cada {} aparece no suporte de pelo menos um vetor válido.", singular)
            } else {
                format!("A tabela identifica {} sem cobertura por vetor válido.", subject)
            },
            formula_latex: Some((if covered { r"\bigcup_i supp(v_i)=S" } else { r"\exists s\in S:s\notin\bigcup_i supp(v_i)" }).into()),
        }],
        conclusion: format!("{} = {}", item.definition.name, if covered { "TRUE" } else { "FALSE" }),
        completeness: format!("A tabela completa contém a verificação de {} {}.", total, plural),
        tables: vec![table],
    };
}

pub fn build_invariant_evidence(
    net: &PetriNet,
    result: &InvariantAnalysisResult,
) -> Vec<MathematicalEvidence> {
    let mut out = Vec::new();
    let pcerts: Vec<_> = result
        .p_semiflows
        .iter()
        .map(|inv| {
            let product = net.incidence_matrix().left_multiply(&inv.coefficients);
            Certificate::Invariant(InvariantCertificate {
                coefficients: inv.coefficients.iter().map(ToString::to_string).collect(),
                product: product.iter().map(ToString::to_string).collect(),
                constant: inv.constant_value.as_ref().map(ToString::to_string),
                support: inv.support.iter().map(|x| x.0 as usize).collect(),
                realizability: None,
                realization_witness: None,
            })
        })
        .collect();
    let p_ok = !pcerts.is_empty() && result.p_semiflows.iter().all(|i| i.is_semiflow);
    if p_ok {
        for (index, certificate) in pcerts.iter().cloned().enumerate() {
            let mut item = evidence(
                PropertyId::PInvariants,
                Some(true),
                EvidenceMethod::IncidenceAlgebra,
                Some(certificate.clone()),
                None,
                invariant_meta(),
            );
            if let Certificate::Invariant(cert) = &certificate {
                item.proof = MathematicalCertificate {
                    kind: ProofKind::AlgebraicCertificate,
                    proposition: item.definition.formula_latex.clone(),
                    assumptions: vec!["A matriz de incidência C foi calculada com aritmética inteira exata.".into()],
                    facts: vec![
                        ProofFact { label: "Vetor y".into(), value: format!("[{}]", cert.coefficients.join(", ")), formula_latex: Some("y".into()) },
                        ProofFact { label: "Produto yᵀC".into(), value: format!("[{}]", cert.product.join(", ")), formula_latex: Some(r"y^TC".into()) },
                    ],
                    derivation: vec![ProofStep { text: "A multiplicação do vetor pelo lado esquerdo da matriz de incidência produz o vetor nulo.".into(), formula_latex: Some(r"y^TC=[0,\ldots,0]".into()) }],
                    conclusion: "yᵀC = 0; o vetor é um P-semifluxo verificado".into(),
                    completeness: "O produto foi verificado em todas as colunas da matriz de incidência.".into(),
                    tables: vec![
                        ProofTable {
                            title: "Coeficientes por lugar".into(),
                            columns: vec!["Lugar".into(), "Coeficiente em y".into()],
                            rows: net.places().iter().enumerate().map(|(place, item)| vec![item.name.clone(), cert.coefficients.get(place).cloned().unwrap_or_else(|| "—".into())]).collect(),
                        },
                        ProofTable {
                            title: "Produto yᵀC por transição".into(),
                            columns: vec!["Transição".into(), "Componente de yᵀC".into()],
                            rows: net.transitions().iter().enumerate().map(|(transition, item)| vec![item.name.clone(), cert.product.get(transition).cloned().unwrap_or_else(|| "—".into())]).collect(),
                        },
                    ],
                };
            }
            item.sequence = Some(index);
            out.push(item);
        }
    } else {
        let mut item = evidence(
            PropertyId::PInvariants,
            None,
            EvidenceMethod::IncidenceAlgebra,
            None,
            None,
            invariant_meta(),
        );
        let coefficient_rows: Vec<_> = result.p_semiflows.iter().enumerate().flat_map(|(index, invariant)| net.places().iter().enumerate().map(move |(place, item)| vec![format!("y{}", index + 1), item.name.clone(), invariant.coefficients.get(place).map(ToString::to_string).unwrap_or_else(|| "—".into())])).collect();
        let product_rows: Vec<_> = result.p_semiflows.iter().enumerate().flat_map(|(index, invariant)| {
            let product = net.incidence_matrix().left_multiply(&invariant.coefficients);
            net.transitions().iter().enumerate().map(move |(transition, item)| vec![format!("y{}", index + 1), item.name.clone(), product.get(transition).map(ToString::to_string).unwrap_or_else(|| "—".into()), if invariant.is_semiflow { "✓".into() } else { "✗".into() }])
        }).collect();
        item.proof.facts = vec![ProofFact { label: "Vetores P candidatos".into(), value: result.p_semiflows.len().to_string(), formula_latex: None }];
        item.proof.derivation = vec![ProofStep { text: "Nenhum conjunto completo de vetores P foi certificado; cada vetor candidato e seu produto nomeado são listados para inspeção.".into(), formula_latex: Some(r"y^TC=0".into()) }];
        item.proof.completeness = "Os candidatos disponíveis foram listados, mas não sustentam uma conclusão certificada.".into();
        item.proof.tables = vec![
            ProofTable { title: "Coeficientes dos vetores P candidatos".into(), columns: vec!["Vetor".into(), "Lugar".into(), "Coeficiente".into()], rows: if coefficient_rows.is_empty() { vec![vec!["—".into(), "Nenhum vetor candidato".into(), "—".into()]] } else { coefficient_rows } },
            ProofTable { title: "Produto yᵀC dos vetores candidatos".into(), columns: vec!["Vetor".into(), "Transição".into(), "Componente do produto".into(), "Vetor válido".into()], rows: product_rows },
        ];
        out.push(item);
    }
    let tcerts: Vec<_> = result
        .t_semiflows
        .iter()
        .map(|inv| {
            let product = net.incidence_matrix().right_multiply(&inv.coefficients);
            Certificate::Invariant(InvariantCertificate {
                coefficients: inv.coefficients.iter().map(ToString::to_string).collect(),
                product: product.iter().map(ToString::to_string).collect(),
                constant: None,
                support: inv.support.iter().map(|x| x.0 as usize).collect(),
                realizability: inv.is_realizable,
                realization_witness: inv
                    .realization_witness
                    .as_ref()
                    .map(|sequence| sequence.iter().map(|x| x.0 as usize).collect()),
            })
        })
        .collect();
    let t_ok = !tcerts.is_empty() && result.t_semiflows.iter().all(|i| i.is_semiflow);
    if t_ok {
        for (index, certificate) in tcerts.iter().cloned().enumerate() {
            let mut item = evidence(
                PropertyId::TInvariants,
                Some(true),
                EvidenceMethod::IncidenceAlgebra,
                Some(certificate.clone()),
                None,
                invariant_meta(),
            );
            if let Certificate::Invariant(cert) = &certificate {
                let realization = match cert.realizability {
                    Some(true) => format!(
                        "SIM; sequência: {}",
                        cert.realization_witness
                            .as_ref()
                            .map(|w| w
                                .iter()
                                .map(|t| transition_name(net, *t))
                                .collect::<Vec<_>>()
                                .join(" "))
                            .unwrap_or_else(|| "não informada".into())
                    ),
                    Some(false) => "NÃO".into(),
                    None => "INCONCLUSIVA".into(),
                };
                item.proof = MathematicalCertificate {
                    kind: ProofKind::AlgebraicCertificate,
                    proposition: item.definition.formula_latex.clone(),
                    assumptions: vec!["A matriz de incidência C foi calculada com aritmética inteira exata.".into()],
                    facts: vec![
                        ProofFact { label: "Vetor x".into(), value: format!("[{}]", cert.coefficients.join(", ")), formula_latex: Some("x".into()) },
                        ProofFact { label: "Produto Cx".into(), value: format!("[{}]", cert.product.join(", ")), formula_latex: Some("Cx".into()) },
                        ProofFact { label: "Realizabilidade".into(), value: realization, formula_latex: None },
                    ],
                    derivation: vec![ProofStep { text: "A multiplicação da matriz pelo vetor de disparos produz o vetor nulo.".into(), formula_latex: Some(r"Cx=[0,\ldots,0]".into()) }],
                    conclusion: "Cx = 0; o vetor é um T-semifluxo verificado".into(),
                    completeness: "O produto foi verificado em todas as linhas da matriz de incidência; a realizabilidade é reportada separadamente.".into(),
                    tables: vec![
                        ProofTable {
                            title: "Coeficientes por transição".into(),
                            columns: vec!["Transição".into(), "Disparos em x".into()],
                            rows: net.transitions().iter().enumerate().map(|(transition, item)| vec![item.name.clone(), cert.coefficients.get(transition).cloned().unwrap_or_else(|| "—".into())]).collect(),
                        },
                        ProofTable {
                            title: "Produto Cx por lugar".into(),
                            columns: vec!["Lugar".into(), "Componente de Cx".into()],
                            rows: net.places().iter().enumerate().map(|(place, item)| vec![item.name.clone(), cert.product.get(place).cloned().unwrap_or_else(|| "—".into())]).collect(),
                        },
                        cert.realization_witness.as_ref().map(|sequence| ProofTable {
                            title: "Sequência que realiza o T-invariante".into(),
                            columns: vec!["Passo".into(), "Transição".into()],
                            rows: sequence.iter().enumerate().map(|(index, transition)| vec![(index + 1).to_string(), transition_name(net, *transition)]).collect(),
                        }).unwrap_or_else(|| ProofTable { title: "Sequência que realiza o T-invariante".into(), columns: vec!["Resultado".into()], rows: vec![vec!["Não foi fornecida sequência testemunha".into()]] }),
                    ],
                };
            }
            item.sequence = Some(index);
            out.push(item);
        }
    } else {
        let mut item = evidence(
            PropertyId::TInvariants,
            None,
            EvidenceMethod::IncidenceAlgebra,
            None,
            None,
            invariant_meta(),
        );
        let coefficient_rows: Vec<_> = result.t_semiflows.iter().enumerate().flat_map(|(index, invariant)| net.transitions().iter().enumerate().map(move |(transition, item)| vec![format!("x{}", index + 1), item.name.clone(), invariant.coefficients.get(transition).map(ToString::to_string).unwrap_or_else(|| "—".into())])).collect();
        let product_rows: Vec<_> = result.t_semiflows.iter().enumerate().flat_map(|(index, invariant)| {
            let product = net.incidence_matrix().right_multiply(&invariant.coefficients);
            net.places().iter().enumerate().map(move |(place, item)| vec![format!("x{}", index + 1), item.name.clone(), product.get(place).map(ToString::to_string).unwrap_or_else(|| "—".into()), if invariant.is_semiflow { "✓".into() } else { "✗".into() }])
        }).collect();
        item.proof.facts = vec![ProofFact { label: "Vetores T candidatos".into(), value: result.t_semiflows.len().to_string(), formula_latex: None }];
        item.proof.derivation = vec![ProofStep { text: "Nenhum conjunto completo de vetores T foi certificado; cada vetor candidato e seu produto nomeado são listados para inspeção.".into(), formula_latex: Some(r"Cx=0".into()) }];
        item.proof.completeness = "Os candidatos disponíveis foram listados, mas não sustentam uma conclusão certificada.".into();
        item.proof.tables = vec![
            ProofTable { title: "Coeficientes dos vetores T candidatos".into(), columns: vec!["Vetor".into(), "Transição".into(), "Coeficiente".into()], rows: if coefficient_rows.is_empty() { vec![vec!["—".into(), "Nenhum vetor candidato".into(), "—".into()]] } else { coefficient_rows } },
            ProofTable { title: "Produto Cx dos vetores candidatos".into(), columns: vec!["Vetor".into(), "Lugar".into(), "Componente do produto".into(), "Vetor válido".into()], rows: product_rows },
        ];
        out.push(item);
    }
    let pcovered: Vec<_> = result
        .p_semiflows
        .iter()
        .flat_map(|i| i.support.iter().map(|p| p.0 as usize))
        .collect();
    let puniq: HashSet<_> = pcovered.iter().copied().collect();
    let pu: Vec<_> = (0..net.place_count())
        .filter(|p| !puniq.contains(p))
        .collect();
    let cpi = pu.is_empty() && net.place_count() > 0;
    let cov = Certificate::Coverage(CoverageCertificate {
        covered: puniq.iter().copied().collect(),
        uncovered: pu,
        strictly_positive: false,
    });
    let mut cpi_evidence = evidence(
        PropertyId::Cpi,
        Some(cpi),
        EvidenceMethod::IncidenceAlgebra,
        if cpi { Some(cov.clone()) } else { None },
        if cpi { None } else { Some(cov) },
        invariant_meta(),
    );
    set_coverage_proof(&mut cpi_evidence, puniq.len(), net.place_count(), "Lugares", invariant_coverage_table(net, result, true, false));
    out.push(cpi_evidence);
    let tcovered: HashSet<_> = result
        .t_semiflows
        .iter()
        .flat_map(|i| i.support.iter().map(|t| t.0 as usize))
        .collect();
    let tu: Vec<_> = (0..net.transition_count())
        .filter(|t| !tcovered.contains(t))
        .collect();
    let cti = tu.is_empty() && net.transition_count() > 0;
    let tcov = Certificate::Coverage(CoverageCertificate {
        covered: tcovered.iter().copied().collect(),
        uncovered: tu,
        strictly_positive: false,
    });
    let mut cti_evidence = evidence(
        PropertyId::Cti,
        Some(cti),
        EvidenceMethod::IncidenceAlgebra,
        if cti { Some(tcov.clone()) } else { None },
        if cti { None } else { Some(tcov) },
        invariant_meta(),
    );
    set_coverage_proof(&mut cti_evidence, tcovered.len(), net.transition_count(), "Transições", invariant_coverage_table(net, result, false, false));
    out.push(cti_evidence);
    // Conservative <=> y > 0 with y^T C = 0 <=> every place is covered by a
    // P-semiflow (the sum of the semiflows is strictly positive), so it is
    // decided exactly like CPI, with a strictly positive coverage certificate.
    let csv = result.is_conservative;
    let csv_cert = Certificate::Coverage(CoverageCertificate {
        covered: puniq.iter().copied().collect(),
        uncovered: (0..net.place_count()).filter(|p| !puniq.contains(p)).collect(),
        strictly_positive: csv,
    });
    let mut csv_evidence = evidence(
        PropertyId::Csv,
        Some(csv),
        EvidenceMethod::IncidenceAlgebra,
        if csv { Some(csv_cert.clone()) } else { None },
        if csv { None } else { Some(csv_cert) },
        invariant_meta(),
    );
    set_coverage_proof(&mut csv_evidence, puniq.len(), net.place_count(), "Lugares", invariant_coverage_table(net, result, true, true));
    out.push(csv_evidence);
    let sb = result.is_cpi
        || result.is_conservative
        || result.structural_bounded_by_inequality.is_some();
    let sbcert = if result.structural_bounded_by_inequality.is_some() {
        let coefficients = result.structural_bounded_by_inequality.as_ref().unwrap();
        let product = net.incidence_matrix().left_multiply(coefficients);
        Some(Certificate::Invariant(InvariantCertificate {
            coefficients: coefficients.iter().map(ToString::to_string).collect(),
            product: product.iter().map(ToString::to_string).collect(),
            constant: None,
            support: coefficients.iter().enumerate().filter_map(|(place, coefficient)| (coefficient != &0.into()).then_some(place)).collect(),
            realizability: None,
            realization_witness: None,
        }))
    } else if result.is_cpi || result.is_conservative {
        Some(Certificate::Coverage(CoverageCertificate {
            covered: puniq.iter().copied().collect(),
            uncovered: (0..net.place_count()).filter(|place| !puniq.contains(place)).collect(),
            strictly_positive: result.is_conservative,
        }))
    } else {
        None
    };
    let sb_result = if sb { Some(true) } else { None };
    let mut sb_evidence = evidence(
        PropertyId::Sb,
        sb_result,
        EvidenceMethod::IncidenceAlgebra,
        sbcert.clone(),
        if sb { None } else { None },
        invariant_meta(),
    );
    if sb {
        let tables = match sbcert.as_ref() {
            Some(Certificate::Invariant(certificate)) => vec![
                ProofTable {
                    title: "Coeficientes do limite por lugar".into(),
                    columns: vec!["Lugar".into(), "Coeficiente".into()],
                    rows: net.places().iter().enumerate().map(|(place, item)| vec![item.name.clone(), certificate.coefficients.get(place).cloned().unwrap_or_else(|| "—".into())]).collect(),
                },
                ProofTable {
                    title: "Cᵀy por transição".into(),
                    columns: vec!["Transição".into(), "Componente de Cᵀy".into(), "Não positivo".into()],
                    rows: net.transitions().iter().enumerate().map(|(transition, item)| {
                        let value = certificate.product.get(transition).cloned().unwrap_or_else(|| "—".into());
                        let nonpositive = value.parse::<i128>().map(|number| number <= 0).unwrap_or(false);
                        vec![item.name.clone(), value, if nonpositive { "✓".into() } else { "✗".into() }]
                    }).collect(),
                },
            ],
            Some(Certificate::Coverage(_)) => vec![invariant_coverage_table(net, result, true, result.is_conservative)],
            _ => Vec::new(),
        };
        sb_evidence.proof = MathematicalCertificate {
            kind: ProofKind::Proof,
            proposition: sb_evidence.definition.formula_latex.clone(),
            assumptions: vec!["Foi aplicado um critério suficiente de limitação estrutural com aritmética inteira exata.".into()],
            facts: vec![ProofFact { label: "Certificado de limitação".into(), value: if result.structural_bounded_by_inequality.is_some() { "Cᵀy ≤ 0 com coeficientes positivos".into() } else if result.is_conservative { "P-invariante estritamente positivo".into() } else { "Cobertura por P-invariantes".into() }, formula_latex: None }],
            derivation: vec![ProofStep { text: "O vetor positivo identificado na tabela satisfaz o critério suficiente de limitação estrutural.".into(), formula_latex: Some(r"y>0\land C^Ty\le0\Rightarrow\text{bounded}".into()) }],
            conclusion: "SB = TRUE".into(),
            completeness: "O certificado algébrico foi verificado em todos os lugares e transições relevantes.".into(),
            tables,
        };
    } else {
        sb_evidence.proof.kind = ProofKind::Inconclusive;
        sb_evidence.proof.facts = vec![ProofFact { label: "Certificados suficientes encontrados".into(), value: "0".into(), formula_latex: None }];
        sb_evidence.proof.derivation = vec![ProofStep { text: "Os critérios suficientes calculados não demonstram limitação estrutural; isso não é um contraexemplo de ilimitabilidade.".into(), formula_latex: None }];
        sb_evidence.proof.completeness = "Nenhum certificado suficiente de limitação foi produzido; não foi provada a ilimitabilidade.".into();
    }
    out.push(sb_evidence);
    out
}

pub fn build_all_evidence(
    net: &PetriNet,
    structural: &StructuralProperties,
    invariants: &InvariantAnalysisResult,
    graph: Option<&ReachabilityGraph>,
    coverability: Option<&CoverabilityGraph>,
) -> Vec<MathematicalEvidence> {
    let mut e = build_behavioral_evidence(graph, coverability);
    e.extend(build_structural_evidence(net, structural));
    e.extend(build_invariant_evidence(net, invariants));
    e
}
