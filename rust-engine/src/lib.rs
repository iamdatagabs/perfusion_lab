//! Deterministic two-state ODE solver for PerfusionLab.
//!
//! This is a Rust port of the educational RK4 model currently implemented in
//! `backend/src/main/java/com/perfusionlab/simulation/domain/RungeKuttaOdePerfusionModel.java`.
//! It deliberately preserves the same state equations, internal stability step,
//! units and four-decimal output rounding to support parity checks.
//!
//! This model is not clinically validated and must never be used for patient care.

const SVR_DYN_TO_MMHG_S_PER_ML: f64 = 1333.22;
const MAX_POINTS: usize = 3601;
const EPSILON: f64 = 1.0e-12;

#[derive(Debug, Clone, Copy)]
pub struct OdeParameters {
    pub initial_flow_l_min: f64,
    pub target_flow_l_min: f64,
    pub hemoglobin_g_dl: f64,
    pub arterial_saturation: f64,
    pub systemic_vascular_resistance: f64,
    pub body_surface_area_m2: f64,
    pub arterial_compliance_ml_per_mmhg: f64,
    pub flow_time_constant_seconds: f64,
    pub venous_pressure_mmhg: f64,
    pub duration_seconds: f64,
    pub step_seconds: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OdePoint {
    pub time_seconds: f64,
    pub flow_l_min: f64,
    pub pressure_mmhg: f64,
    pub oxygen_delivery_ml_min: f64,
    pub oxygen_delivery_index_ml_min_m2: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OdeResult {
    pub model_version: &'static str,
    pub integrator: &'static str,
    pub step_seconds: f64,
    pub points: Vec<OdePoint>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimulationError {
    InvalidParameter(&'static str),
    TooManyPoints,
}

impl std::fmt::Display for SimulationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidParameter(name) => write!(f, "invalid simulation parameter: {name}"),
            Self::TooManyPoints => {
                write!(f, "simulation exceeds 3601 points; increase step_seconds")
            },
        }
    }
}

impl std::error::Error for SimulationError {}

#[derive(Debug, Clone, Copy)]
struct State {
    flow: f64,
    pressure: f64,
}

impl OdeParameters {
    /// Validate the same public parameter ranges as the Java API request.
    pub fn validate(&self) -> Result<(), SimulationError> {
        let ranges = [
            ("initial_flow_l_min", self.initial_flow_l_min, 0.1, 10.0),
            ("target_flow_l_min", self.target_flow_l_min, 0.1, 10.0),
            ("hemoglobin_g_dl", self.hemoglobin_g_dl, 1.0, 25.0),
            ("arterial_saturation", self.arterial_saturation, 0.50, 1.0),
            (
                "systemic_vascular_resistance",
                self.systemic_vascular_resistance,
                100.0,
                5000.0,
            ),
            ("body_surface_area_m2", self.body_surface_area_m2, 0.3, 3.0),
            (
                "arterial_compliance_ml_per_mmhg",
                self.arterial_compliance_ml_per_mmhg,
                0.1,
                10.0,
            ),
            (
                "flow_time_constant_seconds",
                self.flow_time_constant_seconds,
                0.1,
                60.0,
            ),
            ("venous_pressure_mmhg", self.venous_pressure_mmhg, 0.0, 30.0),
            ("duration_seconds", self.duration_seconds, 0.1, 3600.0),
            ("step_seconds", self.step_seconds, 0.01, 5.0),
        ];
        for (name, value, min, max) in ranges {
            if !value.is_finite() || value < min || value > max {
                return Err(SimulationError::InvalidParameter(name));
            }
        }
        if self.duration_seconds / self.step_seconds > (MAX_POINTS - 1) as f64 {
            return Err(SimulationError::TooManyPoints);
        }
        Ok(())
    }
}

/// Run the two-state lumped perfusion model with fixed-output-interval RK4.
///
/// The integrator subdivides each requested output interval using
/// min(flow time constant, R*C) / 5, matching the Java implementation.
pub fn simulate(parameters: &OdeParameters) -> Result<OdeResult, SimulationError> {
    parameters.validate()?;

    let steps = (parameters.duration_seconds / parameters.step_seconds).ceil() as usize;
    if steps + 1 > MAX_POINTS {
        return Err(SimulationError::TooManyPoints);
    }

    let resistance = parameters.systemic_vascular_resistance / SVR_DYN_TO_MMHG_S_PER_ML;
    let pressure_time_constant = resistance * parameters.arterial_compliance_ml_per_mmhg;
    let stable_internal_step = parameters
        .flow_time_constant_seconds
        .min(pressure_time_constant)
        / 5.0;

    let initial_pressure = parameters.venous_pressure_mmhg
        + (parameters.initial_flow_l_min * 1000.0 / 60.0) * resistance;
    let mut state = State {
        flow: parameters.initial_flow_l_min,
        pressure: initial_pressure,
    };
    let mut time = 0.0;
    let mut points = Vec::with_capacity(steps + 1);
    points.push(make_point(time, state, parameters));

    for _ in 0..steps {
        let output_interval = parameters
            .step_seconds
            .min(parameters.duration_seconds - time);
        let mut remaining = output_interval;
        while remaining > EPSILON {
            let h = stable_internal_step.min(remaining);
            state = rk4(state, h, parameters);
            time += h;
            remaining -= h;
        }
        if (time - parameters.duration_seconds).abs() < 1.0e-8 {
            time = parameters.duration_seconds;
        }
        points.push(make_point(time, state, parameters));
    }

    Ok(OdeResult {
        model_version: "0.3.0-rust-ode-prototype",
        integrator: "RK4_FIXED_STEP",
        step_seconds: parameters.step_seconds,
        points,
    })
}

fn derivative(state: State, p: &OdeParameters) -> State {
    let resistance = p.systemic_vascular_resistance / SVR_DYN_TO_MMHG_S_PER_ML;
    let flow_ml_per_second = state.flow * 1000.0 / 60.0;
    let outflow_ml_per_second = (state.pressure - p.venous_pressure_mmhg) / resistance;
    State {
        flow: (p.target_flow_l_min - state.flow) / p.flow_time_constant_seconds,
        pressure: (flow_ml_per_second - outflow_ml_per_second) / p.arterial_compliance_ml_per_mmhg,
    }
}

fn add_scaled(state: State, derivative: State, factor: f64) -> State {
    State {
        flow: state.flow + factor * derivative.flow,
        pressure: state.pressure + factor * derivative.pressure,
    }
}

fn rk4(state: State, h: f64, p: &OdeParameters) -> State {
    let k1 = derivative(state, p);
    let k2 = derivative(add_scaled(state, k1, h / 2.0), p);
    let k3 = derivative(add_scaled(state, k2, h / 2.0), p);
    let k4 = derivative(add_scaled(state, k3, h), p);
    State {
        flow: state.flow + h * (k1.flow + 2.0 * k2.flow + 2.0 * k3.flow + k4.flow) / 6.0,
        pressure: state.pressure
            + h * (k1.pressure + 2.0 * k2.pressure + 2.0 * k3.pressure + k4.pressure) / 6.0,
    }
}

fn make_point(time: f64, state: State, p: &OdeParameters) -> OdePoint {
    let oxygen_content = 1.34 * p.hemoglobin_g_dl * p.arterial_saturation;
    let oxygen_delivery = state.flow * 10.0 * oxygen_content;
    OdePoint {
        time_seconds: round4(time),
        flow_l_min: round4(state.flow),
        pressure_mmhg: round4(state.pressure),
        oxygen_delivery_ml_min: round4(oxygen_delivery),
        oxygen_delivery_index_ml_min_m2: round4(oxygen_delivery / p.body_surface_area_m2),
    }
}

fn round4(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> OdeParameters {
        OdeParameters {
            initial_flow_l_min: 2.5,
            target_flow_l_min: 4.8,
            hemoglobin_g_dl: 10.0,
            arterial_saturation: 0.98,
            systemic_vascular_resistance: 1200.0,
            body_surface_area_m2: 1.9,
            arterial_compliance_ml_per_mmhg: 2.0,
            flow_time_constant_seconds: 3.0,
            venous_pressure_mmhg: 5.0,
            duration_seconds: 30.0,
            step_seconds: 0.5,
        }
    }

    #[test]
    fn produces_initial_and_final_points() {
        let result = simulate(&sample()).unwrap();
        assert_eq!(result.points.len(), 61);
        assert_eq!(result.points.first().unwrap().time_seconds, 0.0);
        assert_eq!(result.points.last().unwrap().time_seconds, 30.0);
        assert_eq!(result.integrator, "RK4_FIXED_STEP");
    }

    #[test]
    fn flow_converges_towards_target() {
        let p = sample();
        let result = simulate(&p).unwrap();
        let initial = result.points.first().unwrap().flow_l_min;
        let final_flow = result.points.last().unwrap().flow_l_min;
        assert!(final_flow > initial);
        assert!(final_flow < p.target_flow_l_min);
        assert!((final_flow - p.target_flow_l_min).abs() < 0.001);
    }

    #[test]
    fn derives_oxygen_delivery_and_index() {
        let result = simulate(&sample()).unwrap();
        let point = result.points.last().unwrap();
        assert!(point.oxygen_delivery_ml_min > 0.0);
        assert!(
            (point.oxygen_delivery_index_ml_min_m2 - point.oxygen_delivery_ml_min / 1.9).abs()
                < 0.0001
        );
    }

    #[test]
    fn rejects_non_finite_and_out_of_range_parameters() {
        let mut p = sample();
        p.target_flow_l_min = f64::NAN;
        assert_eq!(
            simulate(&p),
            Err(SimulationError::InvalidParameter("target_flow_l_min"))
        );
        let mut p = sample();
        p.step_seconds = 0.001;
        assert_eq!(
            simulate(&p),
            Err(SimulationError::InvalidParameter("step_seconds"))
        );
    }

    #[test]
    fn rejects_excessive_output_points() {
        let mut p = sample();
        p.duration_seconds = 3600.0;
        p.step_seconds = 0.01;
        assert_eq!(simulate(&p), Err(SimulationError::TooManyPoints));
    }

    #[test]
    fn final_interval_is_clamped_to_requested_duration() {
        let mut p = sample();
        p.duration_seconds = 1.1;
        p.step_seconds = 0.5;
        let result = simulate(&p).unwrap();
        assert_eq!(result.points.last().unwrap().time_seconds, 1.1);
    }
}
