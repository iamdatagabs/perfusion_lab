package com.perfusionlab.simulation.infrastructure;

import com.perfusionlab.simulation.api.OdeSimulationRequest;
import com.perfusionlab.simulation.api.OdeSimulationResponse;
import com.perfusionlab.simulation.domain.OdePerfusionEngine;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.beans.factory.annotation.Qualifier;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.context.annotation.Primary;
import org.springframework.stereotype.Component;
import org.springframework.web.client.ResourceAccessException;
import org.springframework.web.server.ResponseStatusException;
import org.springframework.http.HttpStatus;

/**
 * Selects the configured ODE engine and optionally falls back to Java
 * when the Rust HTTP service cannot be reached. Model-level HTTP errors
 * are not retried against another implementation.
 */
@Component
@Primary
public class OdePerfusionEngineRouter implements OdePerfusionEngine {
    private static final Logger log = LoggerFactory.getLogger(OdePerfusionEngineRouter.class);

    private final OdePerfusionEngine javaEngine;
    private final OdePerfusionEngine rustEngine;
    private final String selectedEngine;
    private final boolean fallbackToJava;

    public OdePerfusionEngineRouter(
        @Qualifier("javaOdePerfusionEngine") OdePerfusionEngine javaEngine,
        @Qualifier("rustOdePerfusionEngine") OdePerfusionEngine rustEngine,
        @Value("${perfusion.ode.engine:java}") String selectedEngine,
        @Value("${perfusion.ode.fallback-to-java:true}") boolean fallbackToJava
    ) {
        this.javaEngine = javaEngine;
        this.rustEngine = rustEngine;
        this.selectedEngine = selectedEngine.trim().toLowerCase();
        this.fallbackToJava = fallbackToJava;

        if (!this.selectedEngine.equals("java") && !this.selectedEngine.equals("rust")) {
            throw new IllegalArgumentException("PERFUSION_ODE_ENGINE must be 'java' or 'rust'.");
        }
    }

    @Override
    public OdeSimulationResponse evaluate(OdeSimulationRequest input) {
        if (selectedEngine.equals("java")) {
            return javaEngine.evaluate(input);
        }

        try {
            return rustEngine.evaluate(input);
        } catch (ResourceAccessException exception) {
            if (!fallbackToJava) {
                throw new ResponseStatusException(
                    HttpStatus.SERVICE_UNAVAILABLE,
                    "Rust ODE engine is unavailable and Java fallback is disabled.",
                    exception
                );
            }
            log.warn("Rust ODE engine is unreachable; falling back to Java implementation.", exception);
            return javaEngine.evaluate(input);
        }
    }
}
