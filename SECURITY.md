# Security

## Dependency audit

`cargo audit` runs against `Cargo.lock` (582 crates, the full dependency tree
including build and dev dependencies).

```
cargo audit
```

Current state: **no vulnerabilities in the shipped Windows build.** Two
advisories remain in the lockfile for a platform we do not build for — see
below for the exact command that reports clean.

### Fixed in v1.1.0

| Advisory | Crate | Issue | Status |
|:--|:--|:--|:--|
| RUSTSEC-2026-0187 (GHSA-6fj4-rcr3-r7rr) | `lopdf` | stack overflow from deeply nested PDF objects (CVSS 7.5, DoS) | **fixed** — `printpdf` 0.7 → 0.14 raises `lopdf` to 0.48 (needs ≥ 0.42) |
| RUSTSEC-2026-0192 (partial) | `ttf-parser` 0.19.2 | unmaintained | **removed** — `printpdf` 0.14 no longer pulls `owned_ttf_parser` |

The `lopdf` advisory was never reachable in LuxNotes: the vulnerable entry
point is `lopdf::Document::load_mem` (parsing untrusted PDFs) and LuxNotes
only *writes* PDFs; `printpdf` called that parser only in its SVG import,
which we do not use. Upgrading anyway removes the code from the binary rather
than relying on an unreachable-path argument.

### Accepted: Linux-only, not in the shipped build

| Advisory | Crate | Issue |
|:--|:--|:--|
| RUSTSEC-2026-0194 | `quick-xml` 0.30.0 | quadratic runtime on duplicate attributes (CVSS 7.5, DoS) |
| RUSTSEC-2026-0195 | `quick-xml` 0.30.0 | unbounded allocation on namespace declarations (CVSS 7.5, DoS) |

`quick-xml` is reachable only through `zbus_xml → zbus`, the D-Bus stack that
`rfd`/`accesskit` use for the file dialog and accessibility portal **on
Linux**. It is not compiled for Windows:

```
cargo tree --target x86_64-pc-windows-msvc -i quick-xml@0.30.0
# nothing to print
```

`zbus` pins `quick-xml` to 0.30, so no `cargo update` within semver reaches
the patched 0.41. Both advisories are denial of service only.

To reproduce a clean report:

```
cargo audit --ignore RUSTSEC-2026-0194 --ignore RUSTSEC-2026-0195
```

**Revisit** when a Linux build is shipped, or when `rfd`/`zbus` move to
`quick-xml ≥ 0.41`.

### Unmaintained crates (warnings, not vulnerabilities)

`paste`, `zbus_names`, `zvariant`, `zvariant_derive` and `ttf-parser` are
flagged as unmaintained.

`ttf-parser` (RUSTSEC-2026-0192) used to be ours: it measured text for the PDF
layout in `src/export/pdf.rs`. That code now uses
[`skrifa`](https://crates.io/crates/skrifa) (Google Fonts *fontations*),
RustSec's recommended replacement, and the direct dependency is gone. The
crate is still in the lockfile through **egui** (`epaint → ab_glyph →
owned_ttf_parser → ttf-parser`), which parses fonts for the GUI; that is
outside our control until egui changes its font stack. The produced PDF is
byte-identical before and after the switch, so the measuring is equivalent.

## Update flow

`luxnotes update` downloads the release executable from
`github.com/luxsy-tech/LuxNotes` over HTTPS and replaces the running one via a
short detached script. The download is not signature-checked: it relies on
HTTPS and the GitHub release being trustworthy. If that is not enough for your
threat model, install updates manually from the release page instead.
