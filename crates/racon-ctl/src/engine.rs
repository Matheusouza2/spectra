use std::collections::VecDeque;
use std::time::Instant;

use fixedbitset::FixedBitSet;
use rayon::prelude::*;

use racon_core::execution::AnalysisContext;
use racon_core::graph::{NodeId, StateSpace};
use racon_core::marking::TokenValue;

use crate::error::CTLError;
use crate::formula::{
    AtomicPredicate, CTLFormula, CTLResult, ComparisonOp, PathCounterexample, PathWitness,
};

pub trait CTLEngine {
    /// Evaluate a CTL formula over the given state space.
    fn evaluate(
        &self,
        formula: &CTLFormula,
        state_space: &dyn StateSpace,
        context: &AnalysisContext,
    ) -> Result<CTLResult, CTLError>;
}

#[derive(Debug, Clone)]
pub struct CTLConfig {
    pub max_iterations: usize,
    pub extract_witness: bool,
}

impl Default for CTLConfig {
    fn default() -> Self {
        Self {
            max_iterations: 1_000_000,
            extract_witness: true,
        }
    }
}

pub struct CTLEngineImpl {
    pub config: CTLConfig,
}

impl Default for CTLEngineImpl {
    fn default() -> Self {
        Self {
            config: CTLConfig::default(),
        }
    }
}

impl CTLEngine for CTLEngineImpl {
    fn evaluate(
        &self,
        formula: &CTLFormula,
        state_space: &dyn StateSpace,
        context: &AnalysisContext,
    ) -> Result<CTLResult, CTLError> {
        if !state_space.is_exact() {
            return Err(CTLError::NonExactStateSpace);
        }
        let start = Instant::now();
        let n = state_space.node_count();
        let result_set = self.eval(formula, state_space, n, context)?;

        let initial_node = state_space.initial_node();
        let satisfied = result_set.contains(initial_node.0 as usize);

        let satisfying_states: Vec<NodeId> = result_set.ones().map(|i| NodeId(i as u32)).collect();

        let (witness, counterexample) = if self.config.extract_witness {
            self.extract_witness_counterexample(
                formula,
                &result_set,
                satisfied,
                state_space,
                context,
            )?
        } else {
            (None, None)
        };

        Ok(CTLResult {
            formula: formula.clone(),
            satisfied,
            satisfying_states,
            total_states: n,
            evaluation_time_ms: start.elapsed().as_millis() as u64,
            witness,
            counterexample,
        })
    }
}

// ── Core Evaluation ─────────────────────────────────────────────────────────

impl CTLEngineImpl {
    /// CTL structures use a total transition relation. Reachability graphs
    /// may contain a deadlock with no explicit successor, so expose a logical
    /// self-loop without mutating the original graph.
    fn ctl_successors(&self, ss: &dyn StateSpace, node: NodeId) -> Vec<NodeId> {
        let successors = ss.successors(node);
        if successors.is_empty() {
            vec![node]
        } else {
            successors.to_vec()
        }
    }

    fn transitions_for_nodes(
        &self,
        ss: &dyn StateSpace,
        nodes: &[NodeId],
    ) -> Vec<racon_core::net::TransitionId> {
        nodes
            .windows(2)
            .filter_map(|pair| {
                ss.outgoing_edges(pair[0])
                    .into_iter()
                    .find(|(target, _)| *target == pair[1])
                    .map(|(_, transition)| transition)
            })
            .collect()
    }

    fn eval(
        &self,
        formula: &CTLFormula,
        ss: &dyn StateSpace,
        n: usize,
        ctx: &AnalysisContext,
    ) -> Result<FixedBitSet, CTLError> {
        match formula {
            CTLFormula::True => Ok(all_ones_set(n)),

            CTLFormula::False => Ok(FixedBitSet::with_capacity(n)),

            CTLFormula::AtomicProposition(pred) => Ok(self.eval_atomic(pred, ss, n)),

            CTLFormula::Not(inner) => {
                let inner_set = self.eval(inner, ss, n, ctx)?;
                let mut result = all_ones_set(n);
                result.difference_with(&inner_set);
                Ok(result)
            }

            CTLFormula::And(l, r) => {
                let l_set = self.eval(l, ss, n, ctx)?;
                let r_set = self.eval(r, ss, n, ctx)?;
                Ok(l_set.intersection(&r_set).collect())
            }

            CTLFormula::Or(l, r) => {
                let l_set = self.eval(l, ss, n, ctx)?;
                let r_set = self.eval(r, ss, n, ctx)?;
                Ok(l_set.union(&r_set).collect())
            }

            CTLFormula::Implies(l, r) => {
                let l_set = self.eval(l, ss, n, ctx)?;
                let r_set = self.eval(r, ss, n, ctx)?;
                let mut result = all_ones_set(n);
                result.difference_with(&l_set);
                result.union_with(&r_set);
                Ok(result)
            }

            CTLFormula::EX(inner) => {
                let inner_set = self.eval(inner, ss, n, ctx)?;
                Ok(self.compute_next(&inner_set, ss, n, true))
            }

            CTLFormula::AX(inner) => {
                let inner_set = self.eval(inner, ss, n, ctx)?;
                Ok(self.compute_next(&inner_set, ss, n, false))
            }

            CTLFormula::EF(inner) => {
                let inner_set = self.eval(inner, ss, n, ctx)?;
                self.compute_ef(&inner_set, ss, n, ctx)
            }

            CTLFormula::AF(inner) => {
                let inner_set = self.eval(inner, ss, n, ctx)?;
                // AF φ = NOT EG (NOT φ)
                let not_phi = {
                    let mut tmp = all_ones_set(n);
                    tmp.difference_with(&inner_set);
                    tmp
                };
                let eg_not_phi = self.compute_eg(&not_phi, ss, n, ctx)?;
                let mut result = all_ones_set(n);
                result.difference_with(&eg_not_phi);
                Ok(result)
            }

            CTLFormula::EG(inner) => {
                let inner_set = self.eval(inner, ss, n, ctx)?;
                self.compute_eg(&inner_set, ss, n, ctx)
            }

            CTLFormula::AG(inner) => {
                let inner_set = self.eval(inner, ss, n, ctx)?;
                // AG φ = NOT EF (NOT φ)
                let not_phi = {
                    let mut tmp = all_ones_set(n);
                    tmp.difference_with(&inner_set);
                    tmp
                };
                let ef_not_phi = self.compute_ef(&not_phi, ss, n, ctx)?;
                let mut result = all_ones_set(n);
                result.difference_with(&ef_not_phi);
                Ok(result)
            }

            CTLFormula::EU(l, r) => {
                let l_set = self.eval(l, ss, n, ctx)?;
                let r_set = self.eval(r, ss, n, ctx)?;
                self.compute_eu(&l_set, &r_set, ss, n, ctx)
            }

            CTLFormula::AU(l, r) => {
                let l_set = self.eval(l, ss, n, ctx)?;
                let r_set = self.eval(r, ss, n, ctx)?;
                // A[φ U ψ] = NOT (EG (NOT ψ) ∨ E[(NOT ψ) U (NOT φ ∧ NOT ψ)])
                let not_r = {
                    let mut tmp = all_ones_set(n);
                    tmp.difference_with(&r_set);
                    tmp
                };
                let not_l = {
                    let mut tmp = all_ones_set(n);
                    tmp.difference_with(&l_set);
                    tmp
                };
                // E[(NOT ψ) U (NOT φ ∧ NOT ψ)]
                let not_l_and_not_r = not_l.intersection(&not_r).collect();
                let eu_notr_notlr = self.compute_eu(&not_r, &not_l_and_not_r, ss, n, ctx)?;

                // EG (NOT ψ)
                let eg_notr = self.compute_eg(&not_r, ss, n, ctx)?;

                let mut bad = eg_notr;
                bad.union_with(&eu_notr_notlr);
                let mut result = all_ones_set(n);
                result.difference_with(&bad);
                Ok(result)
            }
        }
    }

    fn eval_atomic(
        &self,
        pred: &AtomicPredicate,
        state_space: &dyn StateSpace,
        n: usize,
    ) -> FixedBitSet {
        let mut satisfied = FixedBitSet::with_capacity(n);
        let nodes: Vec<_> = (0..n).collect();

        let results: Vec<bool> = nodes
            .par_iter()
            .map(|&i| {
                let node_id = NodeId(i as u32);
                let marking = state_space.marking(node_id);

                let sum: i64 = pred
                    .terms
                    .iter()
                    .map(|term| {
                        let tokens = match &marking.tokens[term.place_id.0 as usize] {
                            TokenValue::Finite(c) => *c as i64,
                            TokenValue::Exact(c) => i64::try_from(c).unwrap_or(i64::MAX),
                            TokenValue::Omega => i64::MAX,
                        };
                        term.coefficient.saturating_mul(tokens)
                    })
                    .fold(0i64, |acc, value| acc.saturating_add(value));

                match pred.operator {
                    ComparisonOp::Eq => sum == pred.constant,
                    ComparisonOp::Neq => sum != pred.constant,
                    ComparisonOp::Lt => sum < pred.constant,
                    ComparisonOp::Le => sum <= pred.constant,
                    ComparisonOp::Gt => sum > pred.constant,
                    ComparisonOp::Ge => sum >= pred.constant,
                }
            })
            .collect();

        for (i, &holds) in results.iter().enumerate() {
            if holds {
                satisfied.insert(i);
            }
        }
        satisfied
    }
}

// ── Pre-image Computation (EX / AX) ─────────────────────────────────────────

impl CTLEngineImpl {
    /// EX φ: States that have at least one successor in φ.
    fn compute_ex(&self, phi: &FixedBitSet, ss: &dyn StateSpace, n: usize) -> FixedBitSet {
        let mut result = FixedBitSet::with_capacity(n);
        let indices: Vec<_> = (0..n).collect();

        let ex_bits: Vec<bool> = indices
            .par_iter()
            .map(|&i| {
                let node_id = NodeId(i as u32);
                self.ctl_successors(ss, node_id)
                    .iter()
                    .any(|&succ| phi.contains(succ.0 as usize))
            })
            .collect();

        for (i, &holds) in ex_bits.iter().enumerate() {
            if holds {
                result.insert(i);
            }
        }
        result
    }

    /// Literal EX / AX over the real transition relation (paper semantics, Table 1):
    /// at a deadlock `EX φ` is false and `AX φ` is vacuously true. The fixed points
    /// use `compute_ex` (deadlock self-loop) instead, which matches maximal-path semantics.
    fn compute_next(
        &self,
        phi: &FixedBitSet,
        ss: &dyn StateSpace,
        n: usize,
        existential: bool,
    ) -> FixedBitSet {
        let bits: Vec<bool> = (0..n)
            .into_par_iter()
            .map(|i| {
                let successors = ss.successors(NodeId(i as u32));
                if existential {
                    successors.iter().any(|s| phi.contains(s.0 as usize))
                } else {
                    successors.iter().all(|s| phi.contains(s.0 as usize))
                }
            })
            .collect();
        let mut result = FixedBitSet::with_capacity(n);
        for (i, &holds) in bits.iter().enumerate() {
            if holds {
                result.insert(i);
            }
        }
        result
    }
}

// ── Least Fixed Point (EF, EU) ──────────────────────────────────────────────

impl CTLEngineImpl {
    /// EF φ = μZ . (φ ∨ EX Z)
    fn compute_ef(
        &self,
        phi: &FixedBitSet,
        ss: &dyn StateSpace,
        n: usize,
        ctx: &AnalysisContext,
    ) -> Result<FixedBitSet, CTLError> {
        let mut z = phi.clone();
        for _ in 0..self.config.max_iterations {
            ctx.check_cancellation()?;
            let ex_z = self.compute_ex(&z, ss, n);
            let z_new = z.union(&ex_z).collect();
            if z_new == z {
                return Ok(z);
            }
            z = z_new;
        }
        Err(CTLError::FixedPointConvergenceFailed {
            limit: self.config.max_iterations,
        })
    }

    /// E[φ1 U φ2] = μZ . (φ2 ∨ (φ1 ∧ EX Z))
    fn compute_eu(
        &self,
        phi1: &FixedBitSet,
        phi2: &FixedBitSet,
        ss: &dyn StateSpace,
        n: usize,
        ctx: &AnalysisContext,
    ) -> Result<FixedBitSet, CTLError> {
        let mut z = phi2.clone();
        for _ in 0..self.config.max_iterations {
            ctx.check_cancellation()?;
            let ex_z = self.compute_ex(&z, ss, n);
            let phi1_and_ex_z: FixedBitSet = phi1.intersection(&ex_z).collect();
            let z_new = z.union(&phi1_and_ex_z).collect();
            if z_new == z {
                return Ok(z);
            }
            z = z_new;
        }
        Err(CTLError::FixedPointConvergenceFailed {
            limit: self.config.max_iterations,
        })
    }
}

// ── Greatest Fixed Point (EG) ────────────────────────────────────────────────

impl CTLEngineImpl {
    /// EG φ = νZ . (φ ∧ EX Z)
    /// Iterative greatest fixed-point over (φ ∧ EX Z) starting from top (φ).
    fn compute_eg(
        &self,
        phi: &FixedBitSet,
        ss: &dyn StateSpace,
        n: usize,
        ctx: &AnalysisContext,
    ) -> Result<FixedBitSet, CTLError> {
        let mut z = phi.clone();
        for _ in 0..self.config.max_iterations {
            ctx.check_cancellation()?;
            let ex_z = self.compute_ex(&z, ss, n);
            let phi_and_ex_z: FixedBitSet = phi.intersection(&ex_z).collect();
            if phi_and_ex_z == z {
                return Ok(z);
            }
            z = phi_and_ex_z;
        }
        Err(CTLError::FixedPointConvergenceFailed {
            limit: self.config.max_iterations,
        })
    }
}

// ── Witness Extraction ───────────────────────────────────────────────────────

impl CTLEngineImpl {
    fn extract_witness_counterexample(
        &self,
        formula: &CTLFormula,
        result_set: &FixedBitSet,
        satisfied: bool,
        ss: &dyn StateSpace,
        ctx: &AnalysisContext,
    ) -> Result<(Option<PathWitness>, Option<PathCounterexample>), CTLError> {
        let init = ss.initial_node();

        if satisfied {
            // Extract witnesses for existential path formulas and EX.
            match formula {
                cf @ CTLFormula::EF(_) | cf @ CTLFormula::EU(_, _) => {
                    let target_set = if matches!(cf, CTLFormula::EF(_)) {
                        let inner = match cf {
                            CTLFormula::EF(i) => i,
                            _ => unreachable!(),
                        };
                        self.eval(inner, ss, ss.node_count(), ctx)?
                    } else {
                        // EU: target is φ2
                        let inner = match cf {
                            CTLFormula::EU(_, r) => r,
                            _ => unreachable!(),
                        };
                        self.eval(inner, ss, ss.node_count(), ctx)?
                    };

                    if let Some(witness) = self.extract_ef_witness(init, &target_set, ss, ctx) {
                        return Ok((Some(witness), None));
                    }
                }
                CTLFormula::EG(_) => {
                    if let Some(witness) = self.extract_eg_witness(init, result_set, ss, ctx) {
                        return Ok((Some(witness), None));
                    }
                }
                CTLFormula::EX(inner) => {
                    let target_set = self.eval(inner, ss, ss.node_count(), ctx)?;
                    if let Some(&target) = ss
                        .successors(init)
                        .iter()
                        .find(|node| target_set.contains(node.0 as usize))
                    {
                        let nodes = if target == init {
                            vec![init]
                        } else {
                            vec![init, target]
                        };
                        return Ok((
                            Some(PathWitness {
                                description: "Immediate successor satisfying EX".into(),
                                transitions: self.transitions_for_nodes(ss, &nodes),
                                nodes,
                                is_infinite: false,
                                cycle_start: None,
                            }),
                            None,
                        ));
                    }
                }
                _ => {}
            }
        } else {
            // Extract counterexamples for universal path formulas.
            match formula {
                CTLFormula::AG(_) => {
                    // AG φ failed → EF ¬φ succeeded, find path to ¬φ
                    let inner = match formula {
                        CTLFormula::AG(i) => i,
                        _ => unreachable!(),
                    };
                    let not_phi_set = {
                        let inner_set = self.eval(inner, ss, ss.node_count(), ctx)?;
                        let mut tmp = all_ones_set(ss.node_count());
                        tmp.difference_with(&inner_set);
                        tmp
                    };

                    if let Some(witness) = self.extract_ef_witness(init, &not_phi_set, ss, ctx) {
                        let ce = PathCounterexample {
                            description: "Path to a state violating AG".to_string(),
                            nodes: witness.nodes.clone(),
                            transitions: witness.transitions,
                            violation_point: witness.nodes.last().copied().unwrap_or(init),
                            is_infinite: false,
                            cycle_start: None,
                        };
                        return Ok((None, Some(ce)));
                    }
                }
                CTLFormula::AF(inner) => {
                    let inner_set = self.eval(inner, ss, ss.node_count(), ctx)?;
                    let mut not_inner = all_ones_set(ss.node_count());
                    not_inner.difference_with(&inner_set);
                    if let Some(witness) = self.extract_eg_witness(init, &not_inner, ss, ctx) {
                        return Ok((
                            None,
                            Some(PathCounterexample {
                                description: "Infinite path that never reaches AF target".into(),
                                violation_point: lasso_entry(&witness, init),
                                cycle_start: witness.cycle_start,
                                nodes: witness.nodes,
                                transitions: witness.transitions,
                                is_infinite: true,
                            }),
                        ));
                    }
                }
                CTLFormula::AX(inner) => {
                    let inner_set = self.eval(inner, ss, ss.node_count(), ctx)?;
                    if let Some(&target) = ss
                        .successors(init)
                        .iter()
                        .find(|node| !inner_set.contains(node.0 as usize))
                    {
                        let nodes = if target == init {
                            vec![init]
                        } else {
                            vec![init, target]
                        };
                        return Ok((
                            None,
                            Some(PathCounterexample {
                                description: "Immediate successor violating AX".into(),
                                violation_point: target,
                                transitions: self.transitions_for_nodes(ss, &nodes),
                                nodes,
                                is_infinite: false,
                                cycle_start: None,
                            }),
                        ));
                    }
                }
                CTLFormula::AU(left, right) => {
                    let left_set = self.eval(left, ss, ss.node_count(), ctx)?;
                    let right_set = self.eval(right, ss, ss.node_count(), ctx)?;
                    let mut not_right = all_ones_set(ss.node_count());
                    not_right.difference_with(&right_set);
                    if let Some(witness) = self.extract_eg_witness(init, &not_right, ss, ctx) {
                        return Ok((
                            None,
                            Some(PathCounterexample {
                                description: "Infinite path that never reaches AU right side"
                                    .into(),
                                violation_point: lasso_entry(&witness, init),
                                cycle_start: witness.cycle_start,
                                nodes: witness.nodes,
                                transitions: witness.transitions,
                                is_infinite: true,
                            }),
                        ));
                    }
                    let mut not_left_and_not_right = all_ones_set(ss.node_count());
                    not_left_and_not_right.difference_with(&left_set);
                    not_left_and_not_right.intersect_with(&not_right);
                    if let Some(witness) =
                        self.extract_eu_witness(init, &not_right, &not_left_and_not_right, ss)
                    {
                        return Ok((
                            None,
                            Some(PathCounterexample {
                                description: "Finite path violating AU until condition".into(),
                                violation_point: witness.nodes.last().copied().unwrap_or(init),
                                nodes: witness.nodes,
                                transitions: witness.transitions,
                                is_infinite: false,
                                cycle_start: None,
                            }),
                        ));
                    }
                }
                _ => {}
            }
        }

        Ok((None, None))
    }

    /// BFS from start to any state in target_set.
    fn extract_ef_witness(
        &self,
        start: NodeId,
        target_set: &FixedBitSet,
        ss: &dyn StateSpace,
        _ctx: &AnalysisContext,
    ) -> Option<PathWitness> {
        let n = ss.node_count();
        let mut visited = vec![false; n];
        let mut parent = vec![None; n];
        let mut queue = VecDeque::new();

        let start_idx = start.0 as usize;
        visited[start_idx] = true;
        queue.push_back(start_idx);

        while let Some(u) = queue.pop_front() {
            if target_set.contains(u) {
                // Reconstruct path
                let mut nodes_rev = vec![NodeId(u as u32)];
                let mut cur = u;
                while let Some(p) = parent[cur] {
                    nodes_rev.push(NodeId(p as u32));
                    cur = p;
                }
                nodes_rev.reverse();

                let transitions = self.transitions_for_nodes(ss, &nodes_rev);
                return Some(PathWitness {
                    description: "Path to target state".to_string(),
                    nodes: nodes_rev,
                    transitions,
                    is_infinite: false,
                    cycle_start: None,
                });
            }

            let node = NodeId(u as u32);
            for succ in self.ctl_successors(ss, node) {
                let si = succ.0 as usize;
                if !visited[si] {
                    visited[si] = true;
                    parent[si] = Some(u);
                    queue.push_back(si);
                }
            }
        }
        None
    }

    fn extract_eu_witness(
        &self,
        start: NodeId,
        left_set: &FixedBitSet,
        target_set: &FixedBitSet,
        ss: &dyn StateSpace,
    ) -> Option<PathWitness> {
        let n = ss.node_count();
        let mut visited = vec![false; n];
        let mut parent = vec![None; n];
        let mut queue = VecDeque::from([start.0 as usize]);
        visited[start.0 as usize] = true;

        while let Some(current) = queue.pop_front() {
            if target_set.contains(current) {
                let mut nodes = vec![NodeId(current as u32)];
                let mut cursor = current;
                while let Some(previous) = parent[cursor] {
                    nodes.push(NodeId(previous as u32));
                    cursor = previous;
                }
                nodes.reverse();
                return Some(PathWitness {
                    description: "Path satisfying the until counterexample prefix".into(),
                    transitions: self.transitions_for_nodes(ss, &nodes),
                    nodes,
                    is_infinite: false,
                    cycle_start: None,
                });
            }
            if !left_set.contains(current) {
                continue;
            }
            for successor in self.ctl_successors(ss, NodeId(current as u32)) {
                let next = successor.0 as usize;
                if !visited[next] {
                    visited[next] = true;
                    parent[next] = Some(current);
                    queue.push_back(next);
                }
            }
        }
        None
    }

    /// For EG: a lasso inside φ starting at `start`.
    ///
    /// Returns a path `start → … → c → … → c` where every node satisfies φ,
    /// every consecutive pair is a real edge of the state space and the suffix
    /// from `cycle_start` is a cycle. A deadlock inside φ stutters forever (the
    /// CTL convention used by `ctl_successors`): the path then ends at it and
    /// `cycle_start` points at that last node.
    fn extract_eg_witness(
        &self,
        start: NodeId,
        phi_set: &FixedBitSet,
        ss: &dyn StateSpace,
        _ctx: &AnalysisContext,
    ) -> Option<PathWitness> {
        let n = ss.node_count();
        let s = start.0 as usize;
        if s >= n || !phi_set.contains(s) {
            return None;
        }
        let succ_in_phi = |u: usize| -> Vec<usize> {
            ss.successors(NodeId(u as u32))
                .iter()
                .map(|node| node.0 as usize)
                .filter(|&v| phi_set.contains(v))
                .collect()
        };
        let is_deadlock = |u: usize| ss.successors(NodeId(u as u32)).is_empty();

        // 1. BFS inside φ from the start, keeping parents for the prefix.
        let mut parent = vec![usize::MAX; n];
        let mut seen = vec![false; n];
        let mut order = Vec::new();
        let mut queue = VecDeque::from([s]);
        seen[s] = true;
        while let Some(u) = queue.pop_front() {
            order.push(u);
            for v in succ_in_phi(u) {
                if !seen[v] {
                    seen[v] = true;
                    parent[v] = u;
                    queue.push_back(v);
                }
            }
        }

        // 2. SCCs of the reached φ-subgraph (iterative Tarjan).
        let component = tarjan_components(&order, n, &succ_in_phi);
        let mut component_size = vec![0usize; n];
        for &u in &order {
            component_size[component[u]] += 1;
        }
        let on_cycle = |u: usize| {
            component_size[component[u]] > 1 || succ_in_phi(u).contains(&u)
        };

        // 3. The closest node (BFS order) that can stay in φ forever.
        let anchor = *order.iter().find(|&&u| is_deadlock(u) || on_cycle(u))?;
        let mut prefix = vec![anchor];
        let mut cursor = anchor;
        while parent[cursor] != usize::MAX {
            cursor = parent[cursor];
            prefix.push(cursor);
        }
        prefix.reverse();
        let cycle_start = prefix.len() - 1;

        let mut nodes: Vec<NodeId> = prefix.iter().map(|&u| NodeId(u as u32)).collect();
        if !is_deadlock(anchor) {
            // 4. Close the cycle: BFS from the anchor back to it inside its SCC.
            let scc = component[anchor];
            let mut back = vec![usize::MAX; n];
            let mut visited = vec![false; n];
            let mut queue = VecDeque::new();
            let mut closing = None;
            for v in succ_in_phi(anchor) {
                if v == anchor {
                    closing = Some(anchor);
                    break;
                }
                if component[v] == scc && !visited[v] {
                    visited[v] = true;
                    back[v] = anchor;
                    queue.push_back(v);
                }
            }
            while closing.is_none() {
                let u = queue.pop_front()?;
                for v in succ_in_phi(u) {
                    if v == anchor {
                        closing = Some(u);
                        break;
                    }
                    if component[v] == scc && !visited[v] {
                        visited[v] = true;
                        back[v] = u;
                        queue.push_back(v);
                    }
                }
            }
            let mut cycle = vec![anchor];
            let mut cursor = closing?;
            while cursor != anchor {
                cycle.push(cursor);
                cursor = back[cursor];
            }
            // `cycle` is anchor, last, …, first; walk it forwards.
            cycle[1..].reverse();
            nodes.extend(cycle[1..].iter().map(|&u| NodeId(u as u32)));
            nodes.push(NodeId(anchor as u32));
        }

        let transitions = self.transitions_for_nodes(ss, &nodes);
        Some(PathWitness {
            description: "Path with cycle in φ".to_string(),
            nodes,
            transitions,
            is_infinite: true,
            cycle_start: Some(cycle_start),
        })
    }
}

/// The node where a lasso's cycle starts (the state the path keeps returning to).
fn lasso_entry(witness: &PathWitness, fallback: NodeId) -> NodeId {
    witness
        .cycle_start
        .and_then(|index| witness.nodes.get(index).copied())
        .unwrap_or(fallback)
}

/// Strongly connected components of the subgraph induced by `nodes`
/// (iterative Tarjan). Nodes outside `nodes` get `usize::MAX`.
fn tarjan_components(
    nodes: &[usize],
    n: usize,
    successors: &dyn Fn(usize) -> Vec<usize>,
) -> Vec<usize> {
    let mut in_subgraph = vec![false; n];
    for &u in nodes {
        in_subgraph[u] = true;
    }
    let mut index = vec![usize::MAX; n];
    let mut low = vec![0usize; n];
    let mut on_stack = vec![false; n];
    let mut component = vec![usize::MAX; n];
    let mut stack = Vec::new();
    let mut next_index = 0usize;
    let mut next_component = 0usize;

    for &root in nodes {
        if index[root] != usize::MAX {
            continue;
        }
        // Frames: (node, its successors, position of the next successor).
        let mut frames: Vec<(usize, Vec<usize>, usize)> = Vec::new();
        index[root] = next_index;
        low[root] = next_index;
        next_index += 1;
        stack.push(root);
        on_stack[root] = true;
        frames.push((root, successors(root), 0));

        while let Some(frame) = frames.last_mut() {
            let u = frame.0;
            if frame.2 < frame.1.len() {
                let v = frame.1[frame.2];
                frame.2 += 1;
                if !in_subgraph[v] {
                    continue;
                }
                if index[v] == usize::MAX {
                    index[v] = next_index;
                    low[v] = next_index;
                    next_index += 1;
                    stack.push(v);
                    on_stack[v] = true;
                    frames.push((v, successors(v), 0));
                } else if on_stack[v] {
                    low[u] = low[u].min(index[v]);
                }
                continue;
            }
            frames.pop();
            if let Some(parent) = frames.last() {
                let p = parent.0;
                low[p] = low[p].min(low[u]);
            }
            if low[u] == index[u] {
                while let Some(w) = stack.pop() {
                    on_stack[w] = false;
                    component[w] = next_component;
                    if w == u {
                        break;
                    }
                }
                next_component += 1;
            }
        }
    }
    component
}

/// Create a FixedBitSet with all bits set to 1.
fn all_ones_set(n: usize) -> FixedBitSet {
    let mut set = FixedBitSet::with_capacity(n);
    set.insert_range(..);
    set
}
