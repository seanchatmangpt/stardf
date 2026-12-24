// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Canonical 64-byte little-endian Arrow Blackboard (`AOSL`) slab header codec
//! and RDF-quad slab helper for `stardf`.
//!
//! Layout (`#[repr(C, align(64))]`, 64 bytes total, zero heap allocation):
//! - `[0..4]`:   `magic` = `b"AOSL"` (`[0x41, 0x4F, 0x53, 0x4C]`)
//! - `[4..8]`:   `flags`: `u32` LE (must equal `1`, `FLAG_ARROW_SLAB = 1 << 0`)
//! - `[8..16]`:  `offset_bytes`: `u64` LE (must be a multiple of `64`)
//! - `[16..24]`: `payload_len`: `u64` LE (must be `> 0`, and `offset_bytes + payload_len` must not overflow `u64`)
//! - `[24..32]`: `alignment_bytes`: `u64` LE (must equal `64`)
//! - `[32..64]`: `reserved`: `[u8; 32]` (must be all `0x00`)
//!
//! Any invariant violation refuses fail-closed with `Err(0xEB10)` (`60176`).
//!
//! Companion frame sizes (all multiples of 64 bytes):
//! - `AoQ1 v4` header = `192 B` (`3 × 64`)
//! - `PccfV2` = `768 B` (`12 × 64`)
//! - `AOD2` footer = `4,800 B` (`75 × 64`)
//!
//! Note: `wasm-strip` is density-only (never secrecy); `ga_eligible = false`,
//! `PARTIAL_ALIVE`.

// Standalone crate root: add #![no_std] in your crate lib.rs.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// Canonical 4-byte wire magic for an Arrow Blackboard slab header (`"AOSL"`).
pub const AOSL_MAGIC: [u8; 4] = [0x41, 0x4F, 0x53, 0x4C];

/// Exact byte length and required alignment of an `AOSL` header (`64 B`).
pub const AOSL_HEADER_BYTES: usize = 64;

/// Required cache-line alignment in bytes (`64 B`).
pub const BLACKBOARD_ALIGNMENT_BYTES: u64 = 64;

/// Required flag bit for Arrow Blackboard slabs (`1 << 0`).
pub const FLAG_ARROW_SLAB: u32 = 1 << 0;

/// Byte width of one `stardf` `Quad64` record (`64 B`, one cache line).
pub const QUAD64_BYTES: u64 = 64;

/// Fail-closed refusal code on any `AOSL` / Arrow Blackboard invariant violation (`60176`).
pub const REFUSAL_AOSL_BLACKBOARD: u16 = 0xEB10;

/// Companion `AoQ1 v4` header size: `192 B` (`3 × 64 B`).
pub const AOQ1_V4_HEADER_BYTES: usize = 192;

/// Companion `PccfV2` envelope size: `768 B` (`12 × 64 B`).
pub const PCCF_V2_BYTES: usize = 768;

/// Companion `AOD2` footer size: `4,800 B` (`75 × 64 B`).
pub const AOD2_FOOTER_BYTES: usize = 4_800;

/// Canonical 64-byte little-endian Arrow Blackboard (`AOSL`) header.
#[repr(C, align(64))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ArrowSlabHeader {
    /// Bytes `[0..4]`: wire magic (`b"AOSL"` / `[0x41, 0x4F, 0x53, 0x4C]`).
    pub magic: [u8; 4],
    /// Bytes `[4..8]`: `u32` LE flags (must equal `FLAG_ARROW_SLAB = 1`).
    pub flags: u32,
    /// Bytes `[8..16]`: `u64` LE byte offset of payload (must be a multiple of `64`).
    pub offset_bytes: u64,
    /// Bytes `[16..24]`: `u64` LE payload byte length (must be `> 0`, non-overflowing with `offset_bytes`).
    pub payload_len: u64,
    /// Bytes `[24..32]`: `u64` LE alignment in bytes (must equal `64`).
    pub alignment_bytes: u64,
    /// Bytes `[32..64]`: reserved slack (must be all `0x00`).
    pub reserved: [u8; 32],
}

const _: () = assert!(core::mem::size_of::<ArrowSlabHeader>() == AOSL_HEADER_BYTES);
const _: () = assert!(core::mem::align_of::<ArrowSlabHeader>() == 64);
const _: () = assert!(core::mem::offset_of!(ArrowSlabHeader, magic) == 0);
const _: () = assert!(core::mem::offset_of!(ArrowSlabHeader, flags) == 4);
const _: () = assert!(core::mem::offset_of!(ArrowSlabHeader, offset_bytes) == 8);
const _: () = assert!(core::mem::offset_of!(ArrowSlabHeader, payload_len) == 16);
const _: () = assert!(core::mem::offset_of!(ArrowSlabHeader, alignment_bytes) == 24);
const _: () = assert!(core::mem::offset_of!(ArrowSlabHeader, reserved) == 32);

const _: () = assert!(AOQ1_V4_HEADER_BYTES == 3 * AOSL_HEADER_BYTES);
const _: () = assert!(PCCF_V2_BYTES == 12 * AOSL_HEADER_BYTES);
const _: () = assert!(AOD2_FOOTER_BYTES == 75 * AOSL_HEADER_BYTES);

impl ArrowSlabHeader {
    /// Construct and validate a canonical `AOSL` header.
    ///
    /// Returns `Err(0xEB10)` if `offset_bytes` is not 64-byte aligned,
    /// `payload_len == 0`, or `offset_bytes + payload_len` overflows `u64`.
    pub const fn new(offset_bytes: u64, payload_len: u64) -> Result<Self, u16> {
        let header = Self {
            magic: AOSL_MAGIC,
            flags: FLAG_ARROW_SLAB,
            offset_bytes,
            payload_len,
            alignment_bytes: BLACKBOARD_ALIGNMENT_BYTES,
            reserved: [0u8; 32],
        };
        match header.validate() {
            Ok(()) => Ok(header),
            Err(code) => Err(code),
        }
    }

    /// Validate all `AOSL` header invariants fail-closed (`Err(0xEB10)`).
    pub const fn validate(&self) -> Result<(), u16> {
        let [m0, m1, m2, m3] = self.magic;
        let [a0, a1, a2, a3] = AOSL_MAGIC;
        if m0 != a0 || m1 != a1 || m2 != a2 || m3 != a3 {
            return Err(REFUSAL_AOSL_BLACKBOARD);
        }
        if self.flags != FLAG_ARROW_SLAB {
            return Err(REFUSAL_AOSL_BLACKBOARD);
        }
        if self.offset_bytes % BLACKBOARD_ALIGNMENT_BYTES != 0 {
            return Err(REFUSAL_AOSL_BLACKBOARD);
        }
        if self.payload_len == 0 {
            return Err(REFUSAL_AOSL_BLACKBOARD);
        }
        if self.offset_bytes.checked_add(self.payload_len).is_none() {
            return Err(REFUSAL_AOSL_BLACKBOARD);
        }
        if self.alignment_bytes != BLACKBOARD_ALIGNMENT_BYTES {
            return Err(REFUSAL_AOSL_BLACKBOARD);
        }
        let [
            r0, r1, r2, r3, r4, r5, r6, r7,
            r8, r9, r10, r11, r12, r13, r14, r15,
            r16, r17, r18, r19, r20, r21, r22, r23,
            r24, r25, r26, r27, r28, r29, r30, r31,
        ] = self.reserved;
        if (r0
            | r1
            | r2
            | r3
            | r4
            | r5
            | r6
            | r7
            | r8
            | r9
            | r10
            | r11
            | r12
            | r13
            | r14
            | r15
            | r16
            | r17
            | r18
            | r19
            | r20
            | r21
            | r22
            | r23
            | r24
            | r25
            | r26
            | r27
            | r28
            | r29
            | r30
            | r31)
            != 0
        {
            return Err(REFUSAL_AOSL_BLACKBOARD);
        }
        Ok(())
    }

    /// Encode this header into canonical 64-byte little-endian wire format.
    ///
    /// Validates first and refuses with `Err(0xEB10)` if any field is invalid.
    pub const fn encode(&self) -> Result<[u8; AOSL_HEADER_BYTES], u16> {
        if let Err(code) = self.validate() {
            return Err(code);
        }
        let [m0, m1, m2, m3] = self.magic;
        let [f0, f1, f2, f3] = self.flags.to_le_bytes();
        let [o0, o1, o2, o3, o4, o5, o6, o7] = self.offset_bytes.to_le_bytes();
        let [p0, p1, p2, p3, p4, p5, p6, p7] = self.payload_len.to_le_bytes();
        let [a0, a1, a2, a3, a4, a5, a6, a7] = self.alignment_bytes.to_le_bytes();
        let [
            r0, r1, r2, r3, r4, r5, r6, r7,
            r8, r9, r10, r11, r12, r13, r14, r15,
            r16, r17, r18, r19, r20, r21, r22, r23,
            r24, r25, r26, r27, r28, r29, r30, r31,
        ] = self.reserved;
        Ok([
            m0, m1, m2, m3,
            f0, f1, f2, f3,
            o0, o1, o2, o3, o4, o5, o6, o7,
            p0, p1, p2, p3, p4, p5, p6, p7,
            a0, a1, a2, a3, a4, a5, a6, a7,
            r0, r1, r2, r3, r4, r5, r6, r7,
            r8, r9, r10, r11, r12, r13, r14, r15,
            r16, r17, r18, r19, r20, r21, r22, r23,
            r24, r25, r26, r27, r28, r29, r30, r31,
        ])
    }

    /// Decode and strictly validate a 64-byte little-endian `AOSL` header.
    ///
    /// Refuses any violation with `Err(0xEB10)`.
    pub const fn decode(raw: &[u8; AOSL_HEADER_BYTES]) -> Result<Self, u16> {
        let &[
            m0, m1, m2, m3,
            f0, f1, f2, f3,
            o0, o1, o2, o3, o4, o5, o6, o7,
            p0, p1, p2, p3, p4, p5, p6, p7,
            a0, a1, a2, a3, a4, a5, a6, a7,
            r0, r1, r2, r3, r4, r5, r6, r7,
            r8, r9, r10, r11, r12, r13, r14, r15,
            r16, r17, r18, r19, r20, r21, r22, r23,
            r24, r25, r26, r27, r28, r29, r30, r31,
        ] = raw;
        let header = Self {
            magic: [m0, m1, m2, m3],
            flags: u32::from_le_bytes([f0, f1, f2, f3]),
            offset_bytes: u64::from_le_bytes([o0, o1, o2, o3, o4, o5, o6, o7]),
            payload_len: u64::from_le_bytes([p0, p1, p2, p3, p4, p5, p6, p7]),
            alignment_bytes: u64::from_le_bytes([a0, a1, a2, a3, a4, a5, a6, a7]),
            reserved: [
                r0, r1, r2, r3, r4, r5, r6, r7,
                r8, r9, r10, r11, r12, r13, r14, r15,
                r16, r17, r18, r19, r20, r21, r22, r23,
                r24, r25, r26, r27, r28, r29, r30, r31,
            ],
        };
        match header.validate() {
            Ok(()) => Ok(header),
            Err(code) => Err(code),
        }
    }

    /// Decode and validate from an arbitrarily sized byte slice.
    ///
    /// Returns `Err(0xEB10)` if `raw.len() != 64` or any header invariant fails.
    pub fn decode_slice(raw: &[u8]) -> Result<Self, u16> {
        let fixed: &[u8; AOSL_HEADER_BYTES] =
            raw.try_into().map_err(|_| REFUSAL_AOSL_BLACKBOARD)?;
        Self::decode(fixed)
    }

    /// Return the checked exclusive end offset (`offset_bytes + payload_len`).
    pub const fn end_offset(&self) -> Result<u64, u16> {
        if let Err(code) = self.validate() {
            return Err(code);
        }
        match self.offset_bytes.checked_add(self.payload_len) {
            Some(end) => Ok(end),
            None => Err(REFUSAL_AOSL_BLACKBOARD),
        }
    }

    /// Verify that this header is valid and its slab `[offset_bytes .. offset_bytes + payload_len]`
    /// fits within `buffer_len` bytes.
    pub const fn validate_slab_bounds(&self, buffer_len: u64) -> Result<(), u16> {
        match self.end_offset() {
            Ok(end) if end <= buffer_len => Ok(()),
            _ => Err(REFUSAL_AOSL_BLACKBOARD),
        }
    }
}

/// Construct a canonical `AOSL` header for an RDF `Quad64` slab (`64 B` per quad).
///
/// Computes `payload_len = quad_count * 64` with checked arithmetic and validates
/// alignment, non-zero length (`quad_count > 0`), and `offset_bytes + payload_len`
/// overflow. Refuses any violation with `Err(0xEB10)`.
pub const fn quad_slab_header(
    offset_bytes: u64,
    quad_count: u64,
) -> Result<ArrowSlabHeader, u16> {
    let payload_len = match quad_count.checked_mul(QUAD64_BYTES) {
        Some(len) => len,
        None => return Err(REFUSAL_AOSL_BLACKBOARD),
    };
    ArrowSlabHeader::new(offset_bytes, payload_len)
}

#[cfg(test)]
mod tests {
    use super::{
        quad_slab_header, ArrowSlabHeader, AOD2_FOOTER_BYTES, AOQ1_V4_HEADER_BYTES,
        AOSL_HEADER_BYTES, AOSL_MAGIC, BLACKBOARD_ALIGNMENT_BYTES, FLAG_ARROW_SLAB,
        PCCF_V2_BYTES, QUAD64_BYTES, REFUSAL_AOSL_BLACKBOARD,
    };

    const CONST_HEADER: ArrowSlabHeader = match ArrowSlabHeader::new(64, 4_096) {
        Ok(h) => h,
        Err(_) => panic!("const header construction failed"),
    };
    const CONST_WIRE: [u8; AOSL_HEADER_BYTES] = match CONST_HEADER.encode() {
        Ok(w) => w,
        Err(_) => panic!("const header encode failed"),
    };
    const CONST_QUAD_HEADER: ArrowSlabHeader = match quad_slab_header(128, 64) {
        Ok(h) => h,
        Err(_) => panic!("const quad slab header failed"),
    };

    #[test]
    fn layout_and_companion_frame_constants() {
        assert_eq!(core::mem::size_of::<ArrowSlabHeader>(), 64);
        assert_eq!(core::mem::align_of::<ArrowSlabHeader>(), 64);
        assert_eq!(AOSL_HEADER_BYTES, 64);
        assert_eq!(BLACKBOARD_ALIGNMENT_BYTES, 64);
        assert_eq!(QUAD64_BYTES, 64);
        assert_eq!(AOSL_MAGIC, [0x41, 0x4F, 0x53, 0x4C]);
        assert_eq!(FLAG_ARROW_SLAB, 1);
        assert_eq!(REFUSAL_AOSL_BLACKBOARD, 0xEB10);
        assert_eq!(REFUSAL_AOSL_BLACKBOARD, 60_176);

        assert_eq!(AOQ1_V4_HEADER_BYTES, 192);
        assert_eq!(AOQ1_V4_HEADER_BYTES, 3 * 64);
        assert_eq!(PCCF_V2_BYTES, 768);
        assert_eq!(PCCF_V2_BYTES, 12 * 64);
        assert_eq!(AOD2_FOOTER_BYTES, 4_800);
        assert_eq!(AOD2_FOOTER_BYTES, 75 * 64);

        assert_eq!(CONST_QUAD_HEADER.offset_bytes, 128);
        assert_eq!(CONST_QUAD_HEADER.payload_len, 4_096);
        assert_eq!(ArrowSlabHeader::decode(&CONST_WIRE), Ok(CONST_HEADER));
    }

    #[test]
    fn roundtrip_valid_header_and_wire_offsets() {
        let Ok(header) = ArrowSlabHeader::new(128, 4_096) else {
            panic!("expected valid header");
        };
        let Ok(wire) = header.encode() else {
            panic!("expected valid encode");
        };

        assert_eq!(wire.get(0..4), Some([0x41, 0x4F, 0x53, 0x4C].as_slice()));
        assert_eq!(wire.get(4..8), Some(1u32.to_le_bytes().as_slice()));
        assert_eq!(wire.get(8..16), Some(128u64.to_le_bytes().as_slice()));
        assert_eq!(wire.get(16..24), Some(4_096u64.to_le_bytes().as_slice()));
        assert_eq!(wire.get(24..32), Some(64u64.to_le_bytes().as_slice()));
        assert_eq!(wire.get(32..64), Some([0u8; 32].as_slice()));

        assert_eq!(ArrowSlabHeader::decode(&wire), Ok(header));
        assert_eq!(ArrowSlabHeader::decode_slice(&wire), Ok(header));

        let Ok(min_header) = ArrowSlabHeader::new(0, 1) else {
            panic!("offset 0 len 1 should be valid");
        };
        let Ok(min_wire) = min_header.encode() else {
            panic!("min header encode should succeed");
        };
        assert_eq!(ArrowSlabHeader::decode(&min_wire), Ok(min_header));
    }

    #[test]
    fn decode_slice_rejects_wrong_length() {
        assert_eq!(ArrowSlabHeader::decode_slice(&[]), Err(0xEB10));
        assert_eq!(ArrowSlabHeader::decode_slice(&[0u8; 63]), Err(0xEB10));
        assert_eq!(ArrowSlabHeader::decode_slice(&[0u8; 65]), Err(0xEB10));
    }

    #[test]
    fn rejects_bad_magic() {
        let mut wire = CONST_WIRE;
        if let Some(b) = wire.get_mut(0) {
            *b = b'X';
        }
        assert_eq!(ArrowSlabHeader::decode(&wire), Err(0xEB10));

        let mut header = CONST_HEADER;
        header.magic = *b"AOQ1";
        assert_eq!(header.validate(), Err(0xEB10));
        assert_eq!(header.encode(), Err(0xEB10));

        header.magic = *b"aosl";
        assert_eq!(header.validate(), Err(0xEB10));
    }

    #[test]
    fn rejects_bad_flags() {
        for bad_flags in [0u32, 2, 3, 1u32.swap_bytes(), u32::MAX] {
            let mut header = CONST_HEADER;
            header.flags = bad_flags;
            assert_eq!(header.validate(), Err(0xEB10));
            assert_eq!(header.encode(), Err(0xEB10));

            let mut wire = CONST_WIRE;
            if let Some(slot) = wire.get_mut(4..8) {
                slot.copy_from_slice(&bad_flags.to_le_bytes());
            }
            assert_eq!(ArrowSlabHeader::decode(&wire), Err(0xEB10));
        }
    }

    #[test]
    fn rejects_unaligned_offset() {
        for bad_offset in [1u64, 32, 63, 65, 127, u64::MAX - 62] {
            assert_eq!(ArrowSlabHeader::new(bad_offset, 64), Err(0xEB10));

            let mut wire = CONST_WIRE;
            if let Some(slot) = wire.get_mut(8..16) {
                slot.copy_from_slice(&bad_offset.to_le_bytes());
            }
            assert_eq!(ArrowSlabHeader::decode(&wire), Err(0xEB10));
        }
    }

    #[test]
    fn rejects_zero_payload_and_offset_overflow() {
        assert_eq!(ArrowSlabHeader::new(0, 0), Err(0xEB10));
        assert_eq!(ArrowSlabHeader::new(64, 0), Err(0xEB10));

        // 0xFFFF_FFFF_FFFF_FFC0 is 64-byte aligned, +64 overflows u64.
        let aligned_near_max = u64::MAX - 63;
        assert_eq!(aligned_near_max % 64, 0);
        assert_eq!(ArrowSlabHeader::new(aligned_near_max, 64), Err(0xEB10));
        assert_eq!(ArrowSlabHeader::new(64, u64::MAX - 63), Err(0xEB10));

        let mut wire = CONST_WIRE;
        if let Some(slot) = wire.get_mut(8..16) {
            slot.copy_from_slice(&aligned_near_max.to_le_bytes());
        }
        if let Some(slot) = wire.get_mut(16..24) {
            slot.copy_from_slice(&64u64.to_le_bytes());
        }
        assert_eq!(ArrowSlabHeader::decode(&wire), Err(0xEB10));

        // Largest non-overflowing payload at aligned_near_max is 63 bytes.
        let Ok(boundary) = ArrowSlabHeader::new(aligned_near_max, 63) else {
            panic!("boundary header should fit in u64::MAX");
        };
        assert_eq!(boundary.end_offset(), Ok(u64::MAX));
    }

    #[test]
    fn rejects_bad_alignment() {
        for bad_align in [0u64, 1, 32, 128, 4_096, 64u64.swap_bytes(), u64::MAX] {
            let mut header = CONST_HEADER;
            header.alignment_bytes = bad_align;
            assert_eq!(header.validate(), Err(0xEB10));
            assert_eq!(header.encode(), Err(0xEB10));

            let mut wire = CONST_WIRE;
            if let Some(slot) = wire.get_mut(24..32) {
                slot.copy_from_slice(&bad_align.to_le_bytes());
            }
            assert_eq!(ArrowSlabHeader::decode(&wire), Err(0xEB10));
        }
    }

    #[test]
    fn rejects_nonzero_reserved_bytes() {
        let mut offset = 32usize;
        while offset < 64 {
            for val in [0x01u8, 0x80u8, 0xFFu8] {
                let mut wire = CONST_WIRE;
                if let Some(b) = wire.get_mut(offset) {
                    *b = val;
                }
                assert_eq!(ArrowSlabHeader::decode(&wire), Err(0xEB10));
            }
            offset += 1;
        }

        let mut header = CONST_HEADER;
        if let Some(b) = header.reserved.get_mut(31) {
            *b = 1;
        }
        assert_eq!(header.validate(), Err(0xEB10));
        assert_eq!(header.encode(), Err(0xEB10));
    }

    #[test]
    fn quad_slab_header_valid_and_refusals() {
        let Ok(single) = quad_slab_header(0, 1) else {
            panic!("1 quad should be valid");
        };
        assert_eq!(single.offset_bytes, 0);
        assert_eq!(single.payload_len, 64);
        assert_eq!(single.alignment_bytes, 64);
        assert_eq!(single.flags, 1);

        let Ok(batch) = quad_slab_header(192, 64) else {
            panic!("64-quad slab should be valid");
        };
        assert_eq!(batch.offset_bytes, 192);
        assert_eq!(batch.payload_len, 4_096);
        let Ok(wire) = batch.encode() else {
            panic!("encode quad slab should succeed");
        };
        assert_eq!(ArrowSlabHeader::decode(&wire), Ok(batch));

        assert_eq!(quad_slab_header(0, 0), Err(0xEB10));
        assert_eq!(quad_slab_header(64, 0), Err(0xEB10));
        assert_eq!(quad_slab_header(63, 1), Err(0xEB10));
        assert_eq!(quad_slab_header(1, 64), Err(0xEB10));
        assert_eq!(quad_slab_header(0, (u64::MAX / 64) + 1), Err(0xEB10));
        assert_eq!(quad_slab_header(0, u64::MAX), Err(0xEB10));
        assert_eq!(quad_slab_header(u64::MAX - 63, 1), Err(0xEB10));

        let Ok(edge) = quad_slab_header(u64::MAX - 127, 1) else {
            panic!("non-overflowing edge should be valid");
        };
        assert_eq!(edge.end_offset(), Ok(u64::MAX - 63));
    }

    #[test]
    fn slab_bounds_validation() {
        let Ok(header) = quad_slab_header(64, 4) else {
            panic!("4-quad slab should be valid");
        };
        assert_eq!(header.end_offset(), Ok(320));
        assert_eq!(header.validate_slab_bounds(320), Ok(()));
        assert_eq!(header.validate_slab_bounds(1_024), Ok(()));
        assert_eq!(header.validate_slab_bounds(319), Err(0xEB10));
        assert_eq!(header.validate_slab_bounds(0), Err(0xEB10));
    }
}
