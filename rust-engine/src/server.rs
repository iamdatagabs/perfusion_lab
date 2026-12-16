use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::{SecondsFormat, Utc};
use perfusionlab_rust_engine::{simulate, OdeParameters, SimulationError};
use serde::{Deserialize, Serialize};
use std::{env, net::SocketAddr};

#[derive(Clone)]
struct AppState {
    model_name: &'static str,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SimulationRequest {
    initial_flow_l_min: f64,
    target_flow_l_min: f64,
    #[serde(rename = "hemoglobinGdL")]
    hemoglobin_g_dl: f64,
    arterial_saturation: f64,
    systemic_vascular_resistance: f64,
    body_surface_area_m2: f64,
    #[serde(rename = "arterialComplianceMlPerMmHg")]
    arterial_compliance_ml_per_mmhg: f64,
    flow_time_constant_seconds: f64,
    #[serde(rename = "venousPressureMmHg")]
    venous_pressure_mmhg: f64,
    duration_seconds: f64,
    step_seconds: f64,
}

impl From<SimulationRequest> for OdeParameters {
    fn from(value: SimulationRequest) -> Self {
        Self {
            initial_flow_l_min: value.initial_flow_l_min,
            target_flow_l_min: value.target_flow_l_min,
            hemoglobin_g_dl: value.hemoglobin_g_dl,
            arterial_saturation: value.arterial_saturation,
            systemic_vascular_resistance: value.systemic_vascular_resistance,
            body_surface_area_m2: value.body_surface_area_m2,
            arterial_compliance_ml_per_mmhg: value.arterial_compliance_ml_per_mmhg,
            flow_time_constant_seconds: value.flow_time_constant_seconds,
            venous_pressure_mmhg: value.venous_pressure_mmhg,
            duration_seconds: value.duration_seconds,
            step_seconds: value.step_seconds,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SimulationResponse {
    model_version: &'static str,
    integrator: &'static str,
    generated_at: String,
    step_seconds: f64,
    points: Vec<SimulationPoint>,
    model_description: &'static str,
    limitations: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SimulationPoint {
    time_seconds: f64,
    flow_l_min: f64,
    pressure_mm_hg: f64,
    oxygen_delivery_ml_min: f64,
    oxygen_delivery_index_ml_min_m2: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
    model: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ErrorResponse {
    error: String,
}

async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "UP",
        service: "perfusionlab-rust-engine",
        model: state.model_name,
    })
}

async fn simulate_ode(
    Json(request): Json<SimulationRequest>,
) -> Result<Json<SimulationResponse>, ApiError> {
    let parameters = OdeParameters::from(request);
    let result = simulate(&parameters).map_err(ApiError::from)?;
    let points = result
        .points
        .into_iter()
        .map(|point| SimulationPoint {
            time_seconds: point.time_seconds,
            flow_l_min: point.flow_l_min,
            pressure_mm_hg: point.pressure_mmhg,
            oxygen_delivery_ml_min: point.oxygen_delivery_ml_min,
            oxygen_delivery_index_ml_min_m2: point.oxygen_delivery_index_ml_min_m2,
        })
        .collect();

    Ok(Json(SimulationResponse {
        model_version: "0.4.0-rust-http",
        integrator: result.integrator,
        generated_at: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
        step_seconds: result.step_seconds,
        points,
        model_description: "Two-state lumped model: first-order pump-flow response and resistance-compliance pressure compartment.",
        limitations: "Educational mathematical prototype only. Parameters are not patient-specific; no clinical validation, treatment recommendation or use in patient care. Oxygen delivery is a derived estimate, not a dynamic tissue oxygenation model.",
    }))
}

struct ApiError {
    status: StatusCode,
    message: String,
}

impl From<SimulationError> for ApiError {
    fn from(error: SimulationError) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: error.to_string(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(ErrorResponse {
                error: self.message,
            }),
        )
            .into_response()
    }
}

#[tokio::main]
async fn main() {
    let port = env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(8081);
    let address = SocketAddr::from(([0, 0, 0, 0], port));
    let state = AppState {
        model_name: "two-state-rk4-ode",
    };
    let app = Router::new()
        .route("/health", get(health))
        .route("/api/v1/simulations/ode", post(simulate_ode))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("bind Rust engine listener");
    println!("PerfusionLab Rust engine listening on {address}");
    axum::serve(listener, app).await.expect("serve Rust engine");
}


#[cfg(test)]
mod contract_tests {
    use super::*;

    #[test]
    fn accepts_spring_boot_request_field_names() {
        let payload = r#"{
            "initialFlowLMin": 2.5,
            "targetFlowLMin": 4.8,
            "hemoglobinGdL": 10.0,
            "arterialSaturation": 0.98,
            "systemicVascularResistance": 1200.0,
            "bodySurfaceAreaM2": 1.9,
            "arterialComplianceMlPerMmHg": 2.0,
            "flowTimeConstantSeconds": 3.0,
            "venousPressureMmHg": 5.0,
            "durationSeconds": 30.0,
            "stepSeconds": 0.5
        }"#;

        let request: SimulationRequest = serde_json::from_str(payload).unwrap();
        let parameters = OdeParameters::from(request);

        assert_eq!(parameters.hemoglobin_g_dl, 10.0);
        assert_eq!(parameters.arterial_compliance_ml_per_mmhg, 2.0);
        assert_eq!(parameters.venous_pressure_mmhg, 5.0);
    }

    #[test]
    fn serializes_response_fields_for_spring_boot() {
        let point = SimulationPoint {
            time_seconds: 1.0,
            flow_l_min: 4.0,
            pressure_mm_hg: 75.0,
            oxygen_delivery_ml_min: 500.0,
            oxygen_delivery_index_ml_min_m2: 250.0,
        };

        let json = serde_json::to_value(point).unwrap();
        assert_eq!(json["pressureMmHg"], 75.0);
        assert_eq!(json["oxygenDeliveryIndexMlMinM2"], 250.0);
    }
}
