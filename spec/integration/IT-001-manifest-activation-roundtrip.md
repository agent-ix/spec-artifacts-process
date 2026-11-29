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

Verify the integration boundary between this Module's manifest and the activation endpoint: activating the manifest against empty tables shall land every declared contribution, and re-activating the same manifest shall be an idempotent no-op. Without this test, a manifest that cannot be sent as a request body or that declares a name twice would go undetected.

## Target Integration

The system under test is this Module's manifest. The activation service is a mock of filament-core-service `POST /api/v1/modules/activate`, served over local HTTP by `tests/test_activation.py`. The mock keeps modules and contribution tables in memory and treats the same name, version and SHA-256 content hash as a no-op. It does not apply the service's manifest schema.

## Preconditions

A new mock instance with empty modules and contribution tables.

## Inputs

The Module manifest `spec_artifacts_process/manifest.yaml`, sent as a JSON request body. The same content is submitted twice to exercise the idempotency path.

## Test Procedure

Each step performs one discrete action and has its own success criterion.

1. Start the mock.
   - IT-001-SC-01: the modules table is empty.
2. `POST` the manifest to `/api/v1/modules/activate`.
   - IT-001-SC-02: the endpoint returns 200 OK and a Module row is created.
3. Read the mock's archetype, object-type and artifact-type tables.
   - IT-001-SC-03: each declared contribution has exactly one row.
4. Re-`POST` the same manifest to `/api/v1/modules/activate`.
   - IT-001-SC-04: activation is an idempotent no-op (same module id, no added rows).

## Expected Results

The first activation returns 200 OK, creates the Module row, and registers every declared archetype, object type and artifact type once. The second activation reports a skip with the same module id and no added rows. The test passes only when every per-step success criterion holds.
