# Differential updates (`sm-delta-v1`) — Phase 13

## Packaging assumption

Company products ship opaque full installers (single binary blob per platform/arch). Diffs are therefore **binary** patches against a known installer artifact, not file-tree transforms.

## Format

| Field | Value |
| --- | --- |
| Name | `sm-delta-v1` |
| Envelope | Magic `SMD1`, format version `1`, base SHA-256, result SHA-256, opcode stream |
| Ops | `COPY` (offset,len from base) · `INSERT` (bytes) |
| Platforms | Any; patch is platform-agnostic bytes |
| Base identity | Exact SHA-256 of installed full installer |
| Target identity | Exact SHA-256 of published full installer |
| Verification | Apply only if base hash matches; reject unless result hash matches |
| Failure | Leave existing app untouched; fall back to full installer download |

Reference generator (`softmanager-release gen-patch`) emits a single `INSERT` of the target (correctness-first). Production builds may swap in bsdiff/hdiffz **inside the same envelope**.

## Tooling

```bash
cargo run -p release-tools -- gen-patch \
  --base Setup-1.0.0.bin \
  --target Setup-1.1.0.bin \
  --out patch-1.0.0-to-1.1.0.smd1 \
  --meta patch-1.0.0-to-1.1.0.json
```

Never generate patches inside Worker requests.

## Server flow

1. Upload verified full installer + differential patch (file type `differential_patch`).
2. While release is **draft**, `POST /api/v1/admin/releases/:id/deltas` with `from_version`, hashes, `patch_file_id`.
3. Validate (manifest includes optional `delta`) → publish.
4. Client check with `installed_artifact_hash` may return `update_type=differential`.

## SDK

`rust_sdk::updates::apply_or_fallback` applies a patch or returns `FallbackToFull` on wrong/corrupt base, corrupt patch, hash mismatch, or unsupported format.
