---
id: FR-022
title: "RoleSpec checks that need history, other files or a local policy belong to the consumer"
type: FR
relationships:
  - target: "ix://agent-ix/spec-artifacts-process/US-004"
    type: "satisfies"
  - target: "ix://agent-ix/spec-artifacts-process/FR-020"
    type: "depends_on"
  - target: "ix://agent-ix/spec-artifacts-process/FR-021"
    type: "depends_on"
---
# FR-022: RoleSpec checks that need history, other files or a local policy belong to the consumer

## Description

This module defines a general role structure that any business can use. Some checks an org may want read something other than the role-spec document, such as a version bump compared with a base revision, or a scan of other files that cite a role's rules. Others express one org's way of working, such as a closed list of its own reviewers, or a rule that every rule must have at least one automated measure. A Quire module validates documents and holds no git or cross-repository state, and it should not impose one org's policy on another. This requirement assigns all such checks to the repository or integration that consumes the module, and keeps the module's own examples free of any one org, team or tool.

## Behavior

- A check that compares a role spec with a base revision, reads files other than the role spec and the rubrics it cites, or narrows the module's default lists SHALL live in the consuming repository or integration, not in this module.
- This module SHALL NOT contain code that compares a role spec with a base revision or reads files that cite a role's rules.
- The `RoleSpec` documentation in this module SHALL name `version` as the field a consumer's history checks read.
- This module's `RoleSpec` and `Rubric` skeletons and fixtures SHALL use a neutral example role, and SHALL name no specific company, team, product or tool.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-022-AC-2 | This repository contains no code that compares a role spec with a base revision or scans files that cite a role's rules. | Inspection |
| FR-022-AC-3 | The `RoleSpec` skeleton names `version` as the field a consumer's history checks read. | Test |
| FR-022-AC-4 | The module's positive `RoleSpec` fixture is a neutral example role and validates with the module's own `quire validate`. | Test |
| FR-022-AC-5 | The manifest, mapping, TypeSpec source, schemas, skeletons and role fixtures name no specific company, team or tool. | Test |

## Dependencies

- [FR-020](./FR-020-rolespec-archetype.md) and [FR-021](./FR-021-rolespec-trace-and-cross-row-checks.md).
- A consuming repository pins the module version it installs, so a change to the defaults reaches it only when it bumps the pin.
