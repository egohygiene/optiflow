# Local explanation availability checkpoint (#133)

Source preparation: December 7, 2026. Base:
`61f23ddf19f79aeb76b848462e7cead9e292ea85`.
This is a bounded source checkpoint, not completion of #133.

## Behavior and ownership

The fixed Ollama SDK wrapper now returns a single allowlisted, redacted
diagnostic for known local service/model and response failures, using existing
SDK v1 outcomes. No new SDK outcome, configuration schema, provider router,
model selection, installation or credential authority is introduced.
Public `runtime::invoke` keeps its signature. Generic v1 process-provider behavior
and the existing fake-provider walkthrough/receipts are unchanged.

| Fixed reason code | Existing SDK outcome | Meaning |
| --- | --- | --- |
| local_service_unavailable | unavailable | Socket connection could not be established |
| local_model_missing | unavailable | Selected model name was absent from the bounded inventory |
| local_runtime_changed | failed | Reported runtime version differed from the explicit pin |
| local_model_changed | failed | Selected model's reported digest differed from the explicit pin |
| local_protocol_invalid | failed | HTTP framing, inventory or preflight JSON was invalid |
| local_response_invalid | failed | Generated response or cited candidate failed validation |
| local_deadline_exceeded | failed | Cooperative deadline expired; generation may be unknown |
| local_cancelled | cancelled | Cancellation observed; generation may be unknown |

The runtime adapter is selected by the v2 local-wrapper configuration contract.
Existing preparation requires its fixed `ollama-sdk-v1` mode/marker arguments,
capability version and trusted operator lock. The byte-pinned selected process
is trusted; these checks do not attest that it is an authentic Optiflow binary
or that a provider-reported condition is independently true. Generic v1
providers keep their existing path.

The runtime accepts only the fixed code/outcome/message pair after normal SDK
identity, provenance, schema and effect validation. Unknown codes, changed
messages, retry flags, contributions/effects or mismatched outcomes are not
trusted as local availability. The CLI maps recognized local refusals to its
existing capability-unavailable envelope (exit 4), retaining the distinct reason
in its bounded message. Recognized local cancellation maps to interruption
(exit 130). An actual parent signal retains its existing SIGINT/SIGTERM mapping,
including exit 143 for SIGTERM.

A recognized local refusal returns before candidate/SDK-result publication; no
candidate or advisory acceptance is manufactured. Raw HTTP bodies, private
endpoints, filesystem paths and OS error text are not copied to these
diagnostics. Input/lock admission failures and generic SDK/provider behavior
remain with their existing owners; this change is not a general redaction audit.

## Effect and retry limits

SDK v1 requires unsuccessful results to have empty contributions and
`observed_effects`. This is a protocol constraint, **not proof of zero socket or
generation activity**. Preflight may already have contacted version/tags
endpoints. Post-generation validation or postflight identity checks may fail
after a chat request was accepted. A failed/cancelled response must not authorize
automatic retry or assert that no generation occurred. All these diagnostic
retry flags are false.

Only synthetic preflight controls assert zero `/api/chat` requests, using an
independent local request-path observer. A separate malformed returned-chat
control explicitly observes one chat request with no accepted candidate.

## Authored verification

Six new focused methods are authored:

- Full normalized invocation through missing-model, changed-model,
  changed-runtime and malformed-preflight results; fixed diagnostic/outcome,
  public redaction and exact observed request paths.
- Invalid generated JSON after one observed chat, with no accepted report.
- Closed local service, cancellation observed during failed connection, pre-cancelled invocation and disabled mode, preserving
  separate dispositions; cancelled/disabled fixture sends zero requests.
- Expired HTTP deadline with zero connections.
- Unknown/changed/effect-bearing status rejection.
- CLI envelope resolution with no result/artifact and existing exit classes.

The fixture listener uses a bounded header/body and read/write timeouts,
finite application deadline and a joined stop flag. It is a fictional loopback
HTTP peer, not Ollama, a real model or offline enforcement proof.

Required commands on a working executor:

```sh
cargo check --all-targets --locked
cargo test --locked --lib explanation::ollama::
cargo test --locked --lib explanation::runtime::
cargo test --locked --lib app::explanation_commands::local_failure_tests::
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
```

**All current compiler, tests, formatting, Clippy, schema-engine, native/model
and actual CLI checks are NOT RUN.** Remote byte/source/API inspection is
limited evidence and cannot replace these commands. No hosted workflow, paid
provider, model/download, service startup or user media was used.

Decision impact: no new ADR is required for fixed diagnostics and typed internal
errors within the existing SDK/local-wrapper owner. Proposed ADR-0003 retains
its status and original bytes. No new protocol outcome or permission is added.

## Remaining #133 scope

Full configuration-overlay coverage, application observability, actual local
model usefulness/resources and separately qualified runtime examples remain.
Existing final/native/release owners and Flow #88 are unchanged. Do not close
#133 or qualify any platform from source inclusion, merge or these authored
controls. The November 14 fake-provider receipts retain their original exact
source, dates and limited passing observations.

Independent remote review at source `181430e16d99951ab7c49016450097d7a9cbb869`
found no definite blocker in typed reason preservation, SDK schemas/invariants,
fixture bindings or CLI mapping. The later source follow-up rechecks cancellation
and deadline after a failed connection before classifying service availability.
This remains source inspection, not an actual SDK process-to-CLI run.
