---
id: NFR-002
title: "Checksum verification latency"
type: NFR
quality_attribute: performance_efficiency
relationships:
  - target: "ix://agent-ix/anomaly/HAZ-001"
    type: "mitigates"
  - target: "ix://agent-ix/anomaly/HAZ-002"
    type: "mitigates"
  - target: "ix://agent-ix/anomaly/HAZ-003"
    type: "mitigates"
---
# NFR-002: Checksum verification latency

## Statement

The system SHALL verify a 10 MiB artifact's checksum within one second at p95.

## Measurement and Evaluation

| Metric | Target | Threshold | Method |
|--------|--------|-----------|--------|
| Verification p95 | 500 ms | 1 s | Load Benchmark |

## Verification

A benchmark verifies 10 MiB artifacts and reads the p95 latency.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| NFR-002-AC-1 | Verifying a 10 MB artifact completes within one second. | Test |
