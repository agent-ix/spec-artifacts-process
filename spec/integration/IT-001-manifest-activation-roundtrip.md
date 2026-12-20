---
id: IT-001
title: "Manifest activation roundtrip against a mock activation endpoint"
type: IT
relationships:
  - target: "ix://agent-ix/spec-artifacts-process/FR-001"
    type: "verifies"
---
# IT-001: Manifest activation roundtrip

## Objective

Verify the integration boundary between this Module's manifest and the activation endpoint: the manifest can be sent as a request body and is accepted. Without this test, a manifest that cannot be serialized for activation would go undetected.

## Target Integration

The system under test is this Module's manifest. The activation service is a mock of filament-core-service `POST /api/v1/modules/activate`, served over local HTTP by `tests/test_activation.py` until 2026-12-20, when that Python test was removed with the module's Python tooling; this test is pending until a mock activation test exists outside Python. The mock keeps activated modules in memory. It does not apply the service's manifest schema.

## Preconditions

A new mock instance with an empty modules table.

## Inputs

The Module manifest `spec_artifacts_process/manifest.yaml`, sent as a JSON request body.

## Test Procedure

Each step performs one discrete action and has its own success criterion.

1. Start the mock.
   - IT-001-SC-01: the modules table is empty.
2. `POST` the manifest to `/api/v1/modules/activate`.
   - IT-001-SC-02: the endpoint returns 200 OK and a Module row is created.

## Expected Results

The activation returns 200 OK and creates the Module row. The test passes only when every per-step success criterion holds.
