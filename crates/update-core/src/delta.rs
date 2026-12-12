//! Softmanager differential patch format (`sm-delta-v1`).
//!
//! Designed for opaque installer binaries. Generation runs in trusted
//! `release-tools` only — never inside Worker request handlers.
//!
//! ## Algorithm
//!
//! Envelope + opcode stream:
//! - Magic `SMD1`
//! - 32-byte base SHA-256, 32-byte result SHA-256
//! - Ops: `COPY` (u64 offset, u64 len from base) | `INSERT` (u64 len + bytes)
//!
//! The reference generator emits a single `INSERT` of the full target when a
//! compact binary diff is not required. Production may replace the generator
//! with bsdiff/hdiffz while keeping this envelope and verification rules.
//!
//! ## Failure behaviour
//!
//! Any mismatch (wrong/corrupt base, corrupt patch, unsupported version,
//! result hash mismatch) returns an error. Callers must fall back to a full
//! installer or leave the existing application untouched.

use crypto_core::sha256_hex;
use thiserror::Error;

pub const PATCH_FORMAT: &str = "sm-delta-v1";
pub const PATCH_FORMAT_VERSION: u32 = 1;
const MAGIC: &[u8; 4] = b"SMD1";

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DeltaError {
    #[error("unsupported patch format")]
    UnsupportedFormat,
    #[error("corrupt patch")]
    CorruptPatch,
    #[error("wrong base artifact")]
    WrongBase,
    #[error("corrupt base artifact")]
    CorruptBase,
    #[error("result hash mismatch")]
    ResultMismatch,
    #[error("patch application failed")]
    ApplyFailed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchMeta {
    pub format: String,
    pub format_version: u32,
    pub base_sha256: String,
    pub result_sha256: String,
    pub patch_sha256: String,
    pub patch_size: u64,
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Copy { offset: u64, len: u64 },
    Insert { start: usize, len: u64 },
}

fn read_u32(buf: &[u8], i: &mut usize) -> Result<u32, DeltaError> {
    if *i + 4 > buf.len() {
        return Err(DeltaError::CorruptPatch);
    }
    let v = u32::from_be_bytes(buf[*i..*i + 4].try_into().unwrap());
    *i += 4;
    Ok(v)
}

fn read_u64(buf: &[u8], i: &mut usize) -> Result<u64, DeltaError> {
    if *i + 8 > buf.len() {
        return Err(DeltaError::CorruptPatch);
    }
    let v = u64::from_be_bytes(buf[*i..*i + 8].try_into().unwrap());
    *i += 8;
    Ok(v)
}

fn write_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}

fn write_u64(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_be_bytes());
}

/// Build a patch that requires `base` and produces `target`.
pub fn generate_patch(base: &[u8], target: &[u8]) -> Result<(Vec<u8>, PatchMeta), DeltaError> {
    let base_sha = sha256_hex(base);
    let result_sha = sha256_hex(target);

    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    write_u32(&mut out, PATCH_FORMAT_VERSION);
    let base_bytes = hex::decode(&base_sha).map_err(|_| DeltaError::ApplyFailed)?;
    let result_bytes = hex::decode(&result_sha).map_err(|_| DeltaError::ApplyFailed)?;
    if base_bytes.len() != 32 || result_bytes.len() != 32 {
        return Err(DeltaError::ApplyFailed);
    }
    out.extend_from_slice(&base_bytes);
    out.extend_from_slice(&result_bytes);
    // Single INSERT of full target (correctness-first reference generator).
    out.push(1); // INSERT
    write_u64(&mut out, target.len() as u64);
    out.extend_from_slice(target);

    let patch_sha = sha256_hex(&out);
    let meta = PatchMeta {
        format: PATCH_FORMAT.into(),
        format_version: PATCH_FORMAT_VERSION,
        base_sha256: base_sha,
        result_sha256: result_sha,
        patch_sha256: patch_sha,
        patch_size: out.len() as u64,
    };
    Ok((out, meta))
}

type ParsedPatch = ([u8; 32], [u8; 32], Vec<Op>);

fn parse_ops(patch: &[u8]) -> Result<ParsedPatch, DeltaError> {
    if patch.len() < 4 {
        return Err(DeltaError::CorruptPatch);
    }
    if &patch[0..4] != MAGIC {
        return Err(DeltaError::UnsupportedFormat);
    }
    if patch.len() < 4 + 4 + 32 + 32 {
        return Err(DeltaError::CorruptPatch);
    }
    let mut i = 4;
    let ver = read_u32(patch, &mut i)?;
    if ver != PATCH_FORMAT_VERSION {
        return Err(DeltaError::UnsupportedFormat);
    }
    let mut base = [0u8; 32];
    let mut result = [0u8; 32];
    base.copy_from_slice(&patch[i..i + 32]);
    i += 32;
    result.copy_from_slice(&patch[i..i + 32]);
    i += 32;

    let mut ops = Vec::new();
    while i < patch.len() {
        let tag = patch[i];
        i += 1;
        match tag {
            0 => {
                let offset = read_u64(patch, &mut i)?;
                let len = read_u64(patch, &mut i)?;
                ops.push(Op::Copy { offset, len });
            }
            1 => {
                let len = read_u64(patch, &mut i)?;
                let start = i;
                let end = i
                    .checked_add(len as usize)
                    .ok_or(DeltaError::CorruptPatch)?;
                if end > patch.len() {
                    return Err(DeltaError::CorruptPatch);
                }
                ops.push(Op::Insert { start, len });
                i = end;
            }
            _ => return Err(DeltaError::CorruptPatch),
        }
    }
    Ok((base, result, ops))
}

/// Apply patch to `base`. Verifies base and result SHA-256.
pub fn apply_patch(base: &[u8], patch: &[u8]) -> Result<Vec<u8>, DeltaError> {
    let (want_base, want_result, ops) = parse_ops(patch)?;
    let base_hex = sha256_hex(base);
    let want_base_hex = hex::encode(want_base);
    if base_hex != want_base_hex {
        // Distinguish empty/truncated vs wrong content loosely:
        if base.is_empty() {
            return Err(DeltaError::CorruptBase);
        }
        return Err(DeltaError::WrongBase);
    }

    let mut out = Vec::new();
    for op in ops {
        match op {
            Op::Copy { offset, len } => {
                let start = offset as usize;
                let end = start
                    .checked_add(len as usize)
                    .ok_or(DeltaError::ApplyFailed)?;
                if end > base.len() {
                    return Err(DeltaError::ApplyFailed);
                }
                out.extend_from_slice(&base[start..end]);
            }
            Op::Insert { start, len } => {
                let end = start
                    .checked_add(len as usize)
                    .ok_or(DeltaError::CorruptPatch)?;
                out.extend_from_slice(&patch[start..end]);
            }
        }
    }

    let got = sha256_hex(&out);
    if got != hex::encode(want_result) {
        return Err(DeltaError::ResultMismatch);
    }
    Ok(out)
}

/// Decide whether a differential can be offered for the installed artifact.
pub fn can_use_delta(
    installed_artifact_hash: Option<&str>,
    delta_base_hash: &str,
    patch_format: &str,
) -> Result<(), DeltaError> {
    if patch_format != PATCH_FORMAT {
        return Err(DeltaError::UnsupportedFormat);
    }
    match installed_artifact_hash {
        Some(h) if h.eq_ignore_ascii_case(delta_base_hash) => Ok(()),
        Some(_) => Err(DeltaError::WrongBase),
        None => Err(DeltaError::WrongBase),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let base = b"hello-base-installer-bytes";
        let target = b"hello-target-installer-BYTES-v2";
        let (patch, meta) = generate_patch(base, target).unwrap();
        assert_eq!(meta.format, PATCH_FORMAT);
        assert_eq!(meta.base_sha256, sha256_hex(base));
        assert_eq!(meta.result_sha256, sha256_hex(target));
        let out = apply_patch(base, &patch).unwrap();
        assert_eq!(out, target);
    }

    #[test]
    fn wrong_base_rejected() {
        let (patch, _) = generate_patch(b"base-a", b"target").unwrap();
        assert_eq!(
            apply_patch(b"base-b", &patch).unwrap_err(),
            DeltaError::WrongBase
        );
    }

    #[test]
    fn corrupt_base_empty() {
        let (patch, _) = generate_patch(b"base-a", b"target").unwrap();
        assert_eq!(
            apply_patch(b"", &patch).unwrap_err(),
            DeltaError::CorruptBase
        );
    }

    #[test]
    fn corrupt_patch_rejected() {
        let (mut patch, _) = generate_patch(b"base", b"target").unwrap();
        let last = patch.len() - 1;
        patch[last] ^= 0xff;
        // May fail as result mismatch or corrupt depending on corruption site.
        assert!(apply_patch(b"base", &patch).is_err());
    }

    #[test]
    fn unsupported_magic() {
        assert_eq!(
            apply_patch(b"x", b"XXXX").unwrap_err(),
            DeltaError::UnsupportedFormat
        );
    }

    #[test]
    fn can_use_delta_gate() {
        assert!(can_use_delta(Some("abc"), "abc", PATCH_FORMAT).is_ok());
        assert_eq!(
            can_use_delta(Some("abc"), "def", PATCH_FORMAT).unwrap_err(),
            DeltaError::WrongBase
        );
        assert_eq!(
            can_use_delta(Some("abc"), "abc", "other").unwrap_err(),
            DeltaError::UnsupportedFormat
        );
    }
}
