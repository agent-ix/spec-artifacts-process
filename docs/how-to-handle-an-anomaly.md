---
type: how-to
description: "Record an observed anomaly, assess its impact, and document its disposition."
---

# How to handle an anomaly

Use an anomaly record to track an observed difference between expected and actual behavior through assessment, repair, and release disposition.

## Steps

1. Run `quoin module ensure-defaults`. Set `PROCESS_MODULE` to the installed Process module directory from `quoin module list`, then copy its `Anomaly` skeleton into the repository's `spec/anomalies/` directory:

```bash
mkdir -p spec/anomalies
cp "$PROCESS_MODULE/skeletons/Anomaly.md" spec/anomalies/AN-001.md
```

`PROCESS_MODULE` is the installed module directory that contains `manifest.yaml`. Give the record a unique ID and describe what happened, where it happened, and what behavior was expected.

2. Fill the `## Safety Impact Assessment` table. Then set `status: assessed`, set `safety_impact` to `impacting` or `none`, and set `severity` to `minor`, `major` or `critical` as a person's assessment.

For example:

```markdown
| Kind | Target | Impact | Rationale |
|---|---|---|---|
| Requirement | FR-014-AC-2 | Affects | Import returned success before the digest check completed. |
```

The impact table records the supporting rationale.

3. For a fixed anomaly, set `status: resolved` and `resolution: fixed`. Add a Fix Verification row naming the criterion or test that confirms the repair.

For an anomaly released without a fix, add a Release Rationale row with the author's name and reason. For a closed anomaly, set `closed_by` to the person who closed it.

4. From the repository root, validate the document with the Process module:

```bash
quire validate spec/anomalies/AN-001.md --module "$PROCESS_MODULE"
```

Quire reports structural errors such as a missing severity or an incomplete assessment table. Before closing the record, run `quoin anomaly check .` from the repository root to check status transitions against Git history.

## Result

The anomaly validates with its impact assessment and disposition present. The history check confirms each status transition in Git.
