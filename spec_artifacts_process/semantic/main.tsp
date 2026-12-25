import "@typespec/json-schema";
import "@agent-ix/semantic-core";

using TypeSpec.JsonSchema;
using AgentIx.Semantic.Core;

/**
 * Semantic data models of the spec-artifacts-process module (FR-009, ticket
 * agent-ix/spec-artifacts-process#78).
 *
 * One model per declared process artifact type. Each model is the typed form of
 * the record the archetype's `body_extraction` locators already extract, plus
 * the frontmatter identity, relationships and provenance. The Markdown is the
 * authority and the record is a derived projection (FR-011). `DossierDocument`
 * is the one model with no `provenance`: a generated dossier document is
 * identified by the git commit that holds it (FR-018), so no digest is recorded.
 *
 * Every model describes an **authored definition** or an **authored evidence
 * act** (FR-013). None carries a run identifier, a run timestamp, a duration, a
 * pass/fail count, a log location or a run artefact: those belong to the
 * evidence store, whose schemas are owned by Engineering Assurance and quoin.
 * `SignedArtifactManifest` is the exception: it is generated signed-artifact
 * metadata, not an authored process record or a run-evidence record.
 *
 * Scalar patterns and enums for authored artifact records match
 * `spec_artifacts_process/manifest.yaml`. The generated
 * `SignedArtifactManifest` contract defines its own generic closed values
 * here because it is not a frontmatter-authored record.
 */
@jsonSchema("https://schemas.agent-ix.org/agent-ix/spec-artifacts-process/")
namespace AgentIx.SpecArtifactsProcess;

// ---------------------------------------------------------------------------
// Scalars
// ---------------------------------------------------------------------------

/** A non-empty string; the base of every prose cell and every name. */
@minLength(1)
scalar NonEmptyText extends string;

/**
 * Document id of the artifact types whose frontmatter schema pins
 * `^[A-Z]{2,4}-[0-9]+$` — ADR, Review, SpecReview, Finding, Feedback,
 * TestMatrix, TestMatrixIndex, SuiteRegistry and Inspections.
 */
@pattern("^[A-Z]{2,4}-[0-9]+$")
scalar UpperDocId extends string;

/**
 * Document id of `Plan` and `Task`, whose frontmatter schemas pin
 * `^[A-Za-z]{2,4}-[0-9]+$` — the minted forms are `Plan-001` and `Task-001`,
 * which are mixed case and would fail the upper-only pattern.
 */
@pattern("^[A-Za-z]{2,4}-[0-9]+$")
scalar MixedDocId extends string;

/** IntendedUse document identifier. */
@pattern("^IU-[0-9]{3}$")
scalar IntendedUseId extends string;

/** FeatureRiskRating document identifier. */
@pattern("^FRR-[0-9]{3}$")
scalar FeatureRiskRatingId extends string;

/** `Standard` document id; its frontmatter schema pins `^[A-Za-z]{2,}-[0-9]+$` (no upper bound on the prefix length). */
@pattern("^[A-Za-z]{2,}-[0-9]+$")
scalar StandardDocId extends string;

/**
 * An RFC 3339 `date-time` instant in its upper-case `T` and `Z` form, for
 * example `2026-11-01T00:00:00Z`. Written as a pattern because the frontmatter
 * schema cannot rely on a `format` assertion being enforced.
 */
@pattern("^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$")
scalar Rfc3339Instant extends string;

/** A findings ROW id inside a SpecReview (`FND-1`). Deliberately not the `Finding` document namespace, which is `FIND-` (FR-008, FR-013). */
@pattern("^FND-[0-9]+$")
scalar FindingRowId extends string;

/** A cross-module integration scenario id in a TestMatrixIndex (`INT-1`). */
@pattern("^INT-[0-9]+$")
scalar IntegrationId extends string;

/** A knowingly-uncovered coverage-gap id in a TestMatrixIndex (`GAP-1`). */
@pattern("^GAP-[0-9]+$")
scalar GapId extends string;

/** A suite id in a SuiteRegistry. Structured, doc-scoped and never renumbered: everything joins on it. */
@pattern("^SUITE-[0-9]+$")
scalar SuiteId extends string;

/** An inspection-act id in an Inspections record. */
@pattern("^INSP-[0-9]+$")
scalar InspectionId extends string;

/**
 * A test-case row id. The segmented forms the ecosystem authors (`TC-060-01`,
 * `TC-SB-001`, `IT-001-HEADER-PARSE`) are legal; the prefix set is `TC` and `IT`
 * because those are the only two artifact types any module mints test ids for
 * (CR-019). Copied verbatim from the manifest's `id_pattern`.
 */
@pattern("^(TC|IT)(-[A-Za-z0-9]+)*-[0-9]+[A-Za-z0-9]*(-[A-Za-z0-9]+)*$")
scalar TestRowId extends string;

/**
 * A status marker: exactly the four the manifest admits.
 *
 * `⚠️` is absent and stays absent. CR-031 retired it because
 * `traceability.status` classed it as nothing, so `class_of` returned `Unknown`
 * and every row carrying it was exempt from the status-lie check by
 * construction (quire-rs CR-083). The `quoin:spec-matrix` skill still documents
 * it as valid; the skill is the defect (agent-ix/quoin#337), not this pattern.
 */
enum StatusMarker {
  complete: "✅",
  failed: "❌",
  inProgress: "🚧",
  retired: "⛔",
}

/**
 * Test-case type. The same fourteen values as `traceability.vocabularies.test_type`,
 * the TestMatrix `Type` column and the SuiteRegistry `Evidence Kind` column —
 * CR-015's one vocabulary, three uses, restated a fourth time because
 * `from_vocabulary` does not exist yet (quire-rs#146). The manifest test keeps
 * every copy honest.
 */
enum TestType {
  Unit,
  Integration,
  E2E,
  Property,
  Fuzz,
  Benchmark,
  Static,
  Compile,
  Snapshot,
  Manual,
  Eval,
  Inspection,
  Analysis,
  Demonstration,
}

/** Test-case priority; the manifest's `column_choices.Priority`. */
enum Priority {
  P0,
  P1,
  P2,
  P3,
  P4,
}

/** Finding severity: how urgently to look. Orthogonal to `EscapeCause`. */
enum Severity {
  low,
  medium,
  high,
}

/**
 * Which layer let a defect through (FR-008). Orthogonal to `Severity`, and the
 * only axis that answers the question. The fourth value is the one to watch: the
 * only cause that does not indict the specification, and the only one a green
 * Test Matrix would have called healthy.
 */
enum EscapeCause {
  missingRequirement: "missing-requirement",
  wrongRequirement: "wrong-requirement",
  correctRequirementNoEvidence: "correct-requirement-no-evidence",
  implementationBugDespiteEvidence: "implementation-bug-despite-evidence",
}

/** The verdict of one inspection act. */
enum Verdict {
  Pass,
  Fail,
  Waived,
}

/** The analysis a SpecReview carries; the enum its frontmatter schema declares. */
enum AnalysisKind {
  base,
  failureDomain: "failure-domain",
  integrity,
  dependency,
  evidence,
  riskComplexity: "risk-complexity",
  scopeBoundary: "scope-boundary",
  gapAnalysis: "gap-analysis",
  earsConformance: "ears-conformance",
  architectureEvaluation: "architecture-evaluation",
  criterionStrength: "criterion-strength",
  codeReview: "code-review",
  specCorrectness: "spec-correctness",
}

/** Scope of a human-authored FeatureRiskRating. */
enum FeatureRatingScope { supplier, adopter }

/** Human-authored feature rating. No default or computed value is defined. */
enum FeatureRatingValue { high_process_risk, not_high_process_risk }

/** Lifecycle of a feature risk rating record. */
enum FeatureRiskRatingStatus { proposed, accepted }

/** Initial tool-validation packages covered by this module. */
enum IntendedUseTool {
  quoin,
  quireRs: "quire-rs",
  quireCli: "quire-cli",
  engineeringAssurance: "engineering-assurance",
  filamentAnalyze: "filament-analyze",
}

/** How much of the spec a SpecReview covered. */
enum ReviewSet {
  base,
  all,
  subset,
}

/** Feedback thread lifecycle. Anchor resolution is computed at load time and is not part of the record. */
enum FeedbackStatus {
  open,
  addressed,
  resolved,
}

/** A free-form passage comment, or a decision on a review finding. */
enum FeedbackKind {
  comment,
  triage,
}

/** The decision a `triage` feedback records. */
enum FeedbackDecision {
  Fix,
  Dismiss,
  Defer,
}

/** ADR lifecycle, from the `adr` archetype's declared `composition.states`. */
enum AdrState {
  proposed,
  accepted,
  superseded,
  rejected,
}

/** Anomaly lifecycle status; the legal moves between members are judged over git history by quoin, not by this model. */
enum AnomalyStatus {
  identified,
  assessed,
  resolved,
  closed,
}

/** How a resolved or closed anomaly ended. */
enum AnomalyResolution {
  fixed,
  `not-a-defect`,
  duplicate,
  `wont-fix`,
}

/** A person-assigned anomaly severity. No default and never derived from another field (FR-014). */
enum AnomalySeverity {
  minor,
  major,
  critical,
}

/** The document a dossier carries; the record and frontmatter schemas both enumerate it (FR-018). */
enum DossierKind {
  srs,
  architecture,
  `trace-matrix`,
  rmm,
  `verification-report`,
  soup,
  anomalies,
  `risk-management`,
  `risk-management-plan`,
  `release-record`,
  `threat-model`,
  `records-of-processing`,
  `cybersecurity-risk-assessment`,
  `vulnerability-management-plan`,
  `software-description`,
  `documentation-level-decision`,
  `software-design-specification`,
  `device-description`,
  `submission-package`,
  `security-controls`,
  `approval-trail`,
  incidents,
  `exposure-report`,
  `transformation-report`,
  `control-period`,
  `change-report`,
  `lifecycle-practices`,
  `development-plan`,
  `configuration-management-plan`,
  `design-reviews`,
  `design-history-file`,
}

/** What a fix-verification row points at: an acceptance criterion or a test case. */
enum VerificationKind {
  Criterion,
  Test,
}

/** Whether the anomaly's safety impact has been assessed, and with what outcome. */
enum SafetyImpact {
  unassessed,
  none,
  impacting,
}

/** What an assessment row points at. */
enum AssessmentKind {
  Requirement,
  Hazard,
  None,
}

/** How the anomaly bears on the row's target. `None` is admitted only on a row of kind `None`. */
enum AssessmentImpact {
  Affects,
  Mitigates,
  Introduces,
  Unaffected,
  None,
}

/**
 * A reference token authored in an assessment `Target` cell: an `FR`/`NFR`/
 * acceptance-criterion id or a hazard id. No hazard id pattern is assumed
 * (FR-015), so the shape is any token without whitespace; existence and kind
 * are the engine's reference diagnostics, never part of the record.
 */
@pattern("^\\S+$")
scalar AssessmentTarget extends string;

/**
 * A `closed_by` value that is a named person in shape: non-empty after
 * trimming and not one of the placeholders `n/a`, `none`, `unknown`, `tbd`,
 * `-`, compared case-insensitively. Whether the name is a real person is the
 * commit author's attribution, not this pattern's.
 */
@pattern("^(?![ \\t]*([nN]/[aA]|[nN][oO][nN][eE]|[uU][nN][kK][nN][oO][wW][nN]|[tT][bB][dD]|-)[ \\t]*$)[ \\t]*\\S")
scalar ClosedBy extends string;

/**
 * A fix-verification `Target` token: an acceptance-criterion id or a test-case
 * id, beginning with a letter or digit so that `-` and an empty cell are not
 * references (FR-015). Existence and kind are the engine's reference
 * diagnostics, never part of the record.
 */
@pattern("^[A-Za-z0-9]\\S*$")
scalar VerificationTarget extends string;

/**
 * A release-rationale cell that is written text in shape: non-empty after
 * trimming and not one of the placeholders `n/a`, `none`, `unknown`, `tbd`,
 * `-`, compared case-insensitively (the `closed_by` rule, FR-014). Whether the
 * author is a real person is the commit author's attribution, not this pattern's.
 */
@pattern("^(?![ \\t]*([nN]/[aA]|[nN][oO][nN][eE]|[uU][nN][kK][nN][oO][wW][nN]|[tT][bB][dD]|-)[ \\t]*$)[ \\t]*\\S")
scalar NamedText extends string;

/** A relationship verb from the module's `allowed_links` registries. */
@pattern("^[a-z][a-z0-9_]*$")
scalar EdgeVerb extends string;

/** A relationship target: an `ix://` identity, as every frontmatter schema requires. */
@pattern("^ix://.+$")
scalar IxTarget extends string;

/** Relationship cardinality as authored (`1:1`, `1:N`, `0..1`); each side is a number, a letter token, or `*`, optionally a `..` range. */
@pattern("^[0-9A-Za-z*]+(\\.\\.[0-9A-Za-z*]+)?(:[0-9A-Za-z*]+(\\.\\.[0-9A-Za-z*]+)?)?$")
scalar Cardinality extends string;

/** SHA-256 over the document bytes, `sha256:<64 hex>`. */
@pattern("^sha256:[0-9a-f]{64}$")
scalar Sha256Digest extends string;

/** Lowercase hexadecimal SHA-256 digest of unnormalised artifact bytes. */
@pattern("^[0-9a-f]{64}$")
scalar RawSha256Digest extends string;

/** A complete Git object id for a SHA-1 or SHA-256 repository. */
@pattern("^([0-9a-f]{40}|[0-9a-f]{64})$")
scalar FullObjectId extends string;

/** A non-negative byte count, including artifacts larger than 2 GiB. */
@minValue(0)
scalar ByteLength extends integer;

/** A stable identifier for a section or an item within that section. */
@minLength(1)
scalar ArtifactItemId extends string;

/**
 * The generic detached-signature representation currently supported by this
 * contract. `detached-v1` is the SSHSIG wire format; the signature namespace is
 * supplied by the separate fixed-purpose field.
 */
enum DetachedSignatureFormat {
  detachedV1: "detached-v1",
}

/** Whether a profile item was ordinarily supplied or explicitly accepted. */
enum ArtifactItemDisposition {
  supplied,
  accepted,
}

/** The sole purpose a reader accepts for a signed artifact manifest. */
enum ArtifactManifestSignaturePurpose {
  signedArtifactManifest: "signed-artifact-manifest",
}

/** A 1-based document line number. */
@minValue(1)
scalar LineNumber extends int32;

/** A relative link target (`./tests.md`, `modules/api/tests.md`); never a scheme, because a matrix link is local navigation. */
@pattern("^(\\./|\\.\\./)*[^:/][^:]*$")
scalar RelativeHref extends string;

/** An object-type name from frontmatter `object:`. */
@pattern("^[a-z][a-z0-9_]*$")
scalar ObjectTypeName extends string;

/** A `Standard` code: the stable slug referenced from spec frontmatter `standards_alignment[]`. */
@pattern("^[a-z0-9][a-z0-9.-]*$")
scalar StandardCode extends string;

/** A commit reference as authored in an inspection record: an abbreviated or full hex sha. */
@pattern("^[0-9a-f]{7,40}$")
scalar CommitRef extends string;

/**
 * One trace reference token as the `Traces To` cell writes it, after the two
 * authoring shorthands are expanded: `FR-001`, `FR-001-AC-2`, `IT-003-SC-01`.
 * The kind prefix is deliberately not enumerated — the legal set follows from
 * the declared trace targets and existence is checked by reference resolution.
 */
@pattern("^[A-Za-z]+-[0-9]+(-[A-Za-z]+-[0-9]+)?$")
scalar TraceToken extends string;

// ---------------------------------------------------------------------------
// Shared models
// ---------------------------------------------------------------------------

/** One level-2 section as the `section` mapping yields it: byte-exact content and its document lines. */
model Section {
  /** free text: authored prose; sentence grammar is the advisory EARS lens, not a schema. */
  text: string;
  startLine: LineNumber;
  endLine: LineNumber;
}

/** Where the record came from. */
model Provenance {
  /** Repository-relative path of the document. */
  path: NonEmptyText;
  /** `ix://<org>/<repo>/spec` when the caller supplies one; absent otherwise. */
  sourceIdentity?: SemanticId;
  /** SHA-256 over the line-ending-normalised document bytes (FR-011). */
  digest: Sha256Digest;
}

/** Digest of the exact artifact bytes covered by the detached signature. */
model SignedArtifactDigest {
  name: NonEmptyText;
  byteLength: ByteLength;
  sha256: RawSha256Digest;
}

/** Repository and commit from which the artifact was produced. */
model SignedArtifactSource {
  repository: SemanticId;
  commit: FullObjectId;
}

/** Profile file identity at the source commit. */
model SignedArtifactProfile {
  path: NonEmptyText;
  blob: FullObjectId;
  sha256: RawSha256Digest;
}

/** A revision-bound confirmation for an accepted profile item. */
model ArtifactItemConfirmation {
  path: NonEmptyText;
  revision: FullObjectId;
}

/**
 * One profile item and its disposition in the signed artifact. `accepted`
 * items require their revision-bound confirmation; `supplied` items carry none.
 */
@extension("allOf", #[
  #{ `if`: #{ `properties`: #{ `disposition`: #{ `const`: "accepted" } }, `required`: #["disposition"] },
     `then`: #{ `required`: #["confirmation"] } },
  #{ `if`: #{ `properties`: #{ `disposition`: #{ `const`: "supplied" } }, `required`: #["disposition"] },
     `then`: #{ `not`: #{ `required`: #["confirmation"] } } }
])
model SignedArtifactItem {
  sectionId: ArtifactItemId;
  itemId: ArtifactItemId;
  disposition: ArtifactItemDisposition;
  confirmation?: ArtifactItemConfirmation;
}

/** Identity and purpose of the detached signature over the manifest. */
model SignedArtifactSignature {
  format: DetachedSignatureFormat;
  purpose: ArtifactManifestSignaturePurpose;
  signer: NonEmptyText;
}

/**
 * Closed metadata for a signed artifact. The detached signature covers this
 * complete record and the content digest identifies the exact exported bytes.
 * `content.name` is the output basename, `profile.path` and confirmation
 * paths are repository-relative, and `items` contains every client-supplied
 * profile item in profile order. Each section/item pair is unique. A `supplied`
 * item has no exceptional confirmation; an `accepted` item requires the exact
 * confirmation path and revision. Readers resolve each section/item pair as
 * one unique item from the same profile at the recorded source commit. A
 * supplied item's coordinates must match that resolved profile item; an
 * accepted item's confirmation path and full revision must match the exact
 * confirmation attached to that resolved item. Readers verify the content
 * byte length and digest, profile blob and digest, and SSHSIG wire-format
 * detached signature over the exact manifest file bytes using the fixed
 * `signed-artifact-manifest` purpose. They must not parse and reserialize the
 * manifest before signature verification.
 */
model SignedArtifactManifest {
  id: NonEmptyText;
  title: NonEmptyText;
  type: "SignedArtifactManifest";
  schema: "signed-artifact-manifest/v1";
  content: SignedArtifactDigest;
  source: SignedArtifactSource;
  profile: SignedArtifactProfile;
  items: SignedArtifactItem[];
  signature: SignedArtifactSignature;
}

/**
 * One frontmatter `relationships[]` entry, sealed to the three keys every
 * frontmatter schema in this module admits. An annotation key an author adds
 * cannot reach a sealed model; the `frontmatter` mapping drops it and lists it
 * as dropped, so the loss is declared rather than silent.
 */
model Relationship {
  target: IxTarget;
  type: EdgeVerb;
  cardinality?: Cardinality;
}

/**
 * A status cell split by the `typed-table` mapping: the leading marker and the
 * note that says why. `🚧 scale evidence deferred` is `marker: 🚧`,
 * `note: "scale evidence deferred"`; a bare marker carries no `note`.
 */
model CoverageStatus {
  marker: StatusMarker;
  /** free text: the authored reason, verbatim, so no byte of the cell is dropped. */
  note?: string;
}

/**
 * A `Traces To` cell after the mapping expands its two shorthands. `noTrace` is
 * the explicit `-` form a retired row writes: severing the edge is precisely the
 * act of retiring, and an empty list with no flag would be indistinguishable
 * from a cell nobody filled in.
 */
model TraceCell {
  tokens: TraceToken[];
  noTrace: boolean;
  /** free text: a trailing parenthesised remark, verbatim. */
  note?: string;
}

/**
 * One `## Safety Impact Assessment` row (`Kind | Target | Impact | Rationale`).
 * `target` is the authored reference token and is absent for a `None` row whose
 * `Target` is `-`. Whether a token resolves is a diagnostic, not part of the record.
 */
@extension("allOf", #[
  #{ `if`: #{ `properties`: #{ `kind`: #{ `const`: "None" } }, `required`: #["kind"] },
     `then`: #{ `not`: #{ `required`: #["target"] } },
     `else`: #{ `required`: #["target"], `properties`: #{ `impact`: #{ `not`: #{ `const`: "None" } } } } }
])
model AssessmentRow {
  kind: AssessmentKind;
  target?: AssessmentTarget;
  impact: AssessmentImpact;
  /** free text: the engineer's judgement. */
  rationale: NonEmptyText;
  line: LineNumber;
}

/**
 * One `## Fix Verification` row (`Kind | Target | Rationale`). `target` is the
 * authored reference token; whether it resolves, and to what kind, is a
 * diagnostic, not part of the record. No field names the fixing change or holds
 * a verdict: the change is the git history of the file (FR-015).
 */
model VerificationRow {
  kind: VerificationKind;
  target: VerificationTarget;
  /** free text: the engineer's statement of how the fix is demonstrated. */
  rationale: NonEmptyText;
  line: LineNumber;
}

/**
 * One `## Release Rationale` row (`Author | Rationale`): a named person's
 * written reason for releasing with the anomaly not fixed (FR-016). It holds no
 * date, commit, release identifier, signature or sign-off.
 */
model ReleaseRationaleRow {
  author: NamedText;
  rationale: NamedText;
  line: LineNumber;
}

/** One `## Findings` row of a SpecReview (`ID | Severity | Summary | Refs | Escape Cause`). */
model FindingRow {
  id: FindingRowId;
  severity: Severity;
  /** free text: the one-line finding. */
  summary: NonEmptyText;
  /** free text: what the finding points at; the column is prose and the census admits ids, paths and `-`. */
  refs: NonEmptyText;
  /** Absent when the analysis did not classify the escape, which the archetype makes optional. */
  escapeCause?: EscapeCause;
  line: LineNumber;
}

/** Matches the ISO NFR frontmatter `quality_attribute` vocabulary. */
enum TestConcern {
  functional_suitability,
  performance_efficiency,
  compatibility,
  usability,
  reliability,
  availability,
  security,
  maintainability,
  portability,
  scalability,
  compliance,
  safety,
}

/** One `## Test Case Summary` row (`Test ID | Title | Type | Priority | Traces To | Status | Concern`). */
model TestCaseRow {
  id: TestRowId;
  /** free text: the row title. */
  title: NonEmptyText;
  type: TestType;
  /** Absent where the matrix omits the whole column, which the archetype allows (CR-018); never synthesised. */
  priority?: Priority;
  tracesTo: TraceCell;
  /** Optional authored tracking annotation; criterion coverage is computed from requirements and test tags. */
  status?: CoverageStatus;
  /** Authored quality attribute. An omitted column or blank cell leaves this property absent. */
  concern?: TestConcern;
  line: LineNumber;
}

/** One `## Requirements Traceability` row of a TestMatrixIndex: a subsystem and where its detail lives. */
model SubsystemIndexRow {
  /** free text: the subsystem name. */
  subsystem: NonEmptyText;
  /** The relative link that makes the matrix tree navigable; asserting it is what makes a dropped cell visible. */
  localMatrix: RelativeHref;
  line: LineNumber;
}

/** One `## Integration Test Matrix` row of a TestMatrixIndex. */
model IntegrationMatrixRow {
  id: IntegrationId;
  /** free text: what the integration is for. */
  purpose: NonEmptyText;
  /** free text: the external system or component. */
  target: NonEmptyText;
  /** free text: the integration kind (`service`, `browser`, `event`, `database`); the column has no declared vocabulary. */
  type: NonEmptyText;
  /** free text: the test-case cell. */
  testCases: NonEmptyText;
  status: CoverageStatus;
  line: LineNumber;
}

/**
 * One `## Coverage Gaps` row: the register of what is knowingly uncovered.
 *
 * The locator asserts an id column and no column list, so the header belongs to
 * the author. `cells` carries every other authored cell by column name rather
 * than dropping the columns this module has no contract to name.
 */
model CoverageGapRow {
  id: GapId;
  cells: Record<string>;
  line: LineNumber;
}

/** One `## Suites` row of a SuiteRegistry: the atomic unit of evidence. */
model SuiteRow {
  id: SuiteId;
  /** free text: the suite name. */
  name: NonEmptyText;
  /** free text: the command that runs the suite, verbatim. */
  command: NonEmptyText;
  /** free text: the tool; an adapter-fed kind needs no vocabulary entry, because the kind column stays method-class-shaped. */
  tool: NonEmptyText;
  /** The same vocabulary as the TestMatrix `Type` column — one vocabulary, three uses. */
  evidenceKind: TestType;
  line: LineNumber;
}

/**
 * One `## Inspections` row: a human evidence act for a method that produces no
 * source symbol. Who performed it, against which commit, with what verdict — the
 * record *is* the evidence, and it is authored, never transcribed from a run.
 */
model InspectionRow {
  id: InspectionId;
  /** free text: the obligation id or statement the act discharges. */
  obligation: NonEmptyText;
  /** free text: who performed the inspection. */
  who: NonEmptyText;
  commit: CommitRef;
  verdict: Verdict;
  /** Absent when the author omitted the optional column; never synthesised. */
  note?: string;
  line: LineNumber;
}

/** The exact selected text of a feedback anchor, with context for disambiguation (W3C TextQuoteSelector style). */
model TextSelector {
  quote: NonEmptyText;
  /** free text: preceding context. */
  prefix?: string;
  /** free text: following context. */
  suffix?: string;
}

/** A structural feedback locator that survives prose rewrites. */
model BlockSelector {
  /** free text: the owning requirement or criterion id, e.g. `FR-003-AC-2`. */
  requirementId?: string;
  /** Ordered heading trail to the block. */
  headingPath?: string[];
  @minValue(0) blockIndex?: int32;
}

/**
 * Where a feedback thread attaches. Resolution is text-primary, block-fallback:
 * prefer the quote; if it is gone fall back to the block; if that is gone the
 * thread is orphaned and is never silently re-pointed.
 */
model FeedbackAnchor {
  /** free text: a repository-relative path or an `ix://` reference. */
  artifact: NonEmptyText;
  text?: TextSelector;
  block?: BlockSelector;
}

// ---------------------------------------------------------------------------
// RoleSpec and Rubric (FR-020, FR-023)
// ---------------------------------------------------------------------------

/** A role spec's `id`: the role's rule prefix, 2 to 6 upper-case letters (`MIND`). */
@pattern("^[A-Z]{2,6}$")
scalar RolePrefix extends string;

/** A rubric's `id`: a lower-case hyphenated slug (`support-quality`). */
@pattern("^[a-z][a-z0-9]*(-[a-z0-9]+)*$")
scalar RubricId extends string;

/** A positive integer document version. */
@minValue(1)
scalar DocVersion extends int32;

/** A metric row id, `<PREFIX>-M01`. The row's prefix must equal the frontmatter `id`; that is the archetype's assert, not this pattern's. */
@pattern("^[A-Z]{2,6}-M[0-9]{2}$")
scalar MetricId extends string;

/** An objective row id, `<PREFIX>-O01`. */
@pattern("^[A-Z]{2,6}-O[0-9]{2}$")
scalar ObjectiveId extends string;

/** A rule row id, `<PREFIX>-R01`. */
@pattern("^[A-Z]{2,6}-R[0-9]{2}$")
scalar RuleId extends string;

/** An evaluation row id, `<PREFIX>-R01-E1`. */
@pattern("^[A-Z]{2,6}-R[0-9]{2}-E[0-9]+$")
scalar EvaluationId extends string;

/** A named query in the system that holds the evidence, `<source>.<name>`; whether the query exists is the reading tool's check, not this module's. */
@pattern("^[a-z][a-z0-9-]*\\.[a-z][a-z0-9_]*$")
scalar QueryRef extends string;

/** A versioned rubric check reference, `<rubric>@<version>#<check-slug>`. Also the id of a rubric check. */
@pattern("^[a-z][a-z0-9-]*@[0-9]+#[a-z][a-z0-9-]*$")
scalar RubricCheckRef extends string;

/** A threshold value as authored: a decimal number. Carried as text so the cell is not rewritten. */
@pattern("^-?[0-9]+(\\.[0-9]+)?$")
scalar NumericText extends string;

/**
 * A value that an org or an integration adds to one of the default lists below,
 * written `<namespace>:<value>` (`acme:call-recording`). The namespace keeps an
 * added value apart from the defaults and from another org's values.
 */
const extensionValue = "[a-z][a-z0-9-]*:[a-z][a-z0-9-]*";

/**
 * The body of an ISO 8601 duration such as `PT4H` or `P1DT12H`, the same form
 * business schedules use.
 */
const reviewDurationBody = "P(?:(?:[0-9]+Y(?:[0-9]+M)?(?:[0-9]+W)?(?:[0-9]+D)?|[0-9]+M(?:[0-9]+W)?(?:[0-9]+D)?|[0-9]+W(?:[0-9]+D)?|[0-9]+D)(?:T(?:[0-9]+H(?:[0-9]+M)?(?:[0-9]+(?:[.,][0-9]+)?S)?|[0-9]+M(?:[0-9]+(?:[.,][0-9]+)?S)?|[0-9]+(?:[.,][0-9]+)?S))?|T(?:[0-9]+H(?:[0-9]+M)?(?:[0-9]+(?:[.,][0-9]+)?S)?|[0-9]+M(?:[0-9]+(?:[.,][0-9]+)?S)?|[0-9]+(?:[.,][0-9]+)?S))";

/** The body of an RFC 5545 RRULE value, the same form business schedules use. */
const reviewRecurrenceBody = "(?:RRULE:)?FREQ=(?:SECONDLY|MINUTELY|HOURLY|DAILY|WEEKLY|MONTHLY|YEARLY)(?:;[A-Z]+=[A-Za-z0-9,+-]+)*";

/**
 * Where a metric or an evaluation reads its evidence. The defaults suit any
 * business: `document`, `meeting`, `system-record`, `metric`, `survey`,
 * `feedback`, `observation` and `self-assessment`. An org or an integration
 * adds its own as `<namespace>:<value>`.
 */
@pattern("^(?:document|meeting|system-record|metric|survey|feedback|observation|self-assessment|${extensionValue})$")
scalar EvidenceSource extends string;

/** Which way a metric improves. */
enum MetricDirection {
  higher,
  lower,
}

/** How an evaluation is decided: by a registered query, or by judgement against a rubric. */
enum EvaluationMethod {
  deterministic,
  judgement,
}

/**
 * How often an evaluation runs: a default name (`daily`, `weekly`, `monthly`,
 * `quarterly`, `yearly`), an ISO 8601 duration (`PT3H`), an RFC 5545
 * recurrence rule (`FREQ=MONTHLY;BYMONTHDAY=1`), or a value an org or an
 * integration adds as `<namespace>:<value>`.
 */
@pattern("^(?:daily|weekly|monthly|quarterly|yearly|${reviewDurationBody}|${reviewRecurrenceBody}|${extensionValue})$")
scalar EvaluationCadence extends string;

/** A threshold comparator. */
enum Comparator {
  lt: "<",
  le: "<=",
  eq: "=",
  ge: ">=",
  gt: ">",
}

/**
 * Who reviews an evaluation: a role or a unit, written as a lower-case slug
 * (`support-manager`), a namespaced slug, or an `ix://` reference. Never a
 * named tool; which reviewers an org allows is that org's or its integration's
 * check.
 */
@pattern("^(?:[a-z][a-z0-9-]*(?::[a-z][a-z0-9-]*)?|ix://[^\\s|]+)$")
scalar Reviewer extends string;

/** One `## Metrics` row: a measured quantity and where its evidence comes from. */
model MetricRow {
  id: MetricId;
  /** free text: what is measured. */
  name: NonEmptyText;
  evidenceSource: EvidenceSource;
  /** Absent when the measure has no named query. */
  query?: QueryRef;
  /** free text: the unit of the measure. */
  unit: NonEmptyText;
  /** free text: the target as authored. Absent when no target is set yet. */
  target?: NonEmptyText;
  direction: MetricDirection;
  line: LineNumber;
}

/** One `## Objectives` row: what the role is for and the metrics that show it. */
model ObjectiveRow {
  id: ObjectiveId;
  /** free text: the objective. */
  objective: NonEmptyText;
  /** free text: the metric ids as authored; whether each resolves is a reference diagnostic. */
  metrics: NonEmptyText;
  line: LineNumber;
}

/** One `## Rules` row: a required or forbidden behavior, the objective it serves and the incident it came from. */
model RuleRow {
  id: RuleId;
  /** free text: the rule statement. */
  rule: NonEmptyText;
  /** free text: the objective id as authored. */
  objective: NonEmptyText;
  /** free text: the failure class the rule guards against. */
  class: NonEmptyText;
  /** free text: the incident or source the rule came from. */
  source: NonEmptyText;
  line: LineNumber;
}

/**
 * One `## Evaluations` row: how a rule is checked. A `deterministic` row names a
 * query reference; a `judgement` row names a versioned rubric check. Who
 * reviews it, how often and from what evidence are the org's own values, from
 * the defaults or its own extensions.
 */
@extension("allOf", #[
  #{ `if`: #{ `properties`: #{ `method`: #{ `const`: "deterministic" } }, `required`: #["method"] },
     `then`: #{ `properties`: #{ `queryOrRubric`: #{ `$ref`: "QueryRef.json" } } } },
  #{ `if`: #{ `properties`: #{ `method`: #{ `const`: "judgement" } }, `required`: #["method"] },
     `then`: #{ `properties`: #{ `queryOrRubric`: #{ `$ref`: "RubricCheckRef.json" } } } }
])
model EvaluationRow {
  id: EvaluationId;
  /** free text: the rule id as authored. */
  rule: NonEmptyText;
  evidenceSource: EvidenceSource;
  /** free text: when the rule applies. Absent when it always applies. */
  trigger?: NonEmptyText;
  method: EvaluationMethod;
  /** A query reference when `method` is `deterministic`, a rubric check reference when `judgement`. */
  queryOrRubric: string;
  reviewer: Reviewer;
  comparator: Comparator;
  value: NumericText;
  /** free text: the unit of the threshold. */
  unit: NonEmptyText;
  cadence: EvaluationCadence;
  line: LineNumber;
}

/** One `## Checks` row of a rubric: a versioned check id, what it asks and its scale. */
model RubricCheckRow {
  id: RubricCheckRef;
  /** free text: what the check asks. */
  check: NonEmptyText;
  /** free text: the scoring scale. */
  scale: NonEmptyText;
  line: LineNumber;
}

// ---------------------------------------------------------------------------
// Artifact models (exported)
// ---------------------------------------------------------------------------

/** Supplier-authored account of one package's intended operating use. */
model IntendedUse {
  id: IntendedUseId;
  title: NonEmptyText;
  type: "IntendedUse";
  tool: IntendedUseTool;
  relationships: Relationship[];
  provenance: Provenance;
  purpose: Section;
  recordsProduced: RecordProducedRow[];
  whoReliesOnThem: Section;
  limits: Section;
  operatingContext: Section;
}

/** One rating with its proposal/acceptance status and covered requirements. */
model FeatureRiskRating {
  id: FeatureRiskRatingId;
  title: NonEmptyText;
  type: "FeatureRiskRating";
  scope: FeatureRatingScope;
  rating: FeatureRatingValue;
  status: FeatureRiskRatingStatus;
  ratedBy?: NamedText;
  intendedUse?: NonEmptyText;
  relationships: Relationship[];
  provenance: Provenance;
  rationale: Section;
  assuranceActivities: AssuranceActivityRow[];
}

/** One record kind and the command that produces it. */
model RecordProducedRow {
  recordKind: NonEmptyText;
  command: NonEmptyText;
  line: LineNumber;
}

/** One selected assurance activity and its acceptance criterion. */
model AssuranceActivityRow {
  activity: NonEmptyText;
  acceptanceCriterion: NonEmptyText;
  line: LineNumber;
}

/** Architecture decision record (archetype `ADR`). A definition: it records a decision, never a run. */
model ADR {
  id: UpperDocId;
  title: NonEmptyText;
  type: "ADR";
  object?: ObjectTypeName;
  state?: AdrState;
  /** Absent when the author declared none; the frontmatter schemas do not require the key, and the model must not require what the schema does not (FR-011-AC-15). */
  relationships?: Relationship[];
  provenance: Provenance;
  /** free text: the whole authored body; the archetype declares no `body_extraction`, so no section is asserted. */
  body: Section;
}

/**
 * Plan record (archetype `Plan`). The authored plan: its scope, its tracks and
 * its gates. It carries nothing about an execution of that plan — no start, no
 * finish, no outcome (FR-013).
 */
model Plan {
  id: MixedDocId;
  title: NonEmptyText;
  type: "Plan";
  object?: ObjectTypeName;
  /** free text: the authored lifecycle word (`active`, `done`); the archetype declares no vocabulary for it. */
  status?: NonEmptyText;
  /** Absent when the author declared none; the frontmatter schemas do not require the key, and the model must not require what the schema does not (FR-011-AC-15). */
  relationships?: Relationship[];
  provenance: Provenance;
  /** free text: the whole authored body; the archetype declares no `body_extraction`. */
  body: Section;
}

/**
 * Task record (archetype `Task`). The authored unit of work: its track, its
 * dependencies and the tests it verifies. Not a record of the task being done.
 */
model Task {
  id: MixedDocId;
  title: NonEmptyText;
  type: "Task";
  object?: ObjectTypeName;
  /** free text: the authored lifecycle word (`todo`, `done`); the archetype declares no vocabulary for it. */
  status?: NonEmptyText;
  /** The parallel-execution track label (FR-005). A property of a Task; a consumer needing a tree node synthesises one. */
  track?: NonEmptyText;
  /** Absent when the author declared none; the frontmatter schemas do not require the key, and the model must not require what the schema does not (FR-011-AC-15). */
  relationships?: Relationship[];
  provenance: Provenance;
  /** free text: the whole authored body; the archetype declares no `body_extraction`. */
  body: Section;
}

/** Freeform review record (archetype `Review`), the parent of `Finding` documents. */
model Review {
  id: UpperDocId;
  title: NonEmptyText;
  type: "Review";
  object?: ObjectTypeName;
  /** Absent when the author declared none; the frontmatter schemas do not require the key, and the model must not require what the schema does not (FR-011-AC-15). */
  relationships?: Relationship[];
  provenance: Provenance;
  /** free text: the whole authored body; the archetype declares no `body_extraction`. */
  body: Section;
}

/**
 * Validated per-analysis review record (archetype `SpecReview`). One document
 * per analysis skill. The findings stay queryable from the review that raised
 * them and grounded in the artifacts they name (FR-013).
 */
model SpecReview {
  id: UpperDocId;
  title: NonEmptyText;
  type: "SpecReview";
  analysis?: AnalysisKind;
  /** The spec paths or ids reviewed, one entry per authored path. */
  scope?: NonEmptyText[];
  reviewSet?: ReviewSet;
  object?: ObjectTypeName;
  /** Absent when the author declared none; the frontmatter schemas do not require the key, and the model must not require what the schema does not (FR-011-AC-15). */
  relationships?: Relationship[];
  provenance: Provenance;
  summary: Section;
  @minItems(1) findings: FindingRow[];
}

/**
 * Finding document (archetype `Finding`), a child of `Review`. Deliberately a
 * different id namespace from the `FND-` rows inside a SpecReview: the document
 * and the row are different things, and one prefix would read as unification.
 */
model Finding {
  id: UpperDocId;
  title: NonEmptyText;
  type: "Finding";
  object?: ObjectTypeName;
  /** Absent when the author declared none; the frontmatter schemas do not require the key, and the model must not require what the schema does not (FR-011-AC-15). */
  relationships?: Relationship[];
  provenance: Provenance;
  /** free text: the whole authored body; the archetype declares no `body_extraction`, because nothing authors one today. */
  body: Section;
}

/** Review-thread feedback record (archetype `Feedback`). */
model Feedback {
  id: UpperDocId;
  title: NonEmptyText;
  type: "Feedback";
  status: FeedbackStatus;
  kind: FeedbackKind;
  /** Meaningful only when `kind` is `triage`. */
  decision?: FeedbackDecision;
  anchor: FeedbackAnchor;
  object?: ObjectTypeName;
  /** Absent when the author declared none; the frontmatter schemas do not require the key, and the model must not require what the schema does not (FR-011-AC-15). */
  relationships?: Relationship[];
  provenance: Provenance;
  comment: Section;
}

/**
 * Anomaly record (archetype `Anomaly`): one reported anomaly, its lifecycle
 * status, how it ended, who closed it, its severity, its safety-impact
 * assessment, the verification of its fix and, optionally, the rationale for
 * releasing with it not fixed (FR-014, FR-015, FR-016). The conditional rules below are the status-conditional
 * checks the module owns; the legality of a status move is judged over git
 * history by quoin and is not representable in a record. The record holds no
 * history, no author and no date.
 */
@extension("allOf", #[
  // `resolution`: present exactly when resolved or closed; `fixed` when resolved.
  #{ `if`: #{ `properties`: #{ `status`: #{ `enum`: #["resolved", "closed"] } }, `required`: #["status"] },
     `then`: #{ `required`: #["resolution"] },
     `else`: #{ `not`: #{ `required`: #["resolution"] } } },
  #{ `if`: #{ `properties`: #{ `status`: #{ `const`: "resolved" } }, `required`: #["status"] },
     `then`: #{ `properties`: #{ `resolution`: #{ `const`: "fixed" } } } },
  // closed_by: present exactly when closed.
  #{ `if`: #{ `properties`: #{ `status`: #{ `const`: "closed" } }, `required`: #["status"] },
     `then`: #{ `required`: #["closedBy"] },
     `else`: #{ `not`: #{ `required`: #["closedBy"] } } },
  // assessment required from assessed onward.
  #{ `if`: #{ `properties`: #{ `status`: #{ `enum`: #["assessed", "resolved", "closed"] } }, `required`: #["status"] },
     `then`: #{ `required`: #["assessment"], `properties`: #{ `safetyImpact`: #{ `not`: #{ `const`: "unassessed" } } } } },
  // identified: the section may be absent only while safety_impact is unassessed;
  // none and impacting hold rows. assessed and later are covered by the rule above.
  #{ `if`: #{ `properties`: #{ `status`: #{ `const`: "identified" }, `safetyImpact`: #{ `enum`: #["none", "impacting"] } }, `required`: #["status", "safetyImpact"] },
     `then`: #{ `required`: #["assessment"] } },
  // none: exactly one None row with impact None. Applies when a table is
  // present; its absence is reported once, by the status rule above.
  #{ `if`: #{ `properties`: #{ `safetyImpact`: #{ `const`: "none" } }, `required`: #["safetyImpact", "assessment"] },
     `then`: #{ `properties`: #{ `assessment`: #{ `minItems`: 1, `maxItems`: 1,
                `items`: #{ `properties`: #{ `kind`: #{ `const`: "None" }, `impact`: #{ `const`: "None" } } } } } } },
  // impacting: at least one Requirement or Hazard row whose impact is not Unaffected.
  #{ `if`: #{ `properties`: #{ `safetyImpact`: #{ `const`: "impacting" } }, `required`: #["safetyImpact", "assessment"] },
     `then`: #{ `properties`: #{ `assessment`: #{ `contains`: #{
                `properties`: #{ `kind`: #{ `enum`: #["Requirement", "Hazard"] },
                               `impact`: #{ `not`: #{ `enum`: #["Unaffected", "None"] } } } } } } } },
  // severity (FR-014): required from assessed onward, optional while identified.
  #{ `if`: #{ `properties`: #{ `status`: #{ `enum`: #["assessed", "resolved", "closed"] } }, `required`: #["status"] },
     `then`: #{ `required`: #["severity"] } },
  // fix verification (FR-015): required when the resolution is fixed.
  #{ `if`: #{ `properties`: #{ `resolution`: #{ `const`: "fixed" } }, `required`: #["resolution"] },
     `then`: #{ `required`: #["verification"] } },
  // release rationale (FR-016): refused on a closed anomaly whose resolution is
  // present and fixed, not-a-defect or duplicate. A closed wont-fix anomaly (a
  // defect deliberately shipped) and any non-closed anomaly may carry it.
  #{ `if`: #{ `properties`: #{ `status`: #{ `const`: "closed" }, `resolution`: #{ `enum`: #["fixed", "not-a-defect", "duplicate"] } }, `required`: #["status", "resolution"] },
     `then`: #{ `not`: #{ `required`: #["releaseRationale"] } } }
])
model Anomaly {
  id: UpperDocId;
  title: NonEmptyText;
  type: "Anomaly";
  status: AnomalyStatus;
  resolution?: AnomalyResolution;
  closedBy?: ClosedBy;
  /** Person-assigned; absent only while the anomaly is `identified`, by the conditionals above. */
  severity?: AnomalySeverity;
  safetyImpact: SafetyImpact;
  object?: ObjectTypeName;
  /** Absent when the author declared none; the frontmatter schemas do not require the key, and the model must not require what the schema does not (FR-011-AC-15). */
  relationships?: Relationship[];
  provenance: Provenance;
  description: Section;
  /** Absent while the anomaly is `identified` and unassessed; required from `assessed` onward by the conditionals above. */
  @minItems(1) assessment?: AssessmentRow[];
  /** Absent unless the resolution is `fixed`, which requires it by the conditionals above. */
  @minItems(1) verification?: VerificationRow[];
  /** Absent when the section is absent; an engineer's written reason, never filled in by a tool (FR-016). */
  @minItems(1) releaseRationale?: ReleaseRationaleRow[];
}

/** Producing tool identity written to each generated dossier document. */
model DossierProducerIdentity {
  name: "quoin" | "dossier";
  version: NonEmptyText;
}

/**
 * Dossier document record (archetype `DossierDocument`, FR-018): one generated
 * document of a submission dossier. `version` is required for every kind
 * except `records-of-processing`. A source-backed requirements mapping matrix
 * (`rmm`) or SOUP list supplies `asOf`, while a gap document of either kind may
 * omit it.
 */
@extension("allOf", #[
  #{ `if`: #{ `properties`: #{ `documentKind`: #{ `not`: #{ `const`: "records-of-processing" } } }, `required`: #["documentKind"] },
     `then`: #{ `required`: #["version"] } }
])
model DossierDocument {
  id: NonEmptyText;
  title: NonEmptyText;
  type: "DossierDocument";
  object?: ObjectTypeName;
  version?: NonEmptyText;
  documentKind: DossierKind;
  generatedBy: "quoin dossier";
  producerIdentity: DossierProducerIdentity;
  asOf?: Rfc3339Instant;
  /** Absent when the author declared none; the frontmatter schemas do not require the key, and the model must not require what the schema does not (FR-011-AC-15). */
  relationships?: Relationship[];
  /** free text: the whole generated body. */
  body: Section;
}

/**
 * Root matrix record (archetype `TestMatrixIndex`, CR-039). A repository past a
 * certain size does not have one matrix; it has a tree, and this is the root.
 * It mints no test-case id, because `trace_targets.test-case` binds `TestMatrix`
 * and this is not one.
 */
model TestMatrixIndex {
  id: UpperDocId;
  title: NonEmptyText;
  type: "TestMatrixIndex";
  object?: ObjectTypeName;
  /** Absent when the author declared none; the frontmatter schemas do not require the key, and the model must not require what the schema does not (FR-011-AC-15). */
  relationships?: Relationship[];
  provenance: Provenance;
  @minItems(1) subsystemIndex: SubsystemIndexRow[];
  /** Optional: a repository whose subsystems do not integrate has none, and requiring the table would force an empty one. */
  @minItems(1) integrationMatrix?: IntegrationMatrixRow[];
  /** Optional: an absent register and an empty one are different claims, and only the second is authored. */
  @minItems(1) coverageGaps?: CoverageGapRow[];
}

/**
 * Leaf matrix record (archetype `TestMatrix`). An optional `Status` marker is
 * an authored tracking annotation, never execution evidence or an input to
 * criterion coverage, which `quire matrix` computes from requirements and test
 * tags (FR-013, PLAT-1155).
 */
model TestMatrix {
  id: UpperDocId;
  title: NonEmptyText;
  type: "TestMatrix";
  object?: ObjectTypeName;
  /** Absent when the author declared none; the frontmatter schemas do not require the key, and the model must not require what the schema does not (FR-011-AC-15). */
  relationships?: Relationship[];
  provenance: Provenance;
  @minItems(1) testCases: TestCaseRow[];
}

/**
 * Standard record (archetype `Standard`): the stable definition a spec's
 * `standards_alignment[]` points at.
 *
 * The one type in this module that carries a typed declaration, because a
 * standard declares the properties a conforming artifact carries and the
 * invariants conformance requires. Both sections are optional, so every
 * Standard document that validates today keeps validating (FR-012).
 */
model Standard {
  id: StandardDocId;
  title: NonEmptyText;
  type: "Standard";
  code: StandardCode;
  /** free text: the frontmatter summary of what the standard defines. */
  description?: string;
  /** free text: frontmatter application guidance. */
  guide?: string;
  /** free text: the canonical URL; the frontmatter schema declares `format: uri` and no pattern. */
  link?: string;
  object?: ObjectTypeName;
  /** Absent when the author declared none; the frontmatter schemas do not require the key, and the model must not require what the schema does not (FR-011-AC-15). */
  relationships?: Relationship[];
  provenance: Provenance;
  /** The typed `## Properties` declarations, authored as the table or as the `sysml` fence — one artifact carries one form. */
  @minItems(1) properties?: FieldDecl[];
  /** Formal clauses from an optional `## Invariants` section; clause text is carried beside the record, never parsed. */
  @minItems(1) invariants?: ClauseRef[];
}

/**
 * Suite registry record (archetype `SuiteRegistry`). An **evidence act**, not a
 * definition and not a run: it declares which suites exist, what runs them and
 * what kind of evidence they produce, and declares nothing about any particular
 * execution (FR-013).
 */
model SuiteRegistry {
  id: UpperDocId;
  title: NonEmptyText;
  type: "SuiteRegistry";
  provenance: Provenance;
  @minItems(1) suites: SuiteRow[];
}

/**
 * Inspection record (archetype `Inspections`). An **evidence act**: the
 * authored record of inspection and analysis, the methods that produce no
 * source symbol and so can never be discharged by a test run. A human performed
 * the act, and the record of who, when and against which commit *is* the
 * evidence (FR-013).
 */
model Inspections {
  id: UpperDocId;
  title: NonEmptyText;
  type: "Inspections";
  provenance: Provenance;
  @minItems(1) inspections: InspectionRow[];
}

/**
 * Role spec (archetype `RoleSpec`). A **definition**: what a role is for, which
 * behavior it requires or forbids, and how each statement is checked. It says
 * nothing about whether a person or an agent fills the role, and records no
 * evaluation result (FR-013).
 */
model RoleSpec {
  id: RolePrefix;
  /** free text: the role name. */
  role: NonEmptyText;
  /** free text or an `ix://` reference: the unit the role sits in. Absent when not stated. */
  unit?: NonEmptyText;
  type: "RoleSpec";
  version: DocVersion;
  /** Absent when the author declared none; the frontmatter schema does not require the key (FR-011-AC-15). */
  relationships?: Relationship[];
  provenance: Provenance;
  @minItems(1) metrics: MetricRow[];
  @minItems(1) objectives: ObjectiveRow[];
  @minItems(1) rules: RuleRow[];
  @minItems(1) evaluations: EvaluationRow[];
}

/**
 * Rubric (archetype `Rubric`). A **definition**: the versioned criteria and
 * scoring levels that judgement evaluations in a role spec cite. It records no score (FR-013).
 */
model Rubric {
  id: RubricId;
  type: "Rubric";
  version: DocVersion;
  /** Absent when the author declared none; the frontmatter schema does not require the key (FR-011-AC-15). */
  relationships?: Relationship[];
  provenance: Provenance;
  @minItems(1) checks: RubricCheckRow[];
}
