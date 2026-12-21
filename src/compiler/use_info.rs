// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/use-info.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::base::hashing::{HashValueWithId, HashValueWithValue, hash_combine_with_2_args_2, hash_combine_with_4_args};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, print_machine_representation};
use crate::src::compiler::feedback_source;
use crate::src::compiler::feedback_source::{FeedbackSource, print_feedback_source};
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::operator::OpShl;
use crate::src::compiler::turboshaft::operations::EqWithLhs;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::is64};

/// Enum to specify if `+0` and `-0` should be treated as the same value.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IdentifyZeros {
    /// `+0` and `-0` should be treated as the same value.
    IdentifyZeros,
    /// `+0` and `-0` should be treated as different values.
    DistinguishZeros,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Truncation {
    pub kind: TruncationKind,
    pub identify_zeros: IdentifyZeros,
    pub check_safe_integer: bool,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TruncationKind {
    None,
    Bool,
    Word32,
    Word64,
    OddballAndBigIntToNumber,
    BooleanAndNullAndBigIntToNumber,
    Any,
}

impl Truncation {
    /// Constructors.
    #[inline]
    pub unsafe fn none() -> Self { Self::new(TruncationKind::None, IdentifyZeros::IdentifyZeros, false) }

    #[inline]
    pub unsafe fn bool() -> Self { Self::new(TruncationKind::Bool, IdentifyZeros::IdentifyZeros, false) }

    #[inline]
    pub unsafe fn word32() -> Self { Self::new(TruncationKind::Word32, IdentifyZeros::IdentifyZeros, false) }

    #[inline]
    pub unsafe fn word32_with_safe_int_check() -> Self {
        Self::new(TruncationKind::Word32, IdentifyZeros::IdentifyZeros, true)
    }

    #[inline]
    pub unsafe fn word64() -> Self { Self::new(TruncationKind::Word64, IdentifyZeros::IdentifyZeros, false) }

    #[inline]
    pub unsafe fn boolean_and_null_and_bigint_to_number(identify_zeros: IdentifyZeros) -> Self {
        Self::new(TruncationKind::BooleanAndNullAndBigIntToNumber, identify_zeros, false)
    }

    #[inline]
    pub unsafe fn oddball_and_bigint_to_number(identify_zeros: IdentifyZeros) -> Self {
        Self::new(TruncationKind::OddballAndBigIntToNumber, identify_zeros, false)
    }

    #[inline]
    pub unsafe fn any(identify_zeros: IdentifyZeros, check_safe_integer: bool) -> Self {
        Self::new(TruncationKind::Any, identify_zeros, check_safe_integer)
    }

    #[inline]
    pub unsafe fn generalize(t1: Self, t2: Self) -> Self {
        Self::new(
            Self::generalize_truncation_kind(t1.kind(), t2.kind()),
            Self::generalize_identify_zeros(t1.identify_zeros(), t2.identify_zeros()),
            t1.check_safe_integer() || t2.check_safe_integer(),
        )
    }

    /// Queries.
    #[inline]
    pub unsafe fn is_unused(self) -> bool { matches!(self.kind, TruncationKind::None) }

    #[inline]
    pub unsafe fn is_used_as_bool(self) -> bool { Self::less_general(self.kind, TruncationKind::Bool) }

    #[inline]
    pub unsafe fn is_used_as_word32(self) -> bool { Self::less_general(self.kind, TruncationKind::Word32) }

    #[inline]
    // DCHECK(Is64());
    pub unsafe fn is_used_as_word64(self) -> bool { Self::less_general(self.kind, TruncationKind::Word64) }

    #[inline]
    pub unsafe fn truncates_boolean_and_null_and_bigint_to_number(self) -> bool {
        Self::less_general(self.kind, TruncationKind::BooleanAndNullAndBigIntToNumber)
    }

    #[inline]
    pub unsafe fn truncates_oddball_and_bigint_to_number(self) -> bool {
        Self::less_general(self.kind, TruncationKind::OddballAndBigIntToNumber)
    }

    #[inline]
    pub unsafe fn identifies_zero_and_minus_zero(self) -> bool {
        matches!(self.identify_zeros(), IdentifyZeros::IdentifyZeros)
    }

    /// Operators.
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.kind() == other.kind()
            && self.identify_zeros() == other.identify_zeros()
            && self.check_safe_integer() == other.check_safe_integer()
    }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn is_less_general_than(&self, other: Self) -> bool {
        Self::less_general(self.kind(), other.kind())
            && Self::less_general_identify_zeros(self.identify_zeros(), other.identify_zeros())
            && self.check_safe_integer() <= other.check_safe_integer()
    }

    #[inline]
    pub unsafe fn identify_zeros(self) -> IdentifyZeros { self.identify_zeros }

    #[inline]
    pub unsafe fn check_safe_integer(self) -> bool { self.check_safe_integer }

    #[inline]
    pub unsafe fn new(kind: TruncationKind, identify_zeros: IdentifyZeros, check_safe_integer: bool) -> Self {
        Self { kind, identify_zeros, check_safe_integer }
    }

    #[inline]
    pub unsafe fn kind(self) -> TruncationKind { self.kind }
}

#[inline]
pub unsafe fn hash_value(truncation: Truncation) -> usize {
    hash_combine_with_2_args_2(truncation.kind(), truncation.identify_zeros())
}

rt::forward!(Truncation as HashValueWithId: hash_value(truncation: Self) -> usize = hash_value);

#[inline]
pub unsafe fn print_truncation(os: Ptr<ostream>, truncation: Ptr<Truncation>) -> Ptr<ostream> {
    print_str(os, truncation.description())
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeCheckKind {
    None,
    SignedSmall,
    Signed32,
    Signed64,
    Unsigned64,
    AdditiveSafeInteger,
    Number,
    NumberOrBoolean,
    NumberOrOddball,
    HeapObject,
    BigInt,
    BigInt64,
    ArrayIndex,
}

#[inline]
pub unsafe fn print_type_check_kind(os: Ptr<ostream>, type_check: TypeCheckKind) -> Ptr<ostream> {
    match type_check {
        TypeCheckKind::None => print_str(os, c"None".p()),
        TypeCheckKind::SignedSmall => print_str(os, c"SignedSmall".p()),
        TypeCheckKind::Signed32 => print_str(os, c"Signed32".p()),
        TypeCheckKind::Signed64 => print_str(os, c"Signed64".p()),
        TypeCheckKind::Unsigned64 => print_str(os, c"Unsigned64".p()),
        TypeCheckKind::AdditiveSafeInteger => print_str(os, c"AdditiveSafeInteger".p()),
        TypeCheckKind::Number => print_str(os, c"Number".p()),
        TypeCheckKind::NumberOrBoolean => print_str(os, c"NumberOrBoolean".p()),
        TypeCheckKind::NumberOrOddball => print_str(os, c"NumberOrOddball".p()),
        TypeCheckKind::HeapObject => print_str(os, c"HeapObject".p()),
        TypeCheckKind::BigInt => print_str(os, c"BigInt".p()),
        TypeCheckKind::BigInt64 => print_str(os, c"BigInt64".p()),
        TypeCheckKind::ArrayIndex => print_str(os, c"ArrayIndex".p()),
    }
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
    pub representation: MachineRepresentation,
    pub truncation: Truncation,
    pub type_check: TypeCheckKind,
    pub feedback: FeedbackSource,
}

impl UseInfo {
    #[inline]
    pub unsafe fn new(
        representation: MachineRepresentation,
        truncation: Truncation,
        type_check: TypeCheckKind,
        feedback: FeedbackSource,
    ) -> Self {
        Self { representation, truncation, type_check, feedback }
    }

    #[inline]
    pub unsafe fn truncating_word32() -> Self {
        Self::new(MachineRepresentation::Word32, Truncation::word32(), TypeCheckKind::None, FeedbackSource::new())
    }

    #[inline]
    pub unsafe fn truncating_word64() -> Self {
        Self::new(MachineRepresentation::Word64, Truncation::word64(), TypeCheckKind::None, FeedbackSource::new())
    }

    #[inline]
    pub unsafe fn checked_bigint_truncating_word64(feedback: FeedbackSource) -> Self {
        rt::dcheck!(is64());
        // Note that Trunction::word64() can safely use kIdentifyZero, because
        // TypeCheckKind::kBigInt will make sure we deopt for anything other than
        // type BigInt anyway.
        Self::new(MachineRepresentation::Word64, Truncation::word64(), TypeCheckKind::BigInt, feedback)
    }

    #[inline]
    // DCHECK(Is64());
    pub unsafe fn checked_bigint64_as_word64(feedback: FeedbackSource) -> Self {
        Self::new(
            MachineRepresentation::Word64,
            Truncation::any(IdentifyZeros::DistinguishZeros, false),
            TypeCheckKind::BigInt64,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn word64(identify_zeros: IdentifyZeros) -> Self {
        Self::new(
            MachineRepresentation::Word64,
            Truncation::any(identify_zeros, false),
            TypeCheckKind::None,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn word() -> Self {
        Self::new(
            MachineType::PointerRepresentation(),
            Truncation::any(IdentifyZeros::DistinguishZeros, false),
            TypeCheckKind::None,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn bool() -> Self {
        Self::new(MachineRepresentation::Bit, Truncation::bool(), TypeCheckKind::None, FeedbackSource::new())
    }

    #[inline]
    pub unsafe fn float32() -> Self {
        Self::new(
            MachineRepresentation::Float32,
            Truncation::any(IdentifyZeros::DistinguishZeros, false),
            TypeCheckKind::None,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn float16_raw_bits() -> Self {
        Self::new(
            MachineRepresentation::Float16RawBits,
            Truncation::any(IdentifyZeros::DistinguishZeros, false),
            TypeCheckKind::None,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn float64() -> Self {
        Self::new(
            MachineRepresentation::Float64,
            Truncation::any(IdentifyZeros::DistinguishZeros, false),
            TypeCheckKind::None,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn truncating_float64(identify_zeros: IdentifyZeros) -> Self {
        Self::new(
            MachineRepresentation::Float64,
            Truncation::oddball_and_bigint_to_number(identify_zeros),
            TypeCheckKind::None,
            FeedbackSource::new(),
        )
    }

    #[inline]
    // DCHECK(Is64());
    pub unsafe fn checked_safe_int_truncating_word32(feedback: FeedbackSource) -> Self {
        Self::new(
            MachineRepresentation::Word32,
            Truncation::word32_with_safe_int_check(),
            TypeCheckKind::AdditiveSafeInteger,
            feedback,
        )
    }

    #[inline]
    // DCHECK(Is64());
    pub unsafe fn checked_safe_int_as_word64(feedback: FeedbackSource) -> Self {
        Self::new(
            MachineRepresentation::Word64,
            Truncation::any(IdentifyZeros::DistinguishZeros, true),
            TypeCheckKind::AdditiveSafeInteger,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn truncating_float64_or_undefined(identify_zeros: IdentifyZeros) -> Self {
        Self::new(
            MachineRepresentation::Float64,
            Truncation::boolean_and_null_and_bigint_to_number(identify_zeros),
            TypeCheckKind::None,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn any_tagged() -> Self {
        Self::new(
            MachineRepresentation::Tagged,
            Truncation::any(IdentifyZeros::DistinguishZeros, false),
            TypeCheckKind::None,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn tagged_signed() -> Self {
        Self::new(
            MachineRepresentation::TaggedSigned,
            Truncation::any(IdentifyZeros::DistinguishZeros, false),
            TypeCheckKind::None,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn tagged_pointer() -> Self {
        Self::new(
            MachineRepresentation::TaggedPointer,
            Truncation::any(IdentifyZeros::DistinguishZeros, false),
            TypeCheckKind::None,
            FeedbackSource::new(),
        )
    }

    /// Possibly deoptimizing conversions.
    #[inline]
    pub unsafe fn checked_tagged_as_array_index(feedback: FeedbackSource) -> Self {
        Self::new(
            MachineType::PointerRepresentation(),
            Truncation::any(IdentifyZeros::IdentifyZeros, false),
            TypeCheckKind::ArrayIndex,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn checked_heap_object_as_tagged_pointer(feedback: FeedbackSource) -> Self {
        Self::new(
            MachineRepresentation::TaggedPointer,
            Truncation::any(IdentifyZeros::DistinguishZeros, false),
            TypeCheckKind::HeapObject,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn checked_bigint_as_tagged_pointer(feedback: FeedbackSource) -> Self {
        Self::new(
            MachineRepresentation::TaggedPointer,
            Truncation::any(IdentifyZeros::DistinguishZeros, false),
            TypeCheckKind::BigInt,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn checked_signed_small_as_tagged_signed(
        feedback: FeedbackSource,
        identify_zeros: IdentifyZeros,
    ) -> Self {
        Self::new(
            MachineRepresentation::TaggedSigned,
            Truncation::any(identify_zeros, false),
            TypeCheckKind::SignedSmall,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn checked_signed_small_as_word32(identify_zeros: IdentifyZeros, feedback: FeedbackSource) -> Self {
        Self::new(
            MachineRepresentation::Word32,
            Truncation::any(identify_zeros, false),
            TypeCheckKind::SignedSmall,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn checked_signed32_as_word32(identify_zeros: IdentifyZeros, feedback: FeedbackSource) -> Self {
        Self::new(
            MachineRepresentation::Word32,
            Truncation::any(identify_zeros, false),
            TypeCheckKind::Signed32,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn checked_signed64_as_word64(identify_zeros: IdentifyZeros, feedback: FeedbackSource) -> Self {
        Self::new(
            MachineRepresentation::Word64,
            Truncation::any(identify_zeros, false),
            TypeCheckKind::Signed64,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn checked_unsigned64_as_word64(identify_zeros: IdentifyZeros, feedback: FeedbackSource) -> Self {
        Self::new(
            MachineRepresentation::Word64,
            Truncation::any(identify_zeros, false),
            TypeCheckKind::Unsigned64,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn checked_number_as_float64(identify_zeros: IdentifyZeros, feedback: FeedbackSource) -> Self {
        Self::new(
            MachineRepresentation::Float64,
            Truncation::any(identify_zeros, false),
            TypeCheckKind::Number,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn checked_number_as_word32(feedback: FeedbackSource) -> Self {
        Self::new(MachineRepresentation::Word32, Truncation::word32(), TypeCheckKind::Number, feedback)
    }

    #[inline]
    pub unsafe fn checked_number_or_boolean_as_float64(
        identify_zeros: IdentifyZeros,
        feedback: FeedbackSource,
    ) -> Self {
        Self::new(
            MachineRepresentation::Float64,
            Truncation::any(identify_zeros, false),
            TypeCheckKind::NumberOrBoolean,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn checked_number_or_oddball_as_float64(
        identify_zeros: IdentifyZeros,
        feedback: FeedbackSource,
    ) -> Self {
        Self::new(
            MachineRepresentation::Float64,
            Truncation::any(identify_zeros, false),
            TypeCheckKind::NumberOrOddball,
            feedback,
        )
    }

    #[inline]
    pub unsafe fn checked_number_or_oddball_as_word32(feedback: FeedbackSource) -> Self {
        Self::new(MachineRepresentation::Word32, Truncation::word32(), TypeCheckKind::NumberOrOddball, feedback)
    }

    /// Undetermined representation.
    #[inline]
    pub unsafe fn any() -> Self {
        Self::new(
            MachineRepresentation::None,
            Truncation::any(IdentifyZeros::DistinguishZeros, false),
            TypeCheckKind::None,
            FeedbackSource::new(),
        )
    }

    #[inline]
    pub unsafe fn any_truncating_to_bool() -> Self {
        Self::new(MachineRepresentation::None, Truncation::bool(), TypeCheckKind::None, FeedbackSource::new())
    }

    /// Value not used.
    #[inline]
    pub unsafe fn none() -> Self {
        Self::new(MachineRepresentation::None, Truncation::none(), TypeCheckKind::None, FeedbackSource::new())
    }

    #[inline]
    pub unsafe fn representation(&self) -> MachineRepresentation { self.representation }

    #[inline]
    pub unsafe fn truncation(&self) -> Truncation { self.truncation }

    #[inline]
    pub unsafe fn type_check(&self) -> TypeCheckKind { self.type_check }

    #[inline]
    pub unsafe fn minus_zero_check(&self) -> CheckForMinusZeroMode {
        if self.truncation().identifies_zero_and_minus_zero() {
            CheckForMinusZeroMode::DontCheckForMinusZero
        } else {
            CheckForMinusZeroMode::CheckForMinusZero
        }
    }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }
}

#[inline]
pub unsafe fn eq(lhs: Ptr<UseInfo>, rhs: Ptr<UseInfo>) -> bool {
    lhs.representation() == rhs.representation()
        && lhs.truncation().eq(rhs.truncation())
        && lhs.type_check() == rhs.type_check()
        && feedback_source::eq(*lhs.feedback(), *rhs.feedback())
}

rt::forward!(Ptr<UseInfo> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq);

#[inline]
pub unsafe fn hash_value_use_info(use_info: Ptr<UseInfo>) -> usize {
    hash_combine_with_4_args(
        use_info.representation(),
        use_info.truncation(),
        use_info.type_check(),
        use_info.feedback(),
    )
}

rt::forward!(Ptr<UseInfo> as HashValueWithValue: hash_value(use_info: Self) -> usize = hash_value_use_info);

#[inline]
pub unsafe fn print_use_info(os: Ptr<ostream>, use_info: Ptr<UseInfo>) -> Ptr<ostream> {
    print_feedback_source(
        print_str(
            print_type_check_kind(
                print_str(
                    print_truncation(
                        print_str(print_machine_representation(os, use_info.representation()), c", ".p()),
                        Ptr::to(&mut use_info.truncation()),
                    ),
                    c", ".p(),
                ),
                use_info.type_check(),
            ),
            c", ".p(),
        ),
        use_info.feedback(),
    )
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<UseInfo>>: op_shl(os: Self, use_info: Ptr<UseInfo>) -> Self = print_use_info);
