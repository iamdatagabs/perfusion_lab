package com.perfusionlab.simulation.domain;

import com.perfusionlab.simulation.api.OdeSimulationRequest;
import com.perfusionlab.simulation.api.OdeSimulationResponse;

/**
 * Engine boundary for the educational ODE preview.
 * Implementations must preserve the API response contract.
 */
public interface OdePerfusionEngine {
    OdeSimulationResponse evaluate(OdeSimulationRequest input);
}
