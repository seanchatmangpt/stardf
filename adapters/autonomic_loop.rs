// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Canonical `v26.12.19` closed 5-stage autonomic cybernetic loop validator for
//! `stardf` Stage 1 (`Sense(OCEL2)` / `O*` RDF quad observation) and Stage 3
//! (`Admit(Kappa/Lease)` / kappa admission).
//!
//! Pure `core::`-only, `#![forbid(unsafe_code)]`, zero external dependencies,
//! zero `unwrap`/`expect`/unchecked indexing in production code.
//!
//! Closed 5-stage loop transition law (`validate_loop_transition`):
//! 1. If `from_stage` not in `1..=5` or `to_stage` not in `1..=5` -> `Err(0xE547 / E547BrokenCausalLink)`
//! 2. If `kappa` not in `1..=3` -> `Err(0xE501 / E501BadEnvelope)`
//! 3. If `from_epoch == 0` or `to_epoch == 0` -> `Err(0xE546 / E546StaleOrDestroyedEpoch)`
//! 4. If `from_stage == 5` and `to_stage == 1`:
//!    require `to_epoch == from_epoch + 1` (no `u64` overflow) else `Err(0xE546 / E546StaleOrDestroyedEpoch)`
//! 5. Else if `to_stage == from_stage + 1`:
//!    require `to_epoch == from_epoch` else `Err(0xE546 / E546StaleOrDestroyedEpoch)`;
//!    if `from_stage == 3` and `to_stage == 4` and `kappa != 1` -> `Err(0xE812 / E812IfrRefusal)`
//! 6. Else -> `Err(0xE547 / E547BrokenCausalLink)`
//!
//! Standing ceiling: `PARTIAL_ALIVE`, `ga_eligible = false`,
//! `PAPER_FIRST_PRIVATE_IMPL`, `foss_steward_exemption_claimed = false`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// Canonical contract version identifier.
pub const CONTRACT_VERSION: &str = "v26.12.19";

/// Honest standing ceiling for this adapter.
pub const HONEST_STANDING: &str = "PARTIAL_ALIVE";

/// General-availability eligibility flag (always `false` under standing ceiling).
pub const GA_ELIGIBLE: bool = false;

/// Release face mode under the standing ceiling.
pub const RELEASE_FACE_MODE: &str = "PAPER_FIRST_PRIVATE_IMPL";

/// Whether any FOSS steward exemption is claimed (always `false`).
pub const FOSS_STEWARD_EXEMPTION_CLAIMED: bool = false;

/// Stage 1: Sense (`OCEL2` / `O*` RDF observation ingestion).
pub const STAGE_SENSE: u8 = 1;

/// Stage 2: Plan (`HTN-FOND`/`POWL2` synthesis).
pub const STAGE_PLAN: u8 = 2;

/// Stage 3: Admit (`Kappa`/`Lease` admission gate).
pub const STAGE_ADMIT: u8 = 3;

/// Stage 4: Actuate (`A2A`/`MCP` boundary actuation).
pub const STAGE_ACTUATE: u8 = 4;

/// Stage 5: Receipt (feedback and provenance sealing).
pub const STAGE_RECEIPT: u8 = 5;

/// Kappa verdict 1: Admit (`1`), required to authorize `Admit (3) -> Actuate (4)`.
pub const KAPPA_ADMIT: u8 = 1;

/// Kappa verdict 2: Refuse (`2`), blocks `Admit (3) -> Actuate (4)` with `0xE812`.
pub const KAPPA_REFUSE: u8 = 2;

/// Kappa verdict 3: Partial (`3`), blocks `Admit (3) -> Actuate (4)` with `0xE812`.
pub const KAPPA_PARTIAL: u8 = 3;

/// Byte width of one `stardf` `Quad64` record (`64 B`).
pub const QUAD64_BYTES: u64 = 64;

/// Existing canonical refusal codes used by the closed 5-stage autonomic loop.
///
/// Only existing `RefusalCode` variants are permitted; no invented variants.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u16)]
pub enum RefusalCode {
    /// `0xE501` (`58625`): malformed wire envelope or out-of-range kappa verdict.
    E501BadEnvelope = 0xE501,
    /// `0xE546` (`58694`): zero, stale, skipped, or overflowing epoch.
    E546StaleOrDestroyedEpoch = 0xE546,
    /// `0xE547` (`58695`): out-of-range stage or non-sequential stage jump.
    E547BrokenCausalLink = 0xE547,
    /// `0xE812` (`59410`): failed or unstratified IFR / kappa actuation gate (`3 -> 4` without `Admit`).
    E812IfrRefusal = 0xE812,
    /// `0xEB0A` (`60170`, provisional): edge transport boundary violation.
    EB0AEdgeTransportViolation = 0xEB0A,
    /// `0xEB10` (`60176`, provisional): Arrow Blackboard alignment or `Quad64` slab violation.
    EB10BlackboardAlignment = 0xEB10,
}

impl RefusalCode {
    /// Numeric `u16` wire discriminant for this refusal code.
    pub const fn code(self) -> u16 {
        self as u16
    }

    /// Decode a numeric `u16` wire discriminant into an existing `RefusalCode` variant.
    pub const fn from_u16(raw: u16) -> Option<Self> {
        match raw {
            0xE501 => Some(Self::E501BadEnvelope),
            0xE546 => Some(Self::E546StaleOrDestroyedEpoch),
            0xE547 => Some(Self::E547BrokenCausalLink),
            0xE812 => Some(Self::E812IfrRefusal),
            0xEB0A => Some(Self::EB0AEdgeTransportViolation),
            0xEB10 => Some(Self::EB10BlackboardAlignment),
            _ => None,
        }
    }

    /// Canonical enum variant name string.
    pub const fn variant_name(self) -> &'static str {
        match self {
            Self::E501BadEnvelope => "E501BadEnvelope",
            Self::E546StaleOrDestroyedEpoch => "E546StaleOrDestroyedEpoch",
            Self::E547BrokenCausalLink => "E547BrokenCausalLink",
            Self::E812IfrRefusal => "E812IfrRefusal",
            Self::EB0AEdgeTransportViolation => "EB0AEdgeTransportViolation",
            Self::EB10BlackboardAlignment => "EB10BlackboardAlignment",
        }
    }
}

impl core::fmt::Display for RefusalCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "0x{:04X} ({})", self.code(), self.variant_name())
    }
}

/// Closed 5-stage autonomic cybernetic loop stage (`1..=5`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum LoopStage {
    /// Stage 1: Sense (`OCEL2` / `O*` RDF observation ingestion).
    Sense = STAGE_SENSE,
    /// Stage 2: Plan (`HTN-FOND`/`POWL2` synthesis).
    Plan = STAGE_PLAN,
    /// Stage 3: Admit (`Kappa`/`Lease` admission gate).
    Admit = STAGE_ADMIT,
    /// Stage 4: Actuate (`A2A`/`MCP` boundary actuation).
    Actuate = STAGE_ACTUATE,
    /// Stage 5: Receipt (feedback and provenance sealing).
    Receipt = STAGE_RECEIPT,
}

impl LoopStage {
    /// Raw `u8` stage discriminant (`1..=5`).
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Parse a `u8` stage discriminant fail-closed (`Err(0xE547)` if outside `1..=5`).
    pub const fn from_u8(raw: u8) -> Result<Self, RefusalCode> {
        match raw {
            STAGE_SENSE => Ok(Self::Sense),
            STAGE_PLAN => Ok(Self::Plan),
            STAGE_ADMIT => Ok(Self::Admit),
            STAGE_ACTUATE => Ok(Self::Actuate),
            STAGE_RECEIPT => Ok(Self::Receipt),
            _ => Err(RefusalCode::E547BrokenCausalLink),
        }
    }

    /// Canonical stage label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sense => "Sense(OCEL2)",
            Self::Plan => "Plan(HTN-FOND/POWL2)",
            Self::Admit => "Admit(Kappa/Lease)",
            Self::Actuate => "Actuate(A2A/MCP)",
            Self::Receipt => "Receipt(Feedback)",
        }
    }
}

impl core::fmt::Display for LoopStage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.label())
    }
}

/// Admission verdict (`1..=3`) evaluated at the `Admit (3) -> Actuate (4)` boundary.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum KappaVerdict {
    /// Admitted (`1`): authorizes `Admit (3) -> Actuate (4)`.
    Admit = KAPPA_ADMIT,
    /// Refused (`2`): blocks `Admit (3) -> Actuate (4)` with `0xE812`.
    Refuse = KAPPA_REFUSE,
    /// Partial (`3`): blocks `Admit (3) -> Actuate (4)` with `0xE812`.
    Partial = KAPPA_PARTIAL,
}

impl KappaVerdict {
    /// Raw `u8` verdict discriminant (`1..=3`).
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Parse a `u8` verdict discriminant fail-closed (`Err(0xE501)` if outside `1..=3`).
    pub const fn from_u8(raw: u8) -> Result<Self, RefusalCode> {
        match raw {
            KAPPA_ADMIT => Ok(Self::Admit),
            KAPPA_REFUSE => Ok(Self::Refuse),
            KAPPA_PARTIAL => Ok(Self::Partial),
            _ => Err(RefusalCode::E501BadEnvelope),
        }
    }

    /// Return `true` only for `KappaVerdict::Admit` (`1`).
    pub const fn allows_actuation(self) -> bool {
        matches!(self, Self::Admit)
    }

    /// Canonical verdict label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Admit => "Admit",
            Self::Refuse => "Refuse",
            Self::Partial => "Partial",
        }
    }
}

impl core::fmt::Display for KappaVerdict {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.label())
    }
}

/// Validate a transition in the canonical `v26.12.19` closed 5-stage autonomic
/// cybernetic loop fail-closed.
///
/// Exact 6-step transition law:
/// 1. If `from_stage` not in `1..=5` or `to_stage` not in `1..=5` -> `Err(RefusalCode::E547BrokenCausalLink)` (`0xE547`).
/// 2. If `kappa` not in `1..=3` -> `Err(RefusalCode::E501BadEnvelope)` (`0xE501`).
/// 3. If `from_epoch == 0` or `to_epoch == 0` -> `Err(RefusalCode::E546StaleOrDestroyedEpoch)` (`0xE546`).
/// 4. If `from_stage == 5` and `to_stage == 1`:
///    require `to_epoch == from_epoch + 1` (checked, no `u64` overflow), else `Err(RefusalCode::E546StaleOrDestroyedEpoch)` (`0xE546`).
/// 5. Else if `to_stage == from_stage + 1`:
///    require `to_epoch == from_epoch`, else `Err(RefusalCode::E546StaleOrDestroyedEpoch)` (`0xE546`);
///    if `from_stage == 3` and `to_stage == 4` and `kappa != 1` -> `Err(RefusalCode::E812IfrRefusal)` (`0xE812`).
/// 6. Else -> `Err(RefusalCode::E547BrokenCausalLink)` (`0xE547`).
pub const fn validate_loop_transition(
    from_stage: u8,
    to_stage: u8,
    from_epoch: u64,
    to_epoch: u64,
    kappa: u8,
) -> Result<(), RefusalCode> {
    // 1. Stage bounds 1..=5 -> Err(0xE547 / E547BrokenCausalLink).
    if from_stage < STAGE_SENSE
        || from_stage > STAGE_RECEIPT
        || to_stage < STAGE_SENSE
        || to_stage > STAGE_RECEIPT
    {
        return Err(RefusalCode::E547BrokenCausalLink);
    }

    // 2. Kappa verdict bounds 1..=3 -> Err(0xE501 / E501BadEnvelope).
    if kappa < KAPPA_ADMIT || kappa > KAPPA_PARTIAL {
        return Err(RefusalCode::E501BadEnvelope);
    }

    // 3. Epoch zero guard -> Err(0xE546 / E546StaleOrDestroyedEpoch).
    if from_epoch == 0 || to_epoch == 0 {
        return Err(RefusalCode::E546StaleOrDestroyedEpoch);
    }

    // 4. Epoch wrap Receipt(5) -> Sense(1): require to_epoch == from_epoch + 1 (no u64 overflow).
    if from_stage == STAGE_RECEIPT && to_stage == STAGE_SENSE {
        let Some(next_epoch) = from_epoch.checked_add(1) else {
            return Err(RefusalCode::E546StaleOrDestroyedEpoch);
        };
        if to_epoch != next_epoch {
            return Err(RefusalCode::E546StaleOrDestroyedEpoch);
        }
        return Ok(());
    }

    // 5. Intra-epoch forward step to_stage == from_stage + 1.
    if let Some(expected_next) = from_stage.checked_add(1) {
        if to_stage == expected_next {
            if to_epoch != from_epoch {
                return Err(RefusalCode::E546StaleOrDestroyedEpoch);
            }
            if from_stage == STAGE_ADMIT
                && to_stage == STAGE_ACTUATE
                && kappa != KAPPA_ADMIT
            {
                return Err(RefusalCode::E812IfrRefusal);
            }
            return Ok(());
        }
    }

    // 6. All other stage pairs (skip, self-loop, backward jump) -> Err(0xE547 / E547BrokenCausalLink).
    Err(RefusalCode::E547BrokenCausalLink)
}

/// Numeric `u16` adapter wrapper around [`validate_loop_transition`].
pub const fn validate_loop_transition_u16(
    from_stage: u8,
    to_stage: u8,
    from_epoch: u64,
    to_epoch: u64,
    kappa: u8,
) -> Result<(), u16> {
    match validate_loop_transition(from_stage, to_stage, from_epoch, to_epoch, kappa) {
        Ok(()) => Ok(()),
        Err(code) => Err(code.code()),
    }
}

/// Stage 1 (`Sense(OCEL2)` / `O*` RDF quad observation) validator for `stardf`.
///
/// Enforces the `Sense (1) -> Plan (2)` loop transition at `epoch` and ensures
/// `quad_count` describes a non-empty `Quad64` slab (`quad_count > 0` without
/// `u64` byte-length overflow), failing closed with `0xEB10` (`EB10BlackboardAlignment`)
/// on invalid slab bounds.
pub const fn validate_stage1_rdf_sense(
    epoch: u64,
    quad_count: u64,
    kappa: u8,
) -> Result<(), RefusalCode> {
    if let Err(code) = validate_loop_transition(STAGE_SENSE, STAGE_PLAN, epoch, epoch, kappa) {
        return Err(code);
    }
    if quad_count == 0 {
        return Err(RefusalCode::EB10BlackboardAlignment);
    }
    if quad_count.checked_mul(QUAD64_BYTES).is_none() {
        return Err(RefusalCode::EB10BlackboardAlignment);
    }
    Ok(())
}

/// Stage 3 (`Admit(Kappa/Lease)` -> `Actuate(A2A/MCP)`) kappa admission validator.
///
/// Delegates directly to [`validate_loop_transition`] for `Admit (3) -> Actuate (4)`.
pub const fn validate_stage3_kappa_admission(
    from_epoch: u64,
    to_epoch: u64,
    kappa: u8,
) -> Result<(), RefusalCode> {
    validate_loop_transition(STAGE_ADMIT, STAGE_ACTUATE, from_epoch, to_epoch, kappa)
}

/// Fail-closed `(LoopStage, epoch)` state cursor that preserves exact prior state
/// on every transition refusal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LoopCursor {
    stage: LoopStage,
    epoch: u64,
}

impl LoopCursor {
    /// Construct a cursor at `(stage, epoch)` with nonzero epoch validation.
    pub const fn new(stage: u8, epoch: u64) -> Result<Self, RefusalCode> {
        let Ok(parsed_stage) = LoopStage::from_u8(stage) else {
            return Err(RefusalCode::E547BrokenCausalLink);
        };
        if epoch == 0 {
            return Err(RefusalCode::E546StaleOrDestroyedEpoch);
        }
        Ok(Self {
            stage: parsed_stage,
            epoch,
        })
    }

    /// Current validated loop stage.
    pub const fn stage(&self) -> LoopStage {
        self.stage
    }

    /// Current nonzero lease/loop epoch.
    pub const fn epoch(&self) -> u64 {
        self.epoch
    }

    /// Attempt to advance this cursor to `(to_stage, to_epoch)` under `kappa`.
    ///
    /// On any refusal, `self` remains completely unchanged (fail-closed, zero advance).
    pub fn step(&mut self, to_stage: u8, to_epoch: u64, kappa: u8) -> Result<(), RefusalCode> {
        validate_loop_transition(self.stage.as_u8(), to_stage, self.epoch, to_epoch, kappa)?;
        let next_stage = LoopStage::from_u8(to_stage)?;
        self.stage = next_stage;
        self.epoch = to_epoch;
        Ok(())
    }
}

#[cfg(test)]
const _: () = {
    assert!(validate_loop_transition(STAGE_SENSE, STAGE_PLAN, 1, 1, KAPPA_ADMIT).is_ok());
    assert!(validate_loop_transition(STAGE_ADMIT, STAGE_ACTUATE, 1, 1, KAPPA_ADMIT).is_ok());
    assert!(validate_loop_transition(STAGE_RECEIPT, STAGE_SENSE, 1, 2, KAPPA_ADMIT).is_ok());
    assert!(validate_loop_transition(STAGE_ADMIT, STAGE_ACTUATE, 1, 1, KAPPA_REFUSE).is_err());
    assert!(validate_loop_transition(STAGE_ADMIT, STAGE_ACTUATE, 1, 1, KAPPA_PARTIAL).is_err());
};

#[cfg(test)]
#[test]
fn canonical_constants_and_standing_ceiling() {
    assert_eq!(CONTRACT_VERSION, "v26.12.19");
    assert_eq!(HONEST_STANDING, "PARTIAL_ALIVE");
    assert!(!GA_ELIGIBLE);
    assert_eq!(RELEASE_FACE_MODE, "PAPER_FIRST_PRIVATE_IMPL");
    assert!(!FOSS_STEWARD_EXEMPTION_CLAIMED);

    assert_eq!(LoopStage::Sense as u8, 1);
    assert_eq!(LoopStage::Plan as u8, 2);
    assert_eq!(LoopStage::Admit as u8, 3);
    assert_eq!(LoopStage::Actuate as u8, 4);
    assert_eq!(LoopStage::Receipt as u8, 5);
    assert_eq!(LoopStage::Sense.label(), "Sense(OCEL2)");
    assert_eq!(LoopStage::Admit.label(), "Admit(Kappa/Lease)");

    assert_eq!(KappaVerdict::Admit as u8, 1);
    assert_eq!(KappaVerdict::Refuse as u8, 2);
    assert_eq!(KappaVerdict::Partial as u8, 3);
    assert!(KappaVerdict::Admit.allows_actuation());
    assert!(!KappaVerdict::Refuse.allows_actuation());
    assert!(!KappaVerdict::Partial.allows_actuation());
}

#[cfg(test)]
#[test]
fn refusal_code_existing_variants_and_roundtrip() {
    let variants = [
        (RefusalCode::E501BadEnvelope, 0xE501u16, 58_625u16, "E501BadEnvelope"),
        (
            RefusalCode::E546StaleOrDestroyedEpoch,
            0xE546u16,
            58_694u16,
            "E546StaleOrDestroyedEpoch",
        ),
        (
            RefusalCode::E547BrokenCausalLink,
            0xE547u16,
            58_695u16,
            "E547BrokenCausalLink",
        ),
        (RefusalCode::E812IfrRefusal, 0xE812u16, 59_410u16, "E812IfrRefusal"),
        (
            RefusalCode::EB0AEdgeTransportViolation,
            0xEB0Au16,
            60_170u16,
            "EB0AEdgeTransportViolation",
        ),
        (
            RefusalCode::EB10BlackboardAlignment,
            0xEB10u16,
            60_176u16,
            "EB10BlackboardAlignment",
        ),
    ];

    for (rc, hex_val, dec_val, name) in variants {
        assert_eq!(rc.code(), hex_val);
        assert_eq!(rc.code(), dec_val);
        assert_eq!(rc.variant_name(), name);
        assert_eq!(RefusalCode::from_u16(hex_val), Some(rc));
    }

    assert_eq!(RefusalCode::from_u16(0), None);
    assert_eq!(RefusalCode::from_u16(0xFFFF), None);
}

#[cfg(test)]
#[test]
fn canonical_16_vectors_parity() {
    // Mirrors fixtures/autonomic_loop_vectors.json (5 positive + 11 negative = 16 vectors).
    let positive: [(u8, u8, u64, u64, u8); 5] = [
        (1, 2, 1, 1, 1), // sense_to_plan
        (2, 3, 1, 1, 1), // plan_to_admit
        (3, 4, 1, 1, 1), // admit_to_actuate
        (4, 5, 1, 1, 1), // actuate_to_receipt
        (5, 1, 1, 2, 1), // receipt_wrap_sense
    ];
    for (fs, ts, fe, te, k) in positive {
        assert_eq!(validate_loop_transition(fs, ts, fe, te, k), Ok(()));
        assert_eq!(validate_loop_transition_u16(fs, ts, fe, te, k), Ok(()));
    }

    let negative: [(u8, u8, u64, u64, u8, RefusalCode); 11] = [
        (1, 2, 0, 0, 1, RefusalCode::E546StaleOrDestroyedEpoch), // epoch_zero
        (5, 1, 1, 1, 1, RefusalCode::E546StaleOrDestroyedEpoch), // stale_epoch_wrap
        (1, 2, 1, 2, 1, RefusalCode::E546StaleOrDestroyedEpoch), // skipped_epoch_intra
        (
            5,
            1,
            u64::MAX,
            u64::MAX,
            1,
            RefusalCode::E546StaleOrDestroyedEpoch,
        ), // u64_max_wrap_overflow
        (1, 4, 1, 1, 1, RefusalCode::E547BrokenCausalLink), // skip_1_to_4
        (4, 2, 1, 1, 1, RefusalCode::E547BrokenCausalLink), // reverse_4_to_2
        (1, 1, 1, 1, 1, RefusalCode::E547BrokenCausalLink), // self_loop_1_to_1
        (5, 6, 1, 1, 1, RefusalCode::E547BrokenCausalLink), // invalid_stage_6
        (3, 4, 1, 1, 2, RefusalCode::E812IfrRefusal),       // refuse_at_actuate_0xe812
        (3, 4, 1, 1, 3, RefusalCode::E812IfrRefusal),       // partial_at_actuate_0xe812
        (3, 4, 1, 1, 0, RefusalCode::E501BadEnvelope),      // invalid_kappa_0_0xe501
    ];
    for (fs, ts, fe, te, k, expected) in negative {
        assert_eq!(validate_loop_transition(fs, ts, fe, te, k), Err(expected));
        assert_eq!(
            validate_loop_transition_u16(fs, ts, fe, te, k),
            Err(expected.code())
        );
    }
}

#[cfg(test)]
#[test]
fn exhaustive_stage_matrix_and_kappa_semantics() {
    for fs in 1u8..=5 {
        for ts in 1u8..=5 {
            for k in 1u8..=3 {
                if fs == 5 && ts == 1 {
                    assert_eq!(validate_loop_transition(fs, ts, 7, 8, k), Ok(()));
                    assert_eq!(
                        validate_loop_transition(fs, ts, 7, 7, k),
                        Err(RefusalCode::E546StaleOrDestroyedEpoch)
                    );
                } else if ts == fs + 1 {
                    let expected = if fs == 3 && ts == 4 && k != 1 {
                        Err(RefusalCode::E812IfrRefusal)
                    } else {
                        Ok(())
                    };
                    assert_eq!(validate_loop_transition(fs, ts, 7, 7, k), expected);
                    assert_eq!(
                        validate_loop_transition(fs, ts, 7, 8, k),
                        Err(RefusalCode::E546StaleOrDestroyedEpoch)
                    );
                } else {
                    assert_eq!(
                        validate_loop_transition(fs, ts, 7, 7, k),
                        Err(RefusalCode::E547BrokenCausalLink)
                    );
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn rule_precedence_and_u64_max_boundaries() {
    // Rule 1 precedes rule 2 (bad kappa) and rule 3 (zero epoch).
    for (fs, ts) in [(0u8, 1u8), (1, 0), (0, 0), (6, 1), (5, 6), (u8::MAX, 2)] {
        assert_eq!(
            validate_loop_transition(fs, ts, 0, 0, 0),
            Err(RefusalCode::E547BrokenCausalLink)
        );
    }

    // Rule 2 precedes rule 3 (zero epoch) and rule 5/6.
    for bad_kappa in [0u8, 4, 99, u8::MAX] {
        assert_eq!(
            validate_loop_transition(1, 3, 0, 0, bad_kappa),
            Err(RefusalCode::E501BadEnvelope)
        );
        assert_eq!(
            validate_loop_transition(3, 4, 1, 1, bad_kappa),
            Err(RefusalCode::E501BadEnvelope)
        );
    }

    // Rule 3 precedes rule 4/5/6 (even on non-adjacent stages 1->4).
    for (fe, te) in [(0u64, 0u64), (0, 1), (1, 0)] {
        assert_eq!(
            validate_loop_transition(1, 4, fe, te, 1),
            Err(RefusalCode::E546StaleOrDestroyedEpoch)
        );
        assert_eq!(
            validate_loop_transition(3, 4, fe, te, 2),
            Err(RefusalCode::E546StaleOrDestroyedEpoch)
        );
    }

    // Rule 5 epoch check precedes 3->4 kappa check.
    assert_eq!(
        validate_loop_transition(3, 4, 1, 2, 2),
        Err(RefusalCode::E546StaleOrDestroyedEpoch)
    );

    // u64::MAX boundary behavior.
    assert_eq!(
        validate_loop_transition(5, 1, u64::MAX - 1, u64::MAX, 1),
        Ok(())
    );
    for bad_to in [0u64, 1, u64::MAX - 1, u64::MAX] {
        assert_eq!(
            validate_loop_transition(5, 1, u64::MAX, bad_to, 1),
            Err(RefusalCode::E546StaleOrDestroyedEpoch)
        );
    }
    assert_eq!(
        validate_loop_transition(1, 2, u64::MAX, u64::MAX, 1),
        Ok(())
    );
    assert_eq!(
        validate_loop_transition(3, 4, u64::MAX, u64::MAX, 1),
        Ok(())
    );
}

#[cfg(test)]
#[test]
fn stage1_stage3_and_loop_cursor_fail_closed() {
    // Stage 1: O* RDF sense validation.
    assert_eq!(validate_stage1_rdf_sense(1, 1, KAPPA_ADMIT), Ok(()));
    assert_eq!(
        validate_stage1_rdf_sense(1, u64::MAX / QUAD64_BYTES, KAPPA_PARTIAL),
        Ok(())
    );
    assert_eq!(
        validate_stage1_rdf_sense(0, 1, KAPPA_ADMIT),
        Err(RefusalCode::E546StaleOrDestroyedEpoch)
    );
    assert_eq!(
        validate_stage1_rdf_sense(1, 1, 0),
        Err(RefusalCode::E501BadEnvelope)
    );
    assert_eq!(
        validate_stage1_rdf_sense(1, 0, KAPPA_ADMIT),
        Err(RefusalCode::EB10BlackboardAlignment)
    );
    assert_eq!(
        validate_stage1_rdf_sense(1, (u64::MAX / QUAD64_BYTES) + 1, KAPPA_ADMIT),
        Err(RefusalCode::EB10BlackboardAlignment)
    );

    // Stage 3: Kappa admission gate.
    assert_eq!(validate_stage3_kappa_admission(1, 1, KAPPA_ADMIT), Ok(()));
    assert_eq!(
        validate_stage3_kappa_admission(1, 1, KAPPA_REFUSE),
        Err(RefusalCode::E812IfrRefusal)
    );
    assert_eq!(
        validate_stage3_kappa_admission(1, 1, KAPPA_PARTIAL),
        Err(RefusalCode::E812IfrRefusal)
    );

    // LoopCursor preserves exact state on refusal and advances across epoch wrap.
    assert_eq!(
        LoopCursor::new(0, 1),
        Err(RefusalCode::E547BrokenCausalLink)
    );
    assert_eq!(
        LoopCursor::new(1, 0),
        Err(RefusalCode::E546StaleOrDestroyedEpoch)
    );

    let Ok(mut cursor) = LoopCursor::new(STAGE_SENSE, 1) else {
        panic!("cursor initialization at stage 1 epoch 1 must succeed");
    };
    assert_eq!(cursor.step(STAGE_PLAN, 1, KAPPA_ADMIT), Ok(()));
    assert_eq!(cursor.step(STAGE_ADMIT, 1, KAPPA_ADMIT), Ok(()));

    // Refuse actuation without Kappa Admit and prove state did not advance.
    assert_eq!(
        cursor.step(STAGE_ACTUATE, 1, KAPPA_PARTIAL),
        Err(RefusalCode::E812IfrRefusal)
    );
    assert_eq!(cursor.stage(), LoopStage::Admit);
    assert_eq!(cursor.epoch(), 1);

    // Now admit and complete the cycle through epoch 2.
    assert_eq!(cursor.step(STAGE_ACTUATE, 1, KAPPA_ADMIT), Ok(()));
    assert_eq!(cursor.step(STAGE_RECEIPT, 1, KAPPA_ADMIT), Ok(()));
    assert_eq!(cursor.step(STAGE_SENSE, 2, KAPPA_ADMIT), Ok(()));
    assert_eq!(cursor.stage(), LoopStage::Sense);
    assert_eq!(cursor.epoch(), 2);

    // Stale wrap attempt leaves cursor untouched at (Sense, 2).
    assert_eq!(
        cursor.step(STAGE_PLAN, 1, KAPPA_ADMIT),
        Err(RefusalCode::E546StaleOrDestroyedEpoch)
    );
    assert_eq!(cursor.stage(), LoopStage::Sense);
    assert_eq!(cursor.epoch(), 2);
}
