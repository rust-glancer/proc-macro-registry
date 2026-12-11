# Working on an expander bundle

Use the [write-expander skill](.agents/skills/write-expander/SKILL.md) when adding or extending an expander.

Find the proc-macro crate that defines the export, even when users import it through a facade. Check the actual upstream implementation at the oldest supported version. Keep each bundle small enough to review independently. Put it under `expanders/<prefix>/<package>/<version>/` and list that path under its package in `index.toml`.

1. Pick the editor facts to support. Include at least one normal caller and one test case that distinguishes a similar spelling or unsupported shape. Prefer returning unknown over inventing a signature.
2. Write `.rge` rules and test cases following [the language guide](docs/language.md). Keep the newest bundle open-ended. When adding a new bundle, close the previous one at the new release and give the new bundle its own full set of rules.
3. Add a locked Cargo caller under `upstream/<bundle>/`, using the same relative path as the bundle under `expanders/`. Exercise the promised behavior using the public crate, aliases and helper options as appropriate. If every promise is specific to the editor and has no Rust caller to check, explain it in `editor_only_reason` in `test_cases.toml`. For rejected calls, enable them with check-negative and mark each rejected line with its rustc error code as shown in the thiserror caller.
4. Run the [focused checker](docs/expanders.md#run-the-tests). Follow the skill’s source review and isolation guidance before running the upstream command. Record the crate versions, options, observable behavior and upstream source used in the change description. A last-checked version is maintainer information and has no effect on selection.
5. For a historical upstream release with different behavior, add a bundle with a disjoint applicable version range. Before activating it in the index, run the relevant witnesses. A broad import can be split into independently verified batches. Other bundles can ship while a faulty one is repaired.

Keep the recorded release in the caller’s Cargo.lock. Give its Cargo.toml dependency a range that can pick up releases the expander covers. A historical track can keep an upper bound, as in the thiserror v1 caller. When checking a new crate release, also look at its new tests and options. A fresh lock can expose a changed answer but cannot exercise a new option that none of the callers use.

Review native callers as executable third-party code. Keep them in the separate witness workspace. The language server and fast tests only use rules and test case data.
