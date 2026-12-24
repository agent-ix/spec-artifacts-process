---
id: SAM-001
title: Signed artifact manifest
type: SignedArtifactManifest
schema: signed-artifact-manifest/v1
content:
  name: package.pdf
  byteLength: 1024
  sha256: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
source:
  repository: ix://example-org/example-repository/spec
  commit: "1111111111111111111111111111111111111111"
profile:
  path: submissions/example.yaml
  blob: "2222222222222222222222222222222222222222"
  sha256: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
items:
  - sectionId: "3"
    itemId: ITEM-1
    disposition: supplied
  - sectionId: "4"
    itemId: ITEM-2
    disposition: accepted
    confirmation:
      path: evidence/statement.pdf
      revision: "3333333333333333333333333333333333333333"
signature:
  format: detached-v1
  purpose: signed-artifact-manifest
  signer: reviewer@example.invalid
---

# Signed artifact manifest: example

The signature is detached and covers the exact serialized manifest bytes.
