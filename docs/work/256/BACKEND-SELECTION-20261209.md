# Explicit backend-selection source checkpoint

Base:7c79f03b67234ef996c8cfc8ad109d25a4e7d29e.
Owner: https://github.com/egohygiene/optiflow/issues/256.

Adds deterministic requested/effective media profiles, exact provider/build/host
subjects, separate caller-supplied evidence stages and an explicit same-size
software fallback before invocation. Hardware execution remains unavailable;
references cannot promote qualification. Existing MP4 defaults are unchanged.
The new CLI is thin and frozen-document-only, without ambient configuration/state.

Seven useful controls are authored, NOT RUN: software preparation, supplied
hardware references, explicit fallback, no resize, stale/duplicate evidence,
wire closure/duplicates/bounds, and CLI flags. Source/JSON/ref/Git inspection
is limited evidence, not an official validator or runtime result.

Remaining #256: real backend/device observations, source-specific negative
corruption/zero-frame checks, staged/pipe remux qualification, independently
decoded/audio/timing/visual acceptance, resource/thermal/native matrix and
separate release gates. The approved next source checkpoint is geometry #257.
