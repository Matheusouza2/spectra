# Mercury Scripting Language (MSL) examples

Each script shows one modelling approach. RACoN imports only the **structure**
of the `SPN` block (places, initial marking, input/output/inhibitor arcs and
their weights, timed vs. immediate transitions). Delays, phase-type
distributions, `solve(...)`, guards (`enablingFunction`), `weight`,
`serverType`, metrics, other model blocks and `main` are ignored.

| File | Approach |
|------|----------|
| `01_producer_consumer.mercury` | Timed transitions, numeric delays, complementary capacity place |
| `02_mm1k_immediate.mercury` | Immediate transitions + inhibitor arc (M/M/1/K with loss) |
| `03_phase_type_delays.mercury` | Erlang / hypo-exponential delay tuples |
| `04_guards.mercury` | `enablingFunction` guards (ignored → structural over-approximation) |
| `05_conditionals_in_main.mercury` | `if / else` in `main` |
| `06_weighted_arcs.mercury` | Inline `P(k)` weights and `inputWeights`/`outputWeights`/`inhibitorWeights` |
| `07_immediate_conflicts.mercury` | Conflicting immediates with probabilistic `weight` |
| `08_performability_rbd.mercury` | RBD block feeding SPN delays via `solve(...)` |
| `09_parameter_sweep.mercury` | `for ... in [...]` sweep with transient analysis |
| `10_mutual_exclusion.mercury` | `serverType`, computed markings, shared lock |

All scripts are checked by
`cargo test -p racon-parsers --test msl_cookbook_tests examples_msl`.

Syntax beyond the Cookbook listings (`enablingFunction`, `serverType`,
`*Weights`, `transientAnalysis`, non-Erlang distributions) follows Mercury
conventions as best known and has not been validated in Mercury itself.
