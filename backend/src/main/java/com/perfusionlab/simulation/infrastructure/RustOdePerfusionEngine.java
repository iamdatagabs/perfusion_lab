package com.perfusionlab.simulation.infrastructure;

import com.perfusionlab.simulation.api.OdeSimulationRequest;
import com.perfusionlab.simulation.api.OdeSimulationResponse;
import com.perfusionlab.simulation.domain.OdePerfusionEngine;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.http.HttpStatusCode;
import org.springframework.stereotype.Component;
import org.springframework.web.client.RestClient;
import org.springframework.web.client.RestClientResponseException;
import org.springframework.web.server.ResponseStatusException;

/**
 * HTTP adapter for the independently deployable Rust RK4 service.
 */
@Component("rustOdePerfusionEngine")
public class RustOdePerfusionEngine implements OdePerfusionEngine {
    private final RestClient restClient;

    public RustOdePerfusionEngine(
        RestClient.Builder builder,
        @Value("${perfusion.ode.rust.base-url:http://localhost:8081}") String baseUrl
    ) {
        this.restClient = builder.baseUrl(baseUrl).build();
    }

    @Override
    public OdeSimulationResponse evaluate(OdeSimulationRequest input) {
        try {
            OdeSimulationResponse response = restClient.post()
                .uri("/api/v1/simulations/ode")
                .body(input)
                .retrieve()
                .body(OdeSimulationResponse.class);

            if (response == null) {
                throw new IllegalStateException("Rust ODE engine returned an empty response.");
            }
            return response;
        } catch (RestClientResponseException exception) {
            throw new ResponseStatusException(
                HttpStatusCode.valueOf(exception.getStatusCode().value()),
                exception.getResponseBodyAsString(),
                exception
            );
        }
    }
}
