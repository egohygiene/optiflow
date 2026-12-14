# Optional immutable-evidence explanations (#133)

For a repeatable actual CLI exercise with synthetic media and a hermetic fake SDK
provider, see [the #133 walkthrough](work/133/fake-explanation-walkthrough.md).

The first source checkpoint adds `explanation::prepare`, `validate_current` and a supplied fake candidate through existing SDK v1 `ReportProvider`. No runtime, model, Flow dependency, generic SDK/router or new configuration resolver is added. There is no new product CLI command in this checkpoint. Actual trusted local/remote profile, credential handoff, bounded provider invocation/usage reporting and model usefulness remain later #133 work.

A caller passes immutable report v6 bytes and an independently expected complete BLAKE3 digest from its existing artifact boundary, optionally a pinned review-only plan v5 of the same run/artifact set. Each input is at most4MiB, with at most16384 observations and4096 plan actions. Disabled preparation returns no packet without decoding inputs. Enabled preparation validates existing schemas, exact byte pins and report/plan linkage, then projects count-only facts. It reads no source file, SQLite state, environment, endpoint or model. It does not install/download, retry or fall back remotely.

Facts are explicitly RECORDED counts, not re-proven relationships: files/media/unsupported/unreadable, logical bytes, groups/duplicates, unstable observations, hard-link aliases, warnings and optional plan counts. The packet carries record schemas/digests/byte counts, with filenames, paths, source content, raw warning/metadata text and preconditions omitted. These record bytes are not authenticated, current filesystem observations or independently recomputed detector results. Historical schemas refuse here without changing ordinary report readers. The normal artifact-set reader remains responsible for marker/current artifact acceptance; this API does not invent it from a matching supplied digest.

A supplied candidate declares profile/template/output-schema digests and model/provider/runtime names. Those are untrusted declarations; the output-schema digest must match the exact candidate schema bytes. At most20 observed fact IDs are rendered as exact host values. Up to16 suggestions and16 questions have1..1024 UTF-8 bytes and1..8 unique packet fact IDs each. Unknown/duplicate references, changed records/pins/model identity and malformed shapes refuse or change output identity. `validate_current` reprojects caller-supplied CURRENT pinned record bytes; no current collection freshness is inferred. Semantic relevance/truth of suggestions remains UNVERIFIED despite valid citations.

Register `SuppliedExplanationProvider` with the existing extension registry using an explicit operator lock. Its capability must be SDK v1 report-provider, versioned, non-cacheable and partial-by-design, accepting `optiflow.explanation-packet.v1` and producing `optiflow.explanation-sidecar.v1`. Use `optiflow.evidence-explanation-config.v1` with closed `enabled` and exact optional `candidate_fingerprint` fields. The configuration is resolved/locked through existing SDK mechanisms; no environment is consulted. Pass exactly one fingerprinted normalized packet as `input_evidence` and its matching opaque immutable artifact reference (ID/schema/digest only), with no raw source artifacts, checkpoint references or granted effects. The host prepares that packet before invocation. This sidecar is a proposed report contribution; `ExtensionRegistry::invoke` still validates manifest/lock/invocation/provenance/result. Direct trait calls do not bypass that acceptance boundary.

Disabled/missing supplied candidates yield typed unavailable partial results with fixed redacted diagnostics; no model is attempted. Produced sidecars are partial by design and never plan/policy/validation contributions. Existing process providers retain cleared environments and no-secrets payloads. This implementation needs no credential integration; a real hosted/local runtime requires its own reviewed narrow trusted handoff rather than broad environment forwarding.

Prompt-like source names are omitted; note text remains inert untrusted plain text. Render without interpreting HTML/shell/Markdown links. Source bytes, plans and preconditions are untouched, and all eligibility/apply/physical-reclamation/provider-execution flags stay false. Advisory output cannot prove exact identity, quality, safe deletion, allocation savings or approval. No raw notes/prompts/paths go to portable telemetry; operational integration remains the existing Flow #14–#21 boundary, with no exporter here.

The synthetic walkthrough in authored cases is pinned report → normalized packet → fake candidate → cited report contribution. Ten source/schema/SDK cases are authored only, uncompiled/unrun. No live inference, private collection, candidate production or physical savings was observed. Full validation remains deferred to flow #88 last. ADR-0003 remains proposed; #133 remains open.

## Explicit pinned-record CLI

`explain prepare --report ABS --report-blake3 PIN [--plan ABS --plan-blake3 PIN]
--output ABS` saves only the existing normalized packet. `explain accept` takes
the same source pins plus `--packet ABS --candidate ABS --output ABS`, validates
current selected record bytes and publishes the existing separate advisory.
`explain inspect` takes those source/packet/candidate inputs and `--sidecar ABS`
to compare a saved advisory to a freshly recomputed result. Output files are new,
immutable records in existing private directories; no scan artifact member or
SDK role is redefined. Paths/names/raw media never enter the normalized packet.

Ordinary scans/plans/optimization never invoke explanations. These explicit
commands start no model or provider and read no credentials. Exact recorded
facts are separate from suggestion meaning; matching pins do not observe the
current collection, authorize mutation or prove physical space reclamation.
Three further CLI/staleness cases are authored, uncompiled and unrun.

## Explicit local process backend/profile handoff

`explain invoke --manifest ABS --lock ABS --profile ABS --packet ABS --output
ABS --sdk-result-output ABS` selects exactly one existing SDK v1 process report
provider. It is intended for an operator-owned local model wrapper that speaks
the SDK JSON protocol; an arbitrary model binary is not that wrapper. No backend
is discovered, installed, downloaded or selected automatically.

The provider capability is `optiflow/report/evidence-explanation-runtime`, accepts
only `explanation-packet.v1`, and produces only `explanation-candidate.v1`. Its
configuration schema is `evidence-explanation-runtime-config.v1`, whose values
are `{ "enabled": true, "profile": <exact profile document> }`. The operator
lock pins this configuration, manifest, executable, working directory, exact
process mode/argv and subprocess-only grants. It grants no network, artifact
read, source mutation, destructive, signing or publishing capability and permits
no replacements/fallbacks. The existing SDK client clears inherited environment
and rechecks its executable; profile input accepts no secrets/environment fields.

The profile pins provider/model/runtime names, bounded template bytes and their
digest, exact candidate output-schema bytes and a canonical profile fingerprint.
To compute the latter, replace `fingerprint` with `Digest::blake3(b"")` and use
existing SDK `fingerprint` over that complete profile. Runtime process limits
are at most 30 s, 128 KiB stdin/stdout and 4 KiB stderr. Disabled configuration
starts no process. Successful output must match the declared profile exactly,
pass SDK result validation, remain a single candidate report, and pass host
citation/packet validation. No retry or remote fallback is performed.

SDK result and candidate are separate new immutable records, written in that
order; a failed second publication can leave only the SDK result. They are not
an atomic artifact set. `explain accept` rechecks pinned report/plan records to
produce the advisory. Process invocation is observable; model identity,
local-only behavior and explanation usefulness remain unqualified declarations.
A trusted process is not an OS sandbox, so this handoff does not attest offline
enforcement. Existing sidecar model-execution/eligibility/apply flags stay false.
No process/model was run for this checkpoint. Five boundary cases are authored,
uncompiled and unrun. Native usefulness and final #133 acceptance remain open.

Manual source review follow-up: runtime output destinations are checked as
absent private records before invoking the locked process. Final publication
still uses exclusive creation, and separate result/candidate writes remain
non-atomic. No process or model was launched during this review.

## Concrete Ollama SDK wrapper (#133)

The fixed internal process entry `__optiflow-explanation-ollama-v1` speaks the
existing SDK invocation/result protocol. Explicit configuration v2 contains the
portable profile and private deployment (literal loopback socket, selected model
name/full SHA-256, runtime version, service-egress declaration, context/output
bounds). V1 remains subprocess-only; v2 explicitly grants subprocess plus network
and declares exactly that socket. It supports no credential, URL, proxy,
installer, service-start, model-pull, tool-call, retry or remote-fallback input.

An already running local service and installed selected model are required.
The wrapper checks `/api/version` and `/api/tags` before and after one bounded
nonstreaming `/api/chat` call. Changed/missing model or runtime, unsupported or
truncated output, unknown citations and deadline/cancellation refuse. The model
returns only a closed notes object; host code binds packet/profile identity and
validates the resulting existing candidate. It never receives filenames, media,
source locators, metadata text or credentials from the normalized packet.

The profile model ID includes the selected registry-reported full model digest,
so changing that digest changes profile/candidate identity. Runtime/model
observations are local API reports, not independently observed loaded weights.
Context admission conservatively uses UTF-8 byte counts; runtime tokenization,
host memory, local model usefulness and service egress are not independently
qualified. The loopback transport is not proof that the service itself is offline.
Reported token usage is labeled as such and cost remains unknown.

The bounded HTTP client uses a literal socket without DNS/proxy environment,
accepts explicit-length or bounded chunked JSON, and rejects ambiguous framing,
compression, trailers and redirects. All calls share one deadline and one chat
attempt. Seven pure/fake-loopback cases are authored, uncompiled/unrun; no socket,
model, native provider, test/build/format/schema command or CI was run here.

## Prepare the wrapper's exact setup documents

Edit the inert example `examples/local-explanation-setup-request-v1.json` with
an existing built Optiflow executable, private working directory, observed local
service version and selected model name/full digest. Placeholder pins in the
example are not observed model evidence. `enabled` defaults to the explicit
false example; set it true only when selecting the exact local configuration.
The command itself never starts a service, installs/downloads, queries a model
or performs inference.

`explain setup-local --request ABS --output-directory ABS` creates profile,
configuration, manifest, executable-bound operator lock and complete private
request in an existing empty private directory. A last `setup.json` marker pins
every byte. Failed publication remains incomplete and is never auto-cleaned.
`explain setup-status --directory ABS` rechecks those files and selected current
executable bytes. Existing SDK manifest/lock ownership remains authoritative.

SDK v1's `locality.local_only` means **no socket access**. Accordingly the wrapper
manifest declares `local_only: false`, the network effect and exactly one literal
loopback host. The domain profile remains local-only and the v2 integration
checks that precise socket; no SDK locality rule is weakened. Service egress is
still a separate unverified declaration.

Use the generated profile/manifest/lock with `explain invoke`, then the existing
pinned-record `explain accept` step. Setup output grants no model qualification,
source eligibility, disposal, human review or publishing authority. Four setup
cases are authored, uncompiled/unrun; no checks, socket or model operation ran.

The November 10 local-wrapper source-review extension binds requested context
and output-token limits into the existing closed runtime profile revision:
`ollama/VERSION/ctxCONTEXT/outOUTPUT`. The selected service version is still
checked separately via its API. Changing either generation limit invalidates
old profile/candidate identity until setup is explicitly regenerated. Reported
token counts above the selected limits refuse the response; missing usage remains
unknown. Full deployment and executable identity still belong to the SDK lock.
One additional generation-identity regression is authored/uncompiled/unrun.
No service/model, test, compiler, schema validator or CLI operation was invoked.

## Local availability reasons (December 7 source checkpoint)

The trusted v2 local-wrapper contract preserves distinct missing-model, changed model/runtime
pin, unavailable-service, malformed-protocol/response, deadline and cancellation
reasons through existing SDK outcomes and CLI diagnostics. It copies only fixed
bounded messages, never raw service bodies or deployment locators. Ordinary
local refusals use capability-unavailable exit 4; cancellation retains the
existing signal/interruption handling. No candidate/SDK-result output is written
for a recognized local refusal.

An unsuccessful SDK result's empty effects/contributions are required by SDK v1;
they do not prove no network or generation occurred. Preflight can contact
version/tags, and postflight refusal can follow a chat request. No automatic
retry, model pull/substitution or remote fallback is added. Generic v1 process
providers and the public runtime invoke signature keep their existing behavior.

Six controls are authored and **NOT RUN**, including independent synthetic
request-path observations for zero-chat preflight refusal and one-chat malformed
response. See [the scoped ledger](work/133/LOCAL-AVAILABILITY-2026-12-07.md) for
exact reason/outcome mapping, source limitations and commands. This checkpoint
does not close #133 or qualify a real model, offline service, platform or release.

The v2 adapter requires the existing fixed process mode/arguments and operator
lock. It does not attest the selected executable's authenticity or independently
prove reported provider conditions; generic v1 provider handling stays unchanged.

## Configuration veto for explicit invocation

`[explanation] enabled = false`, `OPTIFLOW_EXPLANATION_ENABLED=false` or
`explain invoke --enabled false` can veto an explicitly requested runtime call.
The existing configuration precedence chooses the value. True is the compiled
permission default for backward compatibility; it neither starts AI on ordinary
commands nor enables a disabled SDK configuration/lock.

A resolved false returns disabled before reading the supplied profile, packet,
manifest or lock and before output checks/writes. Configuration parsing and
required command-line arguments still apply. Keep supplying the existing six
invocation locator/output options; disabled placeholders are not opened.
The redacted AI setting diagnostics are available through
`config explain explanation.enabled`; general config source records retain
their existing local-path behavior.

This one setting does not enter deterministic scan/recovery policy identity or
replace versioned model/template settings. See [the scoped gate ledger](work/133/INVOCATION-GATE-2026-12-07.md).
Seven controls are authored; all current executable checks are **NOT RUN**.

## Setup-only limit selection (December 8 source checkpoint)

A separate `optiflow.local-explanation-setup-selection.v1` accepts optional
deployment context/output leaves while every other setup choice stays required.
The [configuration resolver](configuration.md#setup-only-generation-limits)
provides explicitly configured numbers, the supplied document wins for leaves
it includes, and `setup-local --context-tokens` / `--output-tokens`
win last. The complete legacy request retains explicit-value precedence;
absent limits have no compiled fallback.

The public pure `configuration::explanation::resolve_setup` returns the
complete existing setup request and two numeric, path-free setting explanations.
It observes no executable, service, directory or model. The unchanged setup
owner publishes only the resolved complete request and its existing
profile/configuration/manifest/operator-lock members. No original selection
or provenance member is silently added; source provenance is explanatory and
does not enter profile identity.

Changed limits change the existing runtime revision and profile/configuration/
lock bindings. Invocation never reapplies current configuration to a saved lock.
Setup-status rechecks its saved complete request and selected executable. The
existing invocation veto changes neither setup enabled state nor SDK grants.

Thirteen controls are authored, **NOT RUN**. No model, process, service,
compiler, test, schema engine, native check or CI was invoked. Model/template
overlays, telemetry, actual usefulness, hardware/offline and release
qualification remain open. See [the scoped ledger](work/133/SETUP-LIMITS-20261208.md).

## Reconciled MP4 optimization evidence (packet v2)

A separate explicit path projects the existing MP4 folder comparison reader
into a bounded path-free advisory packet. It does not rescan originals,
encode, resume work, replace/dispose files or approve quality.

`explanation::optimization::prepare_mp4_folder` requires an explicit existing
private run directory and independent exact request/inventory BLAKE3 pins.
The existing owner locks/reconciles the run and rechecks retained candidate
artifacts. Only the canonical comparison-view identity, twenty numeric facts
and fixed limits enter packet v2; entry paths, reasons, artifact locators,
raw source/provider text and prompts stay out. The packet's source byte count
and digest describe that canonical private view, not a differently formatted
saved JSON file. Owner journals remain the underlying retained evidence.

Facts distinguish discovered/inspected/eligible, optimized/unchanged/
unsupported/skipped/failed, pending and uncertain-start outcomes. Byte savings
cover **only the accepted technical candidate subset**; source/candidate
totals and checked arithmetic keep that scope explicit. An empty accepted
subset has known zero totals, not proof of complete successful optimization.
Original freshness, current native decode, human quality review, physical
storage reclamation and mutation/upload authority remain unestablished.
The native owner's existing bounded reader is not cooperatively cancellable:
cancellation is checked around it and cannot preempt blocked I/O.

Authored CLI examples; replace pins with actual values from the selected run:

```bash
optiflow --json explain prepare-optimization --directory /private/mp4-run --request-blake3 REQUEST_DIGEST --inventory-blake3 INVENTORY_DIGEST --output /private/notes/packet.json
optiflow --json explain setup-optimization-local --request /private/setup-request.json --output-directory /private/new-v2-setup
optiflow --json explain invoke --manifest /private/new-v2-setup/manifest.json --lock /private/new-v2-setup/lock.json --profile /private/new-v2-setup/profile.json --packet /private/notes/packet.json --output /private/notes/candidate.json --sdk-result-output /private/notes/sdk-result.json
optiflow --json explain accept-optimization --directory /private/mp4-run --request-blake3 REQUEST_DIGEST --inventory-blake3 INVENTORY_DIGEST --packet /private/notes/packet.json --candidate /private/notes/candidate.json --output /private/notes/sidecar.json
optiflow --json explain inspect-optimization --directory /private/mp4-run --request-blake3 REQUEST_DIGEST --inventory-blake3 INVENTORY_DIGEST --packet /private/notes/packet.json --candidate /private/notes/candidate.json --sidecar /private/notes/sidecar.json
```

All new output parents must already be canonical private directories; packet/
sidecar outputs must be disjoint from the retained MP4 run. No overwrite or
journal member is added. Preparation/acceptance recheck the current owner view
before publication. A changed accepted candidate or journal view invalidates
the old packet/advisory rather than replaying work or silently accepting it.

Fresh optimization setup uses manifest/capability version2 and a v2 setup
marker with an explicit packet-v2 acceptance declaration. Existing
`setup-local` and v1 setup/packet/sidecar schemas retain their old bytes and
behavior. No old manifest/lock is rewritten or automatically widened; the
runtime refuses a v2 packet through a manifest that accepts only v1.
`setup-status` reconstructs the exact selected marker version and checks
every expected profile/configuration/manifest/lock/request byte binding.
SDK callers can use `prepare_for_packet`/`write_for_packet` explicitly.

The same existing local SDK process/client, loopback model handshake, finite
request/output/context limits and model/citation validator serve both packet
versions. Candidate schema remains v1 because cited IDs have the same shape;
a v2 sidecar identifies the new recorded-fact scope. Prepared setup is not
runtime/model usefulness, egress enforcement, quality approval or a release.
`explain invoke` retains the existing configuration-enabled veto and explicit
operator lock; these commands grant no fallback or source mutation.

Ten additional synthetic/protocol/SDK/CLI controls are authored, including
privacy, accepted-subset arithmetic, unknown/duplicate facts/citations,
disabled/cancelled preflight, versioned fresh setup and old-lock refusal.
All compiler/tests/format/lint/official schema/native/provider/model/host
checks remain **NOT RUN**. That dated v2 checkpoint did not project PNG/SVG/
FFV1 outcomes. The additive v3 source below now covers explicit committed
candidates; actual model/native qualification remains with Flow171 and Flow88.

## Local SDK response wire bound

All local explanation outcomes now share the same complete stdout bound:
UTF-8 JSON bytes plus the writer's final newline. Disabled, unsuccessful and
produced states use one validator before returning. A result that fits only
before its newline refuses rather than crossing the locked transport ceiling.
This changes no input facts, source permissions, model selection or mutation
authority. Unicode byte-boundary and disabled/no-contact controls are authored,
**NOT RUN**, alongside the deferred runtime/native qualification.

## Pinned PNG/SVG/FFV1 candidate evidence (packet v3)

`explanation::artifact::prepare` selects exactly one explicit committed PNG,
SVG or FFV1 candidate set. Supply kind, canonical set directory, independently
retained full marker BLAKE3 and evidence BLAKE3. The reader first checks those
exact private record bytes, then delegates candidate/membership/domain checks
to existing candidate_artifact, svg_candidate or video_artifact inspection.
It rechecks record and namespace bindings without replaying a producer,
decoding originals, optimizing, acquiring a model or starting a service.

Only two opaque source identities and twelve fixed numeric facts enter v3.
Facts describe recorded source/candidate/encoded-reduction bytes, profile-specific
comparison units and deliberately limited recorded validation. PNG comparison
unit is its single decoded image, SVG units are the three fixed renderer sizes,
and FFV1 units are retained closed-container packet comparisons. These are not a shared
quality score. Current original freshness, native/platform qualification,
physical reclamation, mutation/publication authority and semantic approval
remain false. Paths, filenames, raw metadata, provider argv and media stay out.

The source identities hash the exact selected marker/evidence bytes, including
formatting, rather than a reserialized private view. A changed private record
changes packet identity without forwarding its content. Source-byte/frame bounds
retain the selected PNG/SVG/FFV1 v1/v2 profile. Old packet-v1/v2 meanings and locks
are unchanged; v3 cannot be relabeled as an older contract.

Authored commands for a later selected session; all paths/pins are placeholders:

```text
optiflow --json explain prepare-artifact --kind png --directory /private/candidates/ACTUAL_UUID --marker-blake3 ACTUAL_MARKER_PIN --evidence-blake3 ACTUAL_EVIDENCE_PIN --output /private/notes/packet.json
optiflow --json explain setup-artifact-local --request /private/setup-request.json --output-directory /private/new-v3-setup
optiflow --json explain invoke --manifest /private/new-v3-setup/manifest.json --lock /private/new-v3-setup/lock.json --profile /private/new-v3-setup/profile.json --packet /private/notes/packet.json --output /private/notes/candidate.json --sdk-result-output /private/notes/sdk-result.json
optiflow --json explain accept-artifact --kind png --directory /private/candidates/ACTUAL_UUID --marker-blake3 ACTUAL_MARKER_PIN --evidence-blake3 ACTUAL_EVIDENCE_PIN --packet /private/notes/packet.json --candidate /private/notes/candidate.json --output /private/notes/sidecar.json
optiflow --json explain inspect-artifact --kind png --directory /private/candidates/ACTUAL_UUID --marker-blake3 ACTUAL_MARKER_PIN --evidence-blake3 ACTUAL_EVIDENCE_PIN --packet /private/notes/packet.json --candidate /private/notes/candidate.json --sidecar /private/notes/sidecar.json
```

Use kind svg or ffv1 only with that owner's real committed set. Marker names are
candidate-artifact-set.json, svg-candidate-artifact-set.json and
video-candidate-artifact-set.json respectively. Evidence is evidence.json.
Obtain pins from your independently retained chosen domain artifact boundary;
these commands do not compute an approval or silently adopt missing pins.
Packet/sidecar outputs must be fresh private records outside the selected set.

Fresh setup explicitly binds capability3.0.0, packet-v3 acceptance and a v3
setup marker using the existing configuration/deployment/lock owner.
The same local process/client, loopback handshake, finite context/output/deadline,
configuration veto and citation validator serve v3. Existing v1/v2 setup bytes
are not rewritten, broadened or silently upgraded. setup-status reconstructs the
selected version and refuses a marker downgrade against v3 member bindings.

Task aliases are explain:artifact:prepare and explain:artifact:setup with explicit
required variables. The domain library remains the implementation owner.

This profile accepts committed technical candidates only. It does not invent an
artifact or zero savings for unchanged/refused/failed noncommitted attempts,
combine whole-library totals, assert new native decode, validate current
originals or certify suggestion meaning. Existing native readback is bounded
but non-cooperative; cancellation surrounds it and cannot preempt blocked I/O.
Current records/namespace observations are not an atomic filesystem snapshot.

Nine focused synthetic/parser/setup controls are authored, **NOT RUN**. Pure
projection fixtures are not native evidence. All compiler/build/tests/fmt/lint/
schema/native/model/host/CI/install/release execution remains deferred.
See [the source handoff](work/133/ARTIFACT-FACTS-20261214.md).
