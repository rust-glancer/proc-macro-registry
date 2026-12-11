---
name: write-expander
description: Write, extend, and test declarative procedural macro expanders for the Rust Glancer registry. Use when choosing a proc macro to support or adding editor behavior to an expander bundle.
---

# Write an expander

Read the [bundle and test guide](../../../docs/expanders.md) and the
[expander language guide](../../../docs/language.md). The
[thiserror bundle](../../../expanders/th/thiserror-impl/1.0.69/) shows generated impls and tests.
The [tracing bundle](../../../expanders/tr/tracing-attributes/0.1.31/) shows option help and
references in an attribute that keeps the written function.

## Choose the macro

- Identify the Cargo package that defines the macro, including when callers import it through
  a re-export. Check the released source, documentation, and tests for the oldest version you
  will claim to support.
- For an unsolicited addition, check the defining package's Cargo reverse dependencies.
  Look for an independent dependent outside the main crate that re-exports the macro and
  outside the macro's own project. If there is no such dependent, or you cannot establish one,
  skip the macro unless the user specifically requested it. Record the evidence when selecting
  a new package on your own.

## Review upstream code before running it

Read untrusted sources as data first. Use published source archives or read the Cargo cache
without building the crate. `cargo check` and `cargo expand` execute procedural macros and
build scripts, even in offline mode. Review the exact locked sources that the proposed command
can execute, including proc macros, build scripts, their dependencies, and any Cargo
configuration, wrappers, or scripts used by the caller.

Check for unexplained filesystem access, network calls, subprocesses, and access to secrets.
For unfamiliar code that passes review, run native checks in an isolated environment with a
temporary writable workspace and target directory, no user credentials or home-directory
mounts, and network access disabled after acquiring the reviewed sources. `tools/verify.py`
runs Cargo with the environment it inherits, so set up isolation before invoking it. If you
find suspicious code, cannot review what will run, or lack suitable isolation, skip native execution
and report the gap. Continue with source inspection and the declarative registry checker,
which reads the test data and runs `.rge` rules without compiling the upstream crate.

## Model the behavior users need

1. List what callers use from the macro and which inputs change the answer. Cover the
   documented behavior that the expander language and bundle format can model usefully.
   Include common input shapes, defaults, options, and helper attributes on containers,
   variants, or fields. Check version, feature, and target differences that affect any of them.
2. Model the resulting declarations, signatures, types, and impls that make editor queries work.
   Preserve captured source tokens where possible so navigation reaches the written code. Use
   `reads` for names, expressions, types, and paths that matter to the caller and disappear from
   the generated output. An attribute that leaves the item as written should still expose its
   meaningful inputs. A pass-through rule with no observable editor benefit is incomplete.
3. Use `[descriptions]` and `note(...)` to add hover help for helper attributes, option keys,
   and meaningful values. A note needs a token copied from the input. For an active attribute,
   attach notes to its argument tokens. Prefer short quotes from the supported version's
   official documentation when reuse is permitted, and link to the source. Otherwise,
   summarize what the documentation or implementation says. When a behavior cannot be
   modeled reliably, leave the result unknown or narrow the matching rule.
4. Add or update `bundle.toml`, the `.rge` files, and `test_cases.toml` under
   `expanders/<prefix>/<package>/<version>/`. List the package's bundles oldest first in
   [the registry index](../../../index.toml). When adding a release bundle, give it an open
   upper bound and close the preceding bundle at the new release. Give each bundle its own
   complete set of rules. Use per-export requirements for feature or target differences.
   Keep the change within the bundle, its upstream caller, and the index entry.

## Verify the changed bundle

- Give every export a test case. Cover a normal caller and the alternatives that change what
  users see, such as a helper attribute enabling or suppressing an impl, an option referring
  to a parameter, or a hover note attached to a key. Include a nearby unsupported input when
  it matters that the rule withholds output. Verify the observable declarations, reads, and
  notes. Skip permutations with the same outcome and tests of generated runtime bodies.
- Add or update the locked Cargo caller under `upstream/<bundle>/` for behavior that can be
  checked against the real macro. Exercise the public API, including re-exports and aliases
  when relevant. Use `editor_only_reason` for a bundle whose behavior can only be checked in
  the editor. Reuse a reviewed lockfile where available. If you cannot safely obtain a
  lockfile or run a native check, report what is pending.
- From the registry root, run `python3 tools/check.py expanders/<prefix>/<package>/<version>`
  for each changed bundle. This checks the layout and version sequence, then runs the selected
  expander cases. After upstream source review, use
  `python3 tools/verify.py --bundles <prefix>/<package>/<version>` for the corresponding
  native callers, subject to the execution conditions above.
- In a shared checkout, verify the bundles you changed. Reserve whole-registry runs and broad
  native checks for publishing, changes to shared behavior, or an explicit request. Leave
  unrelated edits and failures with their owners.

Report the upstream versions and sources used, the editor features covered, any unsupported
forms that matter, and which focused and native checks ran.
