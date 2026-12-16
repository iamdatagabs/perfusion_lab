package com.perfusionlab.simulation.infrastructure;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

import com.perfusionlab.simulation.api.OdeSimulationRequest;
import com.perfusionlab.simulation.api.OdeSimulationResponse;
import com.perfusionlab.simulation.domain.OdePerfusionEngine;
import java.time.Instant;
import java.util.List;
import org.junit.jupiter.api.Test;
import org.springframework.web.client.ResourceAccessException;
import org.springframework.web.server.ResponseStatusException;

class OdePerfusionEngineRouterTest {
    private final OdeSimulationRequest request = new OdeSimulationRequest(
        2.5, 4.8, 10.0, 0.98, 1200.0, 1.9, 2.0, 3.0, 5.0, 30.0, 0.5
    );
    private final OdeSimulationResponse javaResponse = response("0.2.0-java");
    private final OdeSimulationResponse rustResponse = response("0.4.0-rust-http");

    @Test
    void usesJavaWhenJavaIsSelected() {
        OdePerfusionEngine java = mock(OdePerfusionEngine.class);
        OdePerfusionEngine rust = mock(OdePerfusionEngine.class);
        when(java.evaluate(request)).thenReturn(javaResponse);

        OdePerfusionEngineRouter router = new OdePerfusionEngineRouter(java, rust, "java", true);

        assertEquals(javaResponse, router.evaluate(request));
        verify(java).evaluate(request);
        verify(rust, never()).evaluate(request);
    }

    @Test
    void usesRustWhenRustIsSelectedAndAvailable() {
        OdePerfusionEngine java = mock(OdePerfusionEngine.class);
        OdePerfusionEngine rust = mock(OdePerfusionEngine.class);
        when(rust.evaluate(request)).thenReturn(rustResponse);

        OdePerfusionEngineRouter router = new OdePerfusionEngineRouter(java, rust, "rust", true);

        assertEquals(rustResponse, router.evaluate(request));
        verify(rust).evaluate(request);
        verify(java, never()).evaluate(request);
    }

    @Test
    void fallsBackToJavaWhenRustCannotBeReached() {
        OdePerfusionEngine java = mock(OdePerfusionEngine.class);
        OdePerfusionEngine rust = mock(OdePerfusionEngine.class);
        when(rust.evaluate(request)).thenThrow(new ResourceAccessException("connection refused"));
        when(java.evaluate(request)).thenReturn(javaResponse);

        OdePerfusionEngineRouter router = new OdePerfusionEngineRouter(java, rust, "rust", true);

        assertEquals(javaResponse, router.evaluate(request));
        verify(java).evaluate(request);
    }

    @Test
    void returnsServiceUnavailableWhenFallbackIsDisabled() {
        OdePerfusionEngine java = mock(OdePerfusionEngine.class);
        OdePerfusionEngine rust = mock(OdePerfusionEngine.class);
        when(rust.evaluate(request)).thenThrow(new ResourceAccessException("connection refused"));

        OdePerfusionEngineRouter router = new OdePerfusionEngineRouter(java, rust, "rust", false);

        ResponseStatusException exception = assertThrows(
            ResponseStatusException.class,
            () -> router.evaluate(request)
        );
        assertEquals(503, exception.getStatusCode().value());
        verify(java, never()).evaluate(request);
    }

    private static OdeSimulationResponse response(String version) {
        return new OdeSimulationResponse(
            version, "RK4_FIXED_STEP", Instant.EPOCH, 0.5, List.of(), "test model", "test only"
        );
    }
}
