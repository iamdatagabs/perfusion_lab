# PerfusionLab Rust ODE Engine

A standalone Rust implementation of the two-state educational ODE model currently implemented in Java by `RungeKuttaOdePerfusionModel`.

## Scope

- Fixed-step output trajectory using classical fourth-order Runge–Kutta (RK4).
- Same two state variables as Java: pump flow (L/min) and lumped arterial-equivalent pressure (mmHg).
- Same resistance conversion, pressure time constant, internal stability substeps, oxygen-delivery derivation and four-decimal rounding.
- Parameter-range validation aligned with the Java request record.
- CSV example executable for local inspection and reproducible experiments.

The Rust crate is currently a standalone numerical module. It is **not yet wired into the Spring Boot API or RabbitMQ worker pools**; Java remains the production-facing API implementation until an explicit adapter and parity tests are added.

## Run

From the repository root:

```bash
cd rust-engine
cargo test
cargo run --release
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

The executable writes a 30-second sample trajectory to standard output as CSV.

## Benchmark

A fair Java/Rust comparison must use identical inputs, output intervals, machine, warm-up policy and number of repetitions. Compare the final numeric trajectories as well as elapsed time; do not infer a performance gain from language choice alone. Record compiler/JVM versions and hardware with any published result.

## Model limitations

This is an educational mathematical prototype, not a clinically validated model, medical device or clinical decision-support system. Parameters are abstract and must not be used to guide patient care.
