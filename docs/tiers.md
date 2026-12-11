# Coverage tiers

The tiers describe adoption of public procedural macros and help prioritize registry work.
List a macro under the Cargo package that defines it. For example, callers write
`tracing::instrument`, and the package that defines it is `tracing-attributes`.

## How crates qualify

A crate qualifies when it exposes macros for external use and there is evidence of independent
adoption. A published project can depend on the defining package directly or call its macro
through a public facade. For facade-only crates, the survey looked for a real call through that
facade before counting its reach. Same-repository dependencies and companion crates were
excluded from the independent project counts.

- **Tier 1** covers widely used crates. The survey threshold was at least 100 independent
  projects depending directly on the defining package, or at least 300 independent projects
  depending on a confirmed public facade after independent use was established.
- **Tier 2** covers the other qualifying crates. A single independent project can be enough
  to qualify.

Crates with no detected independent users fall outside both tiers. The tiers track adoption.
Use the [registry index](../index.toml) to see which bundles exist and their manifests to check
the supported exports and versions.

## Tier 1 list

The [Tier 1 package list](tier-1.txt) records the 125 defining packages selected in the
December 10, 2026 crates.io coverage survey. It uses exact Cargo package names, one per line.

## What to test

Every bundle should have token tests for its expander rules. Add editor tests primarily for
Tier 1 crates when hover, go-to-definition, or completion exercises behavior that the token
tests cannot show. An editor regression with a clear user impact can justify a case in any
crate. The main cost of an editor suite is indexing each Cargo caller. Its queries share that
work, so related checks can run together. [Write and test an expander](expanders.md)
