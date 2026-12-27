---
spec: the-spec
paths: [src/the-spec/**]
anchored: false
type: functional
sources: [the-source]
---

# The spec, in a few words

Requirements for one part of the code, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) and [requirement-metadata](https://github.com/vixygrey/muniment/blob/main/docs/decisions/requirement-metadata.md) set out.
Copy this file to `<spec>.md` once that part needs written requirements; set `type` to functional, security, privacy, safety, regulatory, or performance, and `sources` to the regulations, standards, or customers it answers to; then delete these two lines.

## Purpose

One or two sentences on what this part of the code is for, and what the requirements' terms mean.

## Requirements

- **SPEC-1:** When something happens, the subject MUST respond in one way a test can show.
  Test: `the_name_the_test_listing_command_prints`
  Example: given this input, the subject returns this value.
  Why: `[the-decision](../decisions/the-decision.md)`
- **SPEC-2:** The subject SHOULD do one other thing.
  Check: inspection of the file, or the script, VM test, or manual step, that shows it.
  Why: `[the-decision](../decisions/the-decision.md)`

## Non-goals

- What this spec deliberately doesn't cover.

## Related decisions

- The topic files in [docs/decisions/](../decisions/) these requirements follow.

## History

- YYYY-MM-DD: first recorded (#N).
