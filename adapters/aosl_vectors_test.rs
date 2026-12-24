// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Standalone canonical vector parity and boundary tests for `stardf`'s
//! 64-byte little-endian Arrow Blackboard (`AOSL`) header codec.
//!
//! Vectors match `/Users/sac/affidavit/fixtures/arrow_blackboard_vectors.json`
//! (`schema = "affidavit.arrow_blackboard.aosl.v1"`, `standing = "PARTIAL_ALIVE"`,
//! `ga_eligible = false`).

#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[path = "arrow_blackboard.rs"]
mod arrow_blackboard;

use arrow_blackboard::{
    quad_slab_header, ArrowSlabHeader, AOD2_FOOTER_BYTES, AOQ1_V4_HEADER_BYTES,
    AOSL_HEADER_BYTES, AOSL_MAGIC, BLACKBOARD_ALIGNMENT_BYTES, FLAG_ARROW_SLAB, PCCF_V2_BYTES,
    QUAD64_BYTES, REFUSAL_AOSL_BLACKBOARD,
};

struct CanonicalVector {
    id: &'static str,
    expected_ok: bool,
    magic: [u8; 4],
    flags: u32,
    offset_bytes: u64,
    payload_len: u64,
    alignment_bytes: u64,
    reserved_hex: &'static str,
    header_hex: &'static str,
}

const ZERO_RESERVED_HEX: &str =
    "0000000000000000000000000000000000000000000000000000000000000000";

const CANONICAL_VECTORS: [CanonicalVector; 10] = [
    CanonicalVector {
        id: "valid_min",
        expected_ok: true,
        magic: *b"AOSL",
        flags: 1,
        offset_bytes: 0,
        payload_len: 1,
        alignment_bytes: 64,
        reserved_hex: ZERO_RESERVED_HEX,
        header_hex: "414f534c010000000000000000000000010000000000000040000000000000000000000000000000000000000000000000000000000000000000000000000000",
    },
    CanonicalVector {
        id: "valid_4k",
        expected_ok: true,
        magic: *b"AOSL",
        flags: 1,
        offset_bytes: 192,
        payload_len: 4_096,
        alignment_bytes: 64,
        reserved_hex: ZERO_RESERVED_HEX,
        header_hex: "414f534c01000000c000000000000000001000000000000040000000000000000000000000000000000000000000000000000000000000000000000000000000",
    },
    CanonicalVector {
        id: "bad_magic",
        expected_ok: false,
        magic: *b"XXXX",
        flags: 1,
        offset_bytes: 192,
        payload_len: 4_096,
        alignment_bytes: 64,
        reserved_hex: ZERO_RESERVED_HEX,
        header_hex: "5858585801000000c000000000000000001000000000000040000000000000000000000000000000000000000000000000000000000000000000000000000000",
    },
    CanonicalVector {
        id: "flags_zero",
        expected_ok: false,
        magic: *b"AOSL",
        flags: 0,
        offset_bytes: 192,
        payload_len: 4_096,
        alignment_bytes: 64,
        reserved_hex: ZERO_RESERVED_HEX,
        header_hex: "414f534c00000000c000000000000000001000000000000040000000000000000000000000000000000000000000000000000000000000000000000000000000",
    },
    CanonicalVector {
        id: "flags_extra_bit",
        expected_ok: false,
        magic: *b"AOSL",
        flags: 3,
        offset_bytes: 192,
        payload_len: 4_096,
        alignment_bytes: 64,
        reserved_hex: ZERO_RESERVED_HEX,
        header_hex: "414f534c03000000c000000000000000001000000000000040000000000000000000000000000000000000000000000000000000000000000000000000000000",
    },
    CanonicalVector {
        id: "unaligned_offset",
        expected_ok: false,
        magic: *b"AOSL",
        flags: 1,
        offset_bytes: 32,
        payload_len: 4_096,
        alignment_bytes: 64,
        reserved_hex: ZERO_RESERVED_HEX,
        header_hex: "414f534c010000002000000000000000001000000000000040000000000000000000000000000000000000000000000000000000000000000000000000000000",
    },
    CanonicalVector {
        id: "bad_alignment",
        expected_ok: false,
        magic: *b"AOSL",
        flags: 1,
        offset_bytes: 192,
        payload_len: 4_096,
        alignment_bytes: 32,
        reserved_hex: ZERO_RESERVED_HEX,
        header_hex: "414f534c01000000c000000000000000001000000000000020000000000000000000000000000000000000000000000000000000000000000000000000000000",
    },
    CanonicalVector {
        id: "zero_payload",
        expected_ok: false,
        magic: *b"AOSL",
        flags: 1,
        offset_bytes: 192,
        payload_len: 0,
        alignment_bytes: 64,
        reserved_hex: ZERO_RESERVED_HEX,
        header_hex: "414f534c01000000c000000000000000000000000000000040000000000000000000000000000000000000000000000000000000000000000000000000000000",
    },
    CanonicalVector {
        id: "offset_len_overflow",
        expected_ok: false,
        magic: *b"AOSL",
        flags: 1,
        offset_bytes: 18_446_744_073_709_551_552,
        payload_len: 64,
        alignment_bytes: 64,
        reserved_hex: ZERO_RESERVED_HEX,
        header_hex: "414f534c01000000c0ffffffffffffff400000000000000040000000000000000000000000000000000000000000000000000000000000000000000000000000",
    },
    CanonicalVector {
        id: "nonzero_reserved",
        expected_ok: false,
        magic: *b"AOSL",
        flags: 1,
        offset_bytes: 192,
        payload_len: 4_096,
        alignment_bytes: 64,
        reserved_hex: "0000000000000000000000000000000000000000000000000000000000000001",
        header_hex: "414f534c01000000c000000000000000001000000000000040000000000000000000000000000000000000000000000000000000000000000000000000000001",
    },
];

fn hex_nibble(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        b'A'..=b'F' => byte - b'A' + 10,
        _ => panic!("invalid hex nibble"),
    }
}

fn decode_hex_array<const N: usize>(hex: &str) -> [u8; N] {
    let bytes = hex.as_bytes();
    assert_eq!(bytes.len(), N * 2, "unexpected hex length");
    let mut out = [0u8; N];
    let mut i = 0usize;
    while i < N {
        let Some(&hi) = bytes.get(i * 2) else {
            panic!("missing high hex nibble");
        };
        let Some(&lo) = bytes.get(i * 2 + 1) else {
            panic!("missing low hex nibble");
        };
        if let Some(slot) = out.get_mut(i) {
            *slot = (hex_nibble(hi) << 4) | hex_nibble(lo);
        }
        i += 1;
    }
    out
}

fn pack_raw_header(
    magic: [u8; 4],
    flags: u32,
    offset_bytes: u64,
    payload_len: u64,
    alignment_bytes: u64,
    reserved: [u8; 32],
) -> [u8; AOSL_HEADER_BYTES] {
    let mut raw = [0u8; AOSL_HEADER_BYTES];
    if let Some(slot) = raw.get_mut(0..4) {
        slot.copy_from_slice(&magic);
    }
    if let Some(slot) = raw.get_mut(4..8) {
        slot.copy_from_slice(&flags.to_le_bytes());
    }
    if let Some(slot) = raw.get_mut(8..16) {
        slot.copy_from_slice(&offset_bytes.to_le_bytes());
    }
    if let Some(slot) = raw.get_mut(16..24) {
        slot.copy_from_slice(&payload_len.to_le_bytes());
    }
    if let Some(slot) = raw.get_mut(24..32) {
        slot.copy_from_slice(&alignment_bytes.to_le_bytes());
    }
    if let Some(slot) = raw.get_mut(32..64) {
        slot.copy_from_slice(&reserved);
    }
    raw
}

#[test]
fn canonical_constants_match_contract() {
    assert_eq!(AOSL_MAGIC, *b"AOSL");
    assert_eq!(AOSL_HEADER_BYTES, 64);
    assert_eq!(BLACKBOARD_ALIGNMENT_BYTES, 64);
    assert_eq!(FLAG_ARROW_SLAB, 1);
    assert_eq!(QUAD64_BYTES, 64);
    assert_eq!(REFUSAL_AOSL_BLACKBOARD, 0xEB10);
    assert_eq!(REFUSAL_AOSL_BLACKBOARD, 60_176);

    assert_eq!(AOQ1_V4_HEADER_BYTES, 192);
    assert_eq!(PCCF_V2_BYTES, 768);
    assert_eq!(AOD2_FOOTER_BYTES, 4_800);
}

#[test]
fn canonical_hex_vectors_byte_for_byte_parity() {
    for vector in &CANONICAL_VECTORS {
        let reserved = decode_hex_array::<32>(vector.reserved_hex);
        let expected_wire = decode_hex_array::<AOSL_HEADER_BYTES>(vector.header_hex);
        let packed_wire = pack_raw_header(
            vector.magic,
            vector.flags,
            vector.offset_bytes,
            vector.payload_len,
            vector.alignment_bytes,
            reserved,
        );
        assert_eq!(
            packed_wire, expected_wire,
            "fixture field packing mismatch for vector {}",
            vector.id
        );

        let header = ArrowSlabHeader {
            magic: vector.magic,
            flags: vector.flags,
            offset_bytes: vector.offset_bytes,
            payload_len: vector.payload_len,
            alignment_bytes: vector.alignment_bytes,
            reserved,
        };

        if vector.expected_ok {
            assert_eq!(
                header.validate(),
                Ok(()),
                "expected validate Ok for vector {}",
                vector.id
            );
            assert_eq!(
                ArrowSlabHeader::new(vector.offset_bytes, vector.payload_len),
                Ok(header),
                "expected new() match for vector {}",
                vector.id
            );
            assert_eq!(
                header.encode(),
                Ok(expected_wire),
                "expected exact byte-for-byte encode parity for vector {}",
                vector.id
            );
            assert_eq!(
                ArrowSlabHeader::decode(&expected_wire),
                Ok(header),
                "expected decode Ok for vector {}",
                vector.id
            );
            assert_eq!(
                ArrowSlabHeader::decode_slice(&expected_wire),
                Ok(header),
                "expected decode_slice Ok for vector {}",
                vector.id
            );

            let Some(end) = vector.offset_bytes.checked_add(vector.payload_len) else {
                panic!("valid vector {} must not overflow", vector.id);
            };
            assert_eq!(header.end_offset(), Ok(end));
            assert_eq!(header.validate_slab_bounds(end), Ok(()));
            assert_eq!(
                header.validate_slab_bounds(end - 1),
                Err(REFUSAL_AOSL_BLACKBOARD)
            );
        } else {
            assert_eq!(
                header.validate(),
                Err(REFUSAL_AOSL_BLACKBOARD),
                "expected validate refusal 0xEB10 for vector {}",
                vector.id
            );
            assert_eq!(
                header.encode(),
                Err(REFUSAL_AOSL_BLACKBOARD),
                "expected encode refusal 0xEB10 for vector {}",
                vector.id
            );
            assert_eq!(
                ArrowSlabHeader::decode(&expected_wire),
                Err(REFUSAL_AOSL_BLACKBOARD),
                "expected decode refusal 0xEB10 for vector {}",
                vector.id
            );
            assert_eq!(
                ArrowSlabHeader::decode_slice(&expected_wire),
                Err(REFUSAL_AOSL_BLACKBOARD),
                "expected decode_slice refusal 0xEB10 for vector {}",
                vector.id
            );
            assert_eq!(
                header.end_offset(),
                Err(REFUSAL_AOSL_BLACKBOARD),
                "expected end_offset refusal 0xEB10 for vector {}",
                vector.id
            );
            assert_eq!(
                header.validate_slab_bounds(u64::MAX),
                Err(REFUSAL_AOSL_BLACKBOARD),
                "expected validate_slab_bounds refusal 0xEB10 for vector {}",
                vector.id
            );
        }
    }
}

#[test]
fn quad_slab_header_matches_valid_4k_wire_vector() {
    let Some(valid_4k) = CANONICAL_VECTORS.iter().find(|v| v.id == "valid_4k") else {
        panic!("valid_4k vector missing");
    };
    let valid_4k_wire = decode_hex_array::<AOSL_HEADER_BYTES>(valid_4k.header_hex);
    let Ok(header) = quad_slab_header(192, 64) else {
        panic!("64 quads at offset 192 must succeed");
    };
    assert_eq!(header.offset_bytes, 192);
    assert_eq!(header.payload_len, 4_096);
    assert_eq!(header.encode(), Ok(valid_4k_wire));
    assert_eq!(ArrowSlabHeader::decode(&valid_4k_wire), Ok(header));
}

#[test]
fn quad_slab_header_boundary_checks() {
    let max_quads = u64::MAX / QUAD64_BYTES;
    let max_aligned_offset = u64::MAX - (QUAD64_BYTES - 1);
    assert_eq!(max_quads * QUAD64_BYTES, max_aligned_offset);

    // Minimum valid quad slab at offset 0.
    let Ok(min_quad) = quad_slab_header(0, 1) else {
        panic!("1 quad at offset 0 must succeed");
    };
    assert_eq!(min_quad.end_offset(), Ok(64));
    assert_eq!(min_quad.validate_slab_bounds(64), Ok(()));
    assert_eq!(min_quad.validate_slab_bounds(63), Err(REFUSAL_AOSL_BLACKBOARD));

    // Maximum quad count from offset 0 without u64 multiplication overflow.
    let Ok(max_at_zero) = quad_slab_header(0, max_quads) else {
        panic!("max_quads at offset 0 must succeed");
    };
    assert_eq!(max_at_zero.payload_len, max_aligned_offset);
    assert_eq!(max_at_zero.end_offset(), Ok(max_aligned_offset));
    assert_eq!(
        max_at_zero.validate_slab_bounds(max_aligned_offset),
        Ok(())
    );
    assert_eq!(
        max_at_zero.validate_slab_bounds(max_aligned_offset - 1),
        Err(REFUSAL_AOSL_BLACKBOARD)
    );

    // Largest 64B-aligned offset that still accommodates 1 quad without u64 overflow.
    let last_valid_offset = u64::MAX - 127;
    assert_eq!(last_valid_offset % BLACKBOARD_ALIGNMENT_BYTES, 0);
    let Ok(last_single_quad) = quad_slab_header(last_valid_offset, 1) else {
        panic!("1 quad at u64::MAX - 127 must succeed");
    };
    assert_eq!(last_single_quad.end_offset(), Ok(max_aligned_offset));
    assert_eq!(
        last_single_quad.validate_slab_bounds(u64::MAX),
        Ok(())
    );

    // 2 quads at u64::MAX - 127 overflows u64 by 1 byte.
    assert_eq!(
        quad_slab_header(last_valid_offset, 2),
        Err(REFUSAL_AOSL_BLACKBOARD)
    );

    // Zero quad_count refusals.
    assert_eq!(quad_slab_header(0, 0), Err(REFUSAL_AOSL_BLACKBOARD));
    assert_eq!(quad_slab_header(64, 0), Err(REFUSAL_AOSL_BLACKBOARD));
    assert_eq!(quad_slab_header(192, 0), Err(REFUSAL_AOSL_BLACKBOARD));

    // Unaligned offset refusals.
    for bad_offset in [
        1u64,
        32,
        63,
        65,
        191,
        193,
        u64::MAX - 64,
        u64::MAX - 62,
        u64::MAX,
    ] {
        assert_eq!(
            quad_slab_header(bad_offset, 1),
            Err(REFUSAL_AOSL_BLACKBOARD)
        );
    }

    // Multiplication overflow in quad_count * 64.
    assert_eq!(
        quad_slab_header(0, max_quads + 1),
        Err(REFUSAL_AOSL_BLACKBOARD)
    );
    assert_eq!(quad_slab_header(0, u64::MAX), Err(REFUSAL_AOSL_BLACKBOARD));

    // Addition overflow in offset_bytes + payload_len (matches offset_len_overflow vector).
    assert_eq!(
        quad_slab_header(max_aligned_offset, 1),
        Err(REFUSAL_AOSL_BLACKBOARD)
    );
    assert_eq!(
        quad_slab_header(64, max_quads),
        Err(REFUSAL_AOSL_BLACKBOARD)
    );
}
