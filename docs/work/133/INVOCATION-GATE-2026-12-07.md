# Explicit explanation invocation gate (#133)

Prepared from `a80adb21ab3b64173b5884471389ce64847abd09`.
Observed source state: 2026-12-08T00:14:00Z.
This checkpoint implements one configuration gate, not all remaining #133 scope.

## User behavior

`explanation.enabled` is permission for an explicitly selected `explain invoke`.
Its compiled default is true to preserve the existing explicit command.
Ordinary scan, plan, recovery and reporting commands still never start AI.
A true gate does not prove model availability or enable a disabled SDK
configuration, lock, provider or service.

The setting follows the existing resolver:

```text
compiled default true
  < user file
  < nearest project file
  < OPTIFLOW_EXPLANATION_ENABLED
  < explain invoke --enabled true|false
```

An explicit `--config` or `OPTIFLOW_CONFIG` selects one file and suppresses
automatic user/project files as before. `--no-config` suppresses files while
recognized setting environment and CLI values remain active. Selected sources
are validated even when a higher-precedence value exists; a false gate does not
bypass malformed configuration. Environment booleans remain exactly lower-case
true/false, with empty/non-Unicode values invalid.

```toml
schema = "optiflow.config.v1"
[explanation]
enabled = false
```

`config explain explanation.enabled` exposes its value, source kind and
shadowed boolean values. The AI-specific projection uses fixed details and no
file paths. `config show` includes the new explanation projection when
configured; the existing general source/policy records retain their previous
local configuration-path behavior. This is not a general config redaction audit.

## Veto and authority

A false gate returns disabled before invocation subject/output processing:
no profile, packet, manifest or lock is read, no output collision/preflight is
performed, and no AI provider/model/service or writable state is started.
Existing destinations are preserved.

Configuration resolution and command-line parsing still occur. This is not
global zero-I/O: selected configuration files and discovery are read-only I/O.
The six existing invocation locator/output flags remain required syntactically,
even when disabled; callers may supply placeholders that will not be opened.
The new `--enabled` option takes an explicit true/false value.

A true gate continues through unchanged runtime/profile/SDK validation.
Neither configuration nor the new flag rewrites the selected operator lock,
effect grants, executable pin, model/template identity or resource bounds.
Pure setup/packet/advisory commands retain their existing ownership.

## Identity and compatibility

The gate and its redacted provenance live in a separate configuration projection,
following the existing product-local settings pattern. They do not enter
`EffectivePolicyV1`, its provenance or either deterministic policy fingerprint.
Changing only this gate must leave the entire serialized deterministic policy
identical; no scan/recovery identity is invalidated by an optional AI veto.

Existing config v1 inputs remain valid. The closed optional explanation table
accepts only an optional boolean enabled leaf. Well-formed invalid new AI tables,
unknown keys and wrong scalar types receive fixed diagnostics without echoing
their values. Generic malformed TOML and pre-existing configuration diagnostic
behavior remain under the established resolver.

## Authored verification

Seven new methods are authored:

1. Existing user/project/environment precedence, shadowing and path-free
   AI-specific explanations.
2. Disabled invocation with missing subject paths and occupied output canaries;
   explicit false/true CLI precedence and no state creation.
3. Explicit-file selection and no-config/environment source rules.
4. Invalid new AI settings and environment values, redaction and invalid
   configuration still refusing before a disabled invocation.
5. Full deterministic policy equality under AI-only changes and preserved
   compiled-default meaning.
6. Explicit boolean CLI parsing and unchanged required subject arguments.
7. True invocation permission still returning the existing disabled SDK
   configuration result, and refusing an independently disabled operator lock
   when configuration is enabled. The same fixture with lock permission and its
   grant digest updated must prepare successfully, without executing the inert binary.

Required checks on a working executor:

```sh
cargo check --all-targets --locked
cargo test --locked --test cli_configuration
cargo test --locked --lib explanation::runtime::
cargo test --locked --lib explanation::ollama::
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
```

All current compiler, test, formatter, Clippy, schema-engine, actual CLI/SDK
process and native/model checks are **NOT RUN**. Repository-API source/readback
inspection is narrower evidence. Existing November fake-provider receipts and
the separate local-availability checkpoint retain their original exact source
and qualification limits. No model/service/download, hosted CI, paid provider,
user media or release was run.

Decision impact: no new ADR is required for one gate following the existing
configuration resolver and unchanged SDK authority. Proposed ADR-0003 retains
its original bytes and status; no approval is inferred.

## Remaining owner

#133 retains model/template/resource overlays, application observability and
real-model usefulness/resources plus executed qualification. #231, native and
release gates remain separate. Flow #88 stays the final sweep owner.

## Source review receipt

Independent review at `5fe4fc618a246e51e4cc9ff1f4954e1aa518d273` found no
definite blocker in configuration ownership, veto order, schema, fixture APIs or
privacy limits. A bounded remote text scan fetched all 158 tracked Rust files
(2.38 MB; zero fetch errors), accounting for the new public constructor fields
and the changed application call site. This is text inspection, not exhaustive
Rust parsing, type checking or a passing test.

All 17 candidate files had exact remote readbacks. The other 549 baseline blobs
and modes were unchanged, with no removed paths. These source-integrity checks
do not qualify execution. The later handoff-only commit changes no product code.

A final test-only extension separates disabled configuration from a disabled
operator lock; both retain their existing veto under true invocation permission.
The negative case requires the existing lock-authority error; the matching
permission-enabled fixture must return a prepared invocation. This is authored
and NOT RUN, like the other controls.
