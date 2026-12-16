use perfusionlab_rust_engine::{simulate, OdeParameters};
use std::process::ExitCode;

fn main() -> ExitCode {
    let parameters = OdeParameters {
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
    };

    match simulate(&parameters) {
        Ok(result) => {
            println!("time_seconds,flow_l_min,pressure_mmhg,oxygen_delivery_ml_min,oxygen_delivery_index_ml_min_m2");
            for point in result.points {
                println!(
                    "{:.4},{:.4},{:.4},{:.4},{:.4}",
                    point.time_seconds,
                    point.flow_l_min,
                    point.pressure_mmhg,
                    point.oxygen_delivery_ml_min,
                    point.oxygen_delivery_index_ml_min_m2
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("simulation failed: {error}");
            ExitCode::FAILURE
        }
    }
}
