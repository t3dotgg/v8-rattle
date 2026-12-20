// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/use-info.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::machine_type::{
    MachineRepresentation, MachineType, machine_representation, op_shl_MachineRepresentation,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, check_for_minus_zero_mode};
use crate::src::copies::base::hashing::{hash_combine_TruncationKind_IdentifyZeros, hash_combine_b58a};

/// Enum to specify if `+0` and `-0` should be treated as the same value.
pub type IdentifyZeros = u8;
/// `+0` and `-0` should be treated as the same value.
pub const kIdentifyZeros: IdentifyZeros = 0;
/// `+0` and `-0` should be treated as different values.
pub const kDistinguishZeros: IdentifyZeros = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Truncation {
    pub kind_: Truncation_TruncationKind,
    pub identify_zeros_: IdentifyZeros,
    pub check_safe_integer_: bool,
}

impl Truncation {
    /// Constructors.
    #[inline]
    pub unsafe fn None_() -> Self { Self::new(truncation_truncation_kind::kNone, kIdentifyZeros, false) }

    #[inline]
    pub unsafe fn Bool() -> Self { Self::new(truncation_truncation_kind::kBool, kIdentifyZeros, false) }

    #[inline]
    pub unsafe fn Word32() -> Self { Self::new(truncation_truncation_kind::kWord32, kIdentifyZeros, false) }

    #[inline]
    pub unsafe fn Word32WithSafeIntCheck() -> Self {
        Self::new(truncation_truncation_kind::kWord32, kIdentifyZeros, true)
    }

    #[inline]
    pub unsafe fn Word64() -> Self { Self::new(truncation_truncation_kind::kWord64, kIdentifyZeros, false) }

    #[inline]
    pub unsafe fn BooleanAndNullAndBigIntToNumber(identify_zeros: IdentifyZeros) -> Self {
        Self::new(truncation_truncation_kind::kBooleanAndNullAndBigIntToNumber, identify_zeros, false)
    }

    #[inline]
    pub unsafe fn OddballAndBigIntToNumber(identify_zeros: IdentifyZeros) -> Self {
        Self::new(truncation_truncation_kind::kOddballAndBigIntToNumber, identify_zeros, false)
    }

    #[inline]
    pub unsafe fn Any(identify_zeros: IdentifyZeros, check_safe_integer: bool) -> Self {
        Self::new(truncation_truncation_kind::kAny, identify_zeros, check_safe_integer)
    }

    #[inline]
    pub unsafe fn Generalize(t1: Self, t2: Self) -> Self {
        Self::new(
            Self::Generalize_TruncationKind(t1.kind(), t2.kind()),
            Self::GeneralizeIdentifyZeros(t1.identify_zeros(), t2.identify_zeros()),
            t1.check_safe_integer() || t2.check_safe_integer(),
        )
    }

    /// Queries.
    #[inline]
    pub unsafe fn IsUnused(self) -> bool { self.kind_ == truncation_truncation_kind::kNone }

    #[inline]
    pub unsafe fn IsUsedAsBool(self) -> bool { Self::LessGeneral(self.kind_, truncation_truncation_kind::kBool) }

    #[inline]
    pub unsafe fn IsUsedAsWord32(self) -> bool { Self::LessGeneral(self.kind_, truncation_truncation_kind::kWord32) }

    #[inline]
    pub unsafe fn IsUsedAsWord64(self) -> bool { Self::LessGeneral(self.kind_, truncation_truncation_kind::kWord64) }

    #[inline]
    pub unsafe fn TruncatesBooleanAndNullAndBigIntToNumber(self) -> bool {
        Self::LessGeneral(self.kind_, truncation_truncation_kind::kBooleanAndNullAndBigIntToNumber)
    }

    #[inline]
    pub unsafe fn TruncatesOddballAndBigIntToNumber(self) -> bool {
        Self::LessGeneral(self.kind_, truncation_truncation_kind::kOddballAndBigIntToNumber)
    }

    #[inline]
    pub unsafe fn IdentifiesZeroAndMinusZero(self) -> bool { self.identify_zeros() == kIdentifyZeros }

    /// Operators.
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        self.kind() == other.kind()
            && self.identify_zeros() == other.identify_zeros()
            && self.check_safe_integer() == other.check_safe_integer()
    }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn IsLessGeneralThan(this: *const Self, other: Self) -> bool {
        Self::LessGeneral((*this).kind(), other.kind())
            && Self::LessGeneralIdentifyZeros((*this).identify_zeros(), other.identify_zeros())
            && (*this).check_safe_integer() <= other.check_safe_integer()
    }

    #[inline]
    pub unsafe fn identify_zeros(self) -> IdentifyZeros { self.identify_zeros_ }

    #[inline]
    pub unsafe fn check_safe_integer(self) -> bool { self.check_safe_integer_ }
}

pub type Truncation_TruncationKind = u8;
pub mod truncation_truncation_kind {
    pub const kNone: u8 = 0;
    pub const kBool: u8 = 1;
    pub const kWord32: u8 = 2;
    pub const kWord64: u8 = 3;
    pub const kOddballAndBigIntToNumber: u8 = 4;
    pub const kBooleanAndNullAndBigIntToNumber: u8 = 5;
    pub const kAny: u8 = 6;
}

impl Truncation {
    #[inline]
    pub unsafe fn new(
        kind: Truncation_TruncationKind,
        identify_zeros: IdentifyZeros,
        check_safe_integer: bool,
    ) -> Self {
        Self { kind_: kind, identify_zeros_: identify_zeros, check_safe_integer_: check_safe_integer }
    }

    #[inline]
    pub unsafe fn kind(self) -> Truncation_TruncationKind { self.kind_ }
}

#[inline]
pub unsafe fn hash_value_Truncation_ref(truncation: Truncation) -> usize {
    hash_combine_TruncationKind_IdentifyZeros(truncation.kind(), truncation.identify_zeros())
}

#[inline]
pub unsafe fn op_shl_Truncation_ref(os: *mut ostream, truncation: *const Truncation) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, Truncation::description(truncation))
}

pub type TypeCheckKind = u8;
pub mod type_check_kind {
    pub const kNone: u8 = 0;
    pub const kSignedSmall: u8 = 1;
    pub const kSigned32: u8 = 2;
    pub const kSigned64: u8 = 3;
    pub const kUnsigned64: u8 = 4;
    pub const kAdditiveSafeInteger: u8 = 5;
    pub const kNumber: u8 = 6;
    pub const kNumberOrBoolean: u8 = 7;
    pub const kNumberOrOddball: u8 = 8;
    pub const kHeapObject: u8 = 9;
    pub const kBigInt: u8 = 10;
    pub const kBigInt64: u8 = 11;
    pub const kArrayIndex: u8 = 12;
}

#[inline]
pub unsafe fn op_shl_TypeCheckKind(os: *mut ostream, type_check: TypeCheckKind) -> *mut ostream {
    match type_check {
        type_check_kind::kNone => return op_shl_char_traits_i8_i8_ptr(os, c"None".as_ptr()),
        type_check_kind::kSignedSmall => return op_shl_char_traits_i8_i8_ptr(os, c"SignedSmall".as_ptr()),
        type_check_kind::kSigned32 => return op_shl_char_traits_i8_i8_ptr(os, c"Signed32".as_ptr()),
        type_check_kind::kSigned64 => return op_shl_char_traits_i8_i8_ptr(os, c"Signed64".as_ptr()),
        type_check_kind::kUnsigned64 => return op_shl_char_traits_i8_i8_ptr(os, c"Unsigned64".as_ptr()),
        type_check_kind::kAdditiveSafeInteger => {
            return op_shl_char_traits_i8_i8_ptr(os, c"AdditiveSafeInteger".as_ptr());
        }
        type_check_kind::kNumber => return op_shl_char_traits_i8_i8_ptr(os, c"Number".as_ptr()),
        type_check_kind::kNumberOrBoolean => return op_shl_char_traits_i8_i8_ptr(os, c"NumberOrBoolean".as_ptr()),
        type_check_kind::kNumberOrOddball => return op_shl_char_traits_i8_i8_ptr(os, c"NumberOrOddball".as_ptr()),
        type_check_kind::kHeapObject => return op_shl_char_traits_i8_i8_ptr(os, c"HeapObject".as_ptr()),
        type_check_kind::kBigInt => return op_shl_char_traits_i8_i8_ptr(os, c"BigInt".as_ptr()),
        type_check_kind::kBigInt64 => return op_shl_char_traits_i8_i8_ptr(os, c"BigInt64".as_ptr()),
        type_check_kind::kArrayIndex => return op_shl_char_traits_i8_i8_ptr(os, c"ArrayIndex".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// The {UseInfo} class is used to describe a use of an input of a node.
///
/// This information is used in two different ways, based on the phase:
///
/// 1. During propagation, the use info is used to inform the input node
///    about what part of the input is used (we call this truncation) and what
///    is the preferred representation. For conversions that will require
///    checks, we also keep track of whether a minus zero check is needed.
///
/// 2. During lowering, the use info is used to properly convert the input
///    to the preferred representation. The preferred representation might be
///    insufficient to do the conversion (e.g. word32->float64 conv), so we also
///    need the signedness information to produce the correct value.
///    Additionally, use info may contain {CheckParameters} which contains
///    information for the deoptimizer such as a CallIC on which speculation
///    should be disallowed if the check fails.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseInfo {
    pub representation_: MachineRepresentation,
    pub truncation_: Truncation,
    pub type_check_: TypeCheckKind,
    pub feedback_: FeedbackSource,
}

impl UseInfo {
    #[inline]
    pub unsafe fn new(
        representation: MachineRepresentation,
        truncation: Truncation,
        type_check: TypeCheckKind,
        feedback: FeedbackSource,
    ) -> Self {
        Self { representation_: representation, truncation_: truncation, type_check_: type_check, feedback_: feedback }
    }

    #[inline]
    pub unsafe fn TruncatingWord32() -> Self {
        Self::new(machine_representation::kWord32, Truncation::Word32(), type_check_kind::kNone, FeedbackSource::new())
    }

    #[inline]
    pub unsafe fn TruncatingWord64() -> Self {
        Self::new(machine_representation::kWord64, Truncation::Word64(), type_check_kind::kNone, FeedbackSource::new())
    }

    #[inline]
    pub unsafe fn CheckedBigIntTruncatingWord64(feedback: FeedbackSource) -> Self {
        // Note that Trunction::Word64() can safely use kIdentifyZero, because
        // TypeCheckKind::kBigInt will make sure we deopt for anything other than
        // type BigInt anyway.
        Self::new(machine_representation::kWord64, Truncation::Word64(), type_check_kind::kBigInt, feedback)
    }

    #[inline]
    pub unsafe fn CheckedBigInt64AsWord64(feedback: FeedbackSource) -> Self {
        Self::new(
            machine_representation::kWord64,
            Truncation::Any(kDistinguishZeros, false),
            type_check_kind::kBigInt64,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn Word64(identify_zeros: IdentifyZeros) -> Self {
        Self::new(
            machine_representation::kWord64,
            Truncation::Any(identify_zeros, false),
            type_check_kind::kNone,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn Word() -> Self {
        Self::new(
            MachineType::PointerRepresentation(),
            Truncation::Any(kDistinguishZeros, false),
            type_check_kind::kNone,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn Bool() -> Self {
        Self::new(machine_representation::kBit, Truncation::Bool(), type_check_kind::kNone, FeedbackSource::new())
    }

    #[inline]
    pub unsafe fn Float32() -> Self {
        Self::new(
            machine_representation::kFloat32,
            Truncation::Any(kDistinguishZeros, false),
            type_check_kind::kNone,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn Float16RawBits() -> Self {
        Self::new(
            machine_representation::kFloat16RawBits,
            Truncation::Any(kDistinguishZeros, false),
            type_check_kind::kNone,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn Float64() -> Self {
        Self::new(
            machine_representation::kFloat64,
            Truncation::Any(kDistinguishZeros, false),
            type_check_kind::kNone,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn TruncatingFloat64(identify_zeros: IdentifyZeros) -> Self {
        Self::new(
            machine_representation::kFloat64,
            Truncation::OddballAndBigIntToNumber(identify_zeros),
            type_check_kind::kNone,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn CheckedSafeIntTruncatingWord32(feedback: FeedbackSource) -> Self {
        Self::new(
            machine_representation::kWord32,
            Truncation::Word32WithSafeIntCheck(),
            type_check_kind::kAdditiveSafeInteger,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn CheckedSafeIntAsWord64(feedback: FeedbackSource) -> Self {
        Self::new(
            machine_representation::kWord64,
            Truncation::Any(kDistinguishZeros, true),
            type_check_kind::kAdditiveSafeInteger,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn TruncatingFloat64OrUndefined(identify_zeros: IdentifyZeros) -> Self {
        Self::new(
            machine_representation::kFloat64,
            Truncation::BooleanAndNullAndBigIntToNumber(identify_zeros),
            type_check_kind::kNone,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn AnyTagged() -> Self {
        Self::new(
            machine_representation::kTagged,
            Truncation::Any(kDistinguishZeros, false),
            type_check_kind::kNone,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn TaggedSigned() -> Self {
        Self::new(
            machine_representation::kTaggedSigned,
            Truncation::Any(kDistinguishZeros, false),
            type_check_kind::kNone,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn TaggedPointer() -> Self {
        Self::new(
            machine_representation::kTaggedPointer,
            Truncation::Any(kDistinguishZeros, false),
            type_check_kind::kNone,
            FeedbackSource::new(),
        )
    }

    /// Possibly deoptimizing conversions.
    #[inline]
    pub unsafe fn CheckedTaggedAsArrayIndex(feedback: FeedbackSource) -> Self {
        Self::new(
            MachineType::PointerRepresentation(),
            Truncation::Any(kIdentifyZeros, false),
            type_check_kind::kArrayIndex,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn CheckedHeapObjectAsTaggedPointer(feedback: FeedbackSource) -> Self {
        Self::new(
            machine_representation::kTaggedPointer,
            Truncation::Any(kDistinguishZeros, false),
            type_check_kind::kHeapObject,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn CheckedBigIntAsTaggedPointer(feedback: FeedbackSource) -> Self {
        Self::new(
            machine_representation::kTaggedPointer,
            Truncation::Any(kDistinguishZeros, false),
            type_check_kind::kBigInt,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn CheckedSignedSmallAsTaggedSigned(feedback: FeedbackSource, identify_zeros: IdentifyZeros) -> Self {
        Self::new(
            machine_representation::kTaggedSigned,
            Truncation::Any(identify_zeros, false),
            type_check_kind::kSignedSmall,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn CheckedSignedSmallAsWord32(identify_zeros: IdentifyZeros, feedback: FeedbackSource) -> Self {
        Self::new(
            machine_representation::kWord32,
            Truncation::Any(identify_zeros, false),
            type_check_kind::kSignedSmall,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn CheckedSigned32AsWord32(identify_zeros: IdentifyZeros, feedback: FeedbackSource) -> Self {
        Self::new(
            machine_representation::kWord32,
            Truncation::Any(identify_zeros, false),
            type_check_kind::kSigned32,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn CheckedSigned64AsWord64(identify_zeros: IdentifyZeros, feedback: FeedbackSource) -> Self {
        Self::new(
            machine_representation::kWord64,
            Truncation::Any(identify_zeros, false),
            type_check_kind::kSigned64,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn CheckedUnsigned64AsWord64(identify_zeros: IdentifyZeros, feedback: FeedbackSource) -> Self {
        Self::new(
            machine_representation::kWord64,
            Truncation::Any(identify_zeros, false),
            type_check_kind::kUnsigned64,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn CheckedNumberAsFloat64(identify_zeros: IdentifyZeros, feedback: FeedbackSource) -> Self {
        Self::new(
            machine_representation::kFloat64,
            Truncation::Any(identify_zeros, false),
            type_check_kind::kNumber,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn CheckedNumberAsWord32(feedback: FeedbackSource) -> Self {
        Self::new(machine_representation::kWord32, Truncation::Word32(), type_check_kind::kNumber, feedback)
    }

    #[inline]
    pub unsafe fn CheckedNumberOrBooleanAsFloat64(identify_zeros: IdentifyZeros, feedback: FeedbackSource) -> Self {
        Self::new(
            machine_representation::kFloat64,
            Truncation::Any(identify_zeros, false),
            type_check_kind::kNumberOrBoolean,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn CheckedNumberOrOddballAsFloat64(identify_zeros: IdentifyZeros, feedback: FeedbackSource) -> Self {
        Self::new(
            machine_representation::kFloat64,
            Truncation::Any(identify_zeros, false),
            type_check_kind::kNumberOrOddball,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn CheckedNumberOrOddballAsWord32(feedback: FeedbackSource) -> Self {
        Self::new(machine_representation::kWord32, Truncation::Word32(), type_check_kind::kNumberOrOddball, feedback)
    }

    /// Undetermined representation.
    #[inline]
    pub unsafe fn Any() -> Self {
        Self::new(
            machine_representation::kNone,
            Truncation::Any(kDistinguishZeros, false),
            type_check_kind::kNone,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn AnyTruncatingToBool() -> Self {
        Self::new(machine_representation::kNone, Truncation::Bool(), type_check_kind::kNone, FeedbackSource::new())
    }

    /// Value not used.
    #[inline]
    pub unsafe fn None_() -> Self {
        Self::new(machine_representation::kNone, Truncation::None_(), type_check_kind::kNone, FeedbackSource::new())
    }

    #[inline]
    pub unsafe fn representation(this: *const Self) -> MachineRepresentation { (*this).representation_ }

    #[inline]
    pub unsafe fn truncation(this: *const Self) -> Truncation { (*this).truncation_ }

    #[inline]
    pub unsafe fn type_check(this: *const Self) -> TypeCheckKind { (*this).type_check_ }

    #[inline]
    pub unsafe fn minus_zero_check(this: *const Self) -> CheckForMinusZeroMode {
        if Self::truncation(this).IdentifiesZeroAndMinusZero() {
            check_for_minus_zero_mode::kDontCheckForMinusZero
        } else {
            check_for_minus_zero_mode::kCheckForMinusZero
        }
    }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }
}

#[inline]
pub unsafe fn op_eq(lhs: *const UseInfo, rhs: *const UseInfo) -> bool {
    UseInfo::representation(lhs) == UseInfo::representation(rhs)
        && UseInfo::truncation(lhs).op_eq(UseInfo::truncation(rhs))
        && UseInfo::type_check(lhs) == UseInfo::type_check(rhs)
        && crate::src::compiler::feedback_source::op_eq(*UseInfo::feedback(lhs), *UseInfo::feedback(rhs))
}

#[inline]
pub unsafe fn hash_value(use_info: *const UseInfo) -> usize {
    hash_combine_b58a(
        UseInfo::representation(use_info),
        UseInfo::truncation(use_info),
        UseInfo::type_check(use_info),
        UseInfo::feedback(use_info),
    )
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, use_info: *const UseInfo) -> *mut ostream {
    crate::src::compiler::feedback_source::op_shl(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_TypeCheckKind(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_Truncation_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_MachineRepresentation(os, UseInfo::representation(use_info)),
                            c", ".as_ptr(),
                        ),
                        &UseInfo::truncation(use_info),
                    ),
                    c", ".as_ptr(),
                ),
                UseInfo::type_check(use_info),
            ),
            c", ".as_ptr(),
        ),
        UseInfo::feedback(use_info),
    )
}
