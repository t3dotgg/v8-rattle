// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/representation-change.cc, src/compiler/representation-change.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::{Is64, SmiValuesAre32Bits};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::{
    IsValueInRangeForNumericType_isize_f64, IsValueInRangeForNumericType_usize_f64,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{
    CanBeTaggedPointer, IsAnyTagged, MachineRepresentation, MachineType, machine_representation,
    op_shl_MachineRepresentation,
};
use crate::src::codegen::signature::SignatureBuilder_MachineSignature_MachineType;
use crate::src::common::globals::{kHoleNanInt64, kMaxAdditiveSafeIntegerFeedback, kMinAdditiveSafeIntegerFeedback};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, check_for_minus_zero_mode};
use crate::src::compiler::heap_refs::{BigIntRef, ObjectRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, truncate_kind};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{
    FloatMatcher, HeapObjectMatcher, ValueMatcher, ValueMatcher_Handle_HeapObject_25,
};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{
    OpEqualTo_f64, OpHash_f64, OpParameter, Operator, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5,
};
use crate::src::compiler::simplified_lowering_verifier::SimplifiedLoweringVerifier;
use crate::src::compiler::simplified_operator::{SimplifiedOperatorBuilder, check_tagged_input_mode};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{RangeType, Type};
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::{
    IdentifyZeros, Truncation, Truncation_TruncationKind, TypeCheckKind, UseInfo, kDistinguishZeros, kIdentifyZeros,
    truncation_truncation_kind, type_check_kind,
};
use crate::src::copies::base::logging::CmpNEImpl_TypeCheckKind_TypeCheckKind;
use crate::src::copies::lib::__math::traits::signbit_void_f64;
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::{DoubleToFloat16, DoubleToFloat32, DoubleToInt32, IsInt32Double};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::oddball::{False, True};
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::SetOncePointer;

impl Truncation {
    /// Debug utilities.
    pub unsafe fn description(this: *const Self) -> *const i8 {
        let on_1 = (*this).kind();
        match on_1 {
            truncation_truncation_kind::kNone => return c"no-value-use".as_ptr(),
            truncation_truncation_kind::kBool => return c"truncate-to-bool".as_ptr(),
            truncation_truncation_kind::kWord32 => return c"truncate-to-word32".as_ptr(),
            truncation_truncation_kind::kWord64 => return c"truncate-to-word64".as_ptr(),
            truncation_truncation_kind::kOddballAndBigIntToNumber
            | truncation_truncation_kind::kBooleanAndNullAndBigIntToNumber
            | truncation_truncation_kind::kAny => {
                if on_1 == truncation_truncation_kind::kOddballAndBigIntToNumber {
                    match (*this).identify_zeros() {
                        kIdentifyZeros => return c"truncate-oddball&bigint-to-number (identify zeros)".as_ptr(),
                        kDistinguishZeros => return c"truncate-oddball&bigint-to-number (distinguish zeros)".as_ptr(),
                        _ => {}
                    }
                }
                if matches!(
                    on_1,
                    truncation_truncation_kind::kOddballAndBigIntToNumber
                        | truncation_truncation_kind::kBooleanAndNullAndBigIntToNumber
                ) {
                    match (*this).identify_zeros() {
                        kIdentifyZeros => return c"truncate-boolean&null&bigint-to-number (identify zeros)".as_ptr(),
                        kDistinguishZeros => {
                            return c"truncate-boolean&null&bigint-to-number (distinguish zeros)".as_ptr();
                        }
                        _ => {}
                    }
                }
                match (*this).identify_zeros() {
                    kIdentifyZeros => return c"no-truncation (but identify zeros)".as_ptr(),
                    kDistinguishZeros => return c"no-truncation (but distinguish zeros)".as_ptr(),
                    _ => {}
                }
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // Partial order for truncations:
    //
    //               kAny <-------+
    //                 ^          |
    //                 |          |
    //  kOddballAndBigIntToNumber |
    //               ^            |
    //               /            |
    //        kWord64             |
    //             ^              |
    //             |              |
    //        kWord32           kBool
    //              ^            ^
    //              \            /
    //               \          /
    //                \        /
    //                 \      /
    //                  \    /
    //                  kNone
    //
    // TODO(jarin) We might consider making kBool < kOddballAndBigIntToNumber.

    pub unsafe fn Generalize_TruncationKind(
        rep1: Truncation_TruncationKind,
        rep2: Truncation_TruncationKind,
    ) -> Truncation_TruncationKind {
        if Self::LessGeneral(rep1, rep2) {
            return rep2;
        }
        if Self::LessGeneral(rep2, rep1) {
            return rep1;
        }
        // Handle the generalization of float64-representable values.
        if Self::LessGeneral(rep1, truncation_truncation_kind::kOddballAndBigIntToNumber)
            && Self::LessGeneral(rep2, truncation_truncation_kind::kOddballAndBigIntToNumber)
        {
            return truncation_truncation_kind::kOddballAndBigIntToNumber;
        }
        // Handle the generalization of any-representable values.
        if Self::LessGeneral(rep1, truncation_truncation_kind::kAny)
            && Self::LessGeneral(rep2, truncation_truncation_kind::kAny)
        {
            return truncation_truncation_kind::kAny;
        }
        // All other combinations are illegal.
        rt::fatal!(V8_Fatal, c"Tried to combine incompatible truncations")
    }

    pub unsafe fn GeneralizeIdentifyZeros(i1: IdentifyZeros, i2: IdentifyZeros) -> IdentifyZeros {
        if i1 == i2 { i1 } else { kDistinguishZeros }
    }

    pub unsafe fn LessGeneral(rep1: Truncation_TruncationKind, rep2: Truncation_TruncationKind) -> bool {
        match rep1 {
            truncation_truncation_kind::kNone => return true,
            truncation_truncation_kind::kBool => {
                return rep2 == truncation_truncation_kind::kBool || rep2 == truncation_truncation_kind::kAny;
            }
            truncation_truncation_kind::kWord32 => {
                return rep2 == truncation_truncation_kind::kWord32
                    || rep2 == truncation_truncation_kind::kWord64
                    || rep2 == truncation_truncation_kind::kOddballAndBigIntToNumber
                    || rep2 == truncation_truncation_kind::kBooleanAndNullAndBigIntToNumber
                    || rep2 == truncation_truncation_kind::kAny;
            }
            truncation_truncation_kind::kWord64 => {
                return rep2 == truncation_truncation_kind::kWord64
                    || rep2 == truncation_truncation_kind::kOddballAndBigIntToNumber
                    || rep2 == truncation_truncation_kind::kBooleanAndNullAndBigIntToNumber
                    || rep2 == truncation_truncation_kind::kAny;
            }
            truncation_truncation_kind::kOddballAndBigIntToNumber => {
                return rep2 == truncation_truncation_kind::kOddballAndBigIntToNumber
                    || rep2 == truncation_truncation_kind::kBooleanAndNullAndBigIntToNumber
                    || rep2 == truncation_truncation_kind::kAny;
            }
            truncation_truncation_kind::kBooleanAndNullAndBigIntToNumber => {
                return rep2 == truncation_truncation_kind::kBooleanAndNullAndBigIntToNumber
                    || rep2 == truncation_truncation_kind::kAny;
            }
            truncation_truncation_kind::kAny => return rep2 == truncation_truncation_kind::kAny,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LessGeneralIdentifyZeros(i1: IdentifyZeros, i2: IdentifyZeros) -> bool {
        i1 == i2 || i1 == kIdentifyZeros
    }
}

pub unsafe fn IsWord(rep: MachineRepresentation) -> bool {
    rep == machine_representation::kWord8
        || rep == machine_representation::kWord16
        || rep == machine_representation::kWord32
}

pub unsafe fn TypeCheckIsBigInt(type_check: TypeCheckKind) -> bool {
    type_check == type_check_kind::kBigInt || type_check == type_check_kind::kBigInt64
}

impl RepresentationChanger {
    pub unsafe fn ctor(
        this: *mut Self,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        verifier: *mut SimplifiedLoweringVerifier,
    ) {
        (*this).cache_ = TypeCache::Get();
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
        (*this).verifier_ = verifier;
        (*this).testing_type_errors_ = false;
        (*this).type_error_ = false;
        (*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_code_ = SetOncePointer::<Node, *mut Node>::internal_new_4c5be();
        (*this).ieee754_fp64_to_fp16_raw_bits_code_ = SetOncePointer::<Node, *mut Node>::internal_new_4c5be();
        (*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_operator_ =
            SetOncePointer::<Operator, *const Operator>::internal_new_1aefd();
        (*this).ieee754_fp64_to_fp16_raw_bits_operator_ =
            SetOncePointer::<Operator, *const Operator>::internal_new_1aefd();
    }

    /// Changes representation from {output_type} to {use_rep}. The {truncation}
    /// parameter is only used for checking - if the changer cannot figure
    /// out signedness for the word32->float64 conversion, then we check that the
    /// uses truncate to word32 (so they do not care about signedness).
    /// Changes representation from {output_rep} to {use_rep}. The {truncation}
    /// parameter is only used for checking - if the changer cannot figure
    /// out signedness for the word32->float64 conversion, then we check that the
    /// uses truncate to word32 (so they do not care about signedness).
    pub unsafe fn GetRepresentationFor(
        this: *mut Self,
        mut node: *mut Node,
        mut output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        // We are currently not inserting conversions in machine graphs.
        // We might add that, though.
        if output_rep == machine_representation::kNone && !output_type.IsNone() {
            // The output representation should be set if the type is inhabited (i.e.,
            // if the value is possible).
            return Self::TypeError(this, node, output_rep, output_type, UseInfo::representation(&raw const use_info));
        }
        if Type::Is(&raw const output_type, Type::BigInt())
            && output_rep == machine_representation::kWord64
            && !TypeCheckIsBigInt(UseInfo::type_check(&raw const use_info))
        {
            // Rematerialize any truncated BigInt if user is not expecting a BigInt.
            if Type::Is(&raw const output_type, Type::UnsignedBigInt64()) {
                node = Self::InsertConversion(
                    this,
                    node,
                    SimplifiedOperatorBuilder::ChangeUint64ToBigInt(Self::simplified(this)),
                    use_node,
                );
            } else {
                node = Self::InsertConversion(
                    this,
                    node,
                    SimplifiedOperatorBuilder::ChangeInt64ToBigInt(Self::simplified(this)),
                    use_node,
                );
            }
            output_rep = machine_representation::kTaggedPointer;
        } else if output_rep == machine_representation::kFloat16RawBits {
            // Float16Array elements are loaded as raw bits in a word16 then converted
            // to float64, since architectures have spotty support for fp16.
            if MachineOperatorBuilder::ChangeFloat16RawBitsToFloat64(Self::machine(this)).IsSupported() {
                node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    MachineOperatorBuilder::ChangeFloat16RawBitsToFloat64(Self::machine(this)).op(),
                    node,
                );
            } else {
                node = Self::InsertChangeFloat16RawBitsToFloat64Fallback(this, node);
            }
            output_rep = machine_representation::kFloat64;
        }
        // Handle the no-op shortcuts when no checking is necessary.
        // TODO(nicohartmann@, chromium:1077804): Ignoring {use_info.type_check()}
        // in case the representation already matches is not correct. For now,
        // this behavior is disabled only for TypeCheckKind::kBigInt, but should
        // be fixed for all other type checks.
        if UseInfo::type_check(&raw const use_info) == type_check_kind::kNone
            || (output_rep != machine_representation::kWord32
                && (UseInfo::type_check(&raw const use_info) != type_check_kind::kAdditiveSafeInteger
                    && UseInfo::type_check(&raw const use_info) != type_check_kind::kUnsigned64
                    && !TypeCheckIsBigInt(UseInfo::type_check(&raw const use_info))))
        {
            if UseInfo::representation(&raw const use_info) == output_rep {
                // Representations are the same. That's a no-op.
                return node;
            }
            if IsWord(UseInfo::representation(&raw const use_info)) && IsWord(output_rep) {
                // Both are words less than or equal to 32-bits.
                // Since loads of integers from memory implicitly sign or zero extend the
                // value to the full machine word size and stores implicitly truncate,
                // no representation change is necessary.
                return node;
            }
        }
        match UseInfo::representation(&raw const use_info) {
            machine_representation::kTaggedSigned => {
                return Self::GetTaggedSignedRepresentationFor(this, node, output_rep, output_type, use_node, use_info);
            }
            machine_representation::kTaggedPointer => {
                return Self::GetTaggedPointerRepresentationFor(this, node, output_rep, output_type, use_node, use_info);
            }
            machine_representation::kTagged => {
                return Self::GetTaggedRepresentationFor(
                    this,
                    node,
                    output_rep,
                    output_type,
                    UseInfo::truncation(&raw const use_info),
                );
            }
            machine_representation::kFloat16RawBits => {
                return Self::GetFloat16RawBitsRepresentationFor(
                    this,
                    node,
                    output_rep,
                    output_type,
                    use_node,
                    use_info,
                );
            }
            machine_representation::kFloat32 => {
                return Self::GetFloat32RepresentationFor(
                    this,
                    node,
                    output_rep,
                    output_type,
                    UseInfo::truncation(&raw const use_info),
                );
            }
            machine_representation::kFloat64 => {
                return Self::GetFloat64RepresentationFor(this, node, output_rep, output_type, use_node, use_info);
            }
            machine_representation::kBit => return Self::GetBitRepresentationFor(this, node, output_rep, output_type),
            machine_representation::kWord8 | machine_representation::kWord16 | machine_representation::kWord32 => {
                return Self::GetWord32RepresentationFor(this, node, output_rep, output_type, use_node, use_info);
            }
            machine_representation::kWord64 => {
                return Self::GetWord64RepresentationFor(this, node, output_rep, output_type, use_node, use_info);
            }
            machine_representation::kSimd128 | machine_representation::kSimd256 | machine_representation::kNone => {
                return node;
            }
            machine_representation::kFloat16
            | machine_representation::kCompressed
            | machine_representation::kCompressedPointer
            | machine_representation::kSandboxedPointer
            | machine_representation::kProtectedPointer
            | machine_representation::kTrustedPointer
            | machine_representation::kMapWord => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetTaggedSignedRepresentationFor(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcode::kNumberConstant => {
                if Type::Is(&raw const output_type, Type::SignedSmall()) {
                    return node;
                }
            }
            _ => {}
        }
        // Select the correct X -> Tagged operator.
        let op: *const Operator = if Type::Is(&raw const output_type, Type::None_()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::DeadValue(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    machine_representation::kTaggedSigned,
                    1,
                ),
                node,
            );
        } else if IsWord(output_rep) {
            if Type::Is(&raw const output_type, Type::Signed31()) {
                SimplifiedOperatorBuilder::ChangeInt31ToTaggedSigned(Self::simplified(this))
            } else if Type::Is(&raw const output_type, Type::Signed32()) {
                if SmiValuesAre32Bits() {
                    SimplifiedOperatorBuilder::ChangeInt32ToTagged(Self::simplified(this))
                } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall {
                    SimplifiedOperatorBuilder::CheckedInt32ToTaggedSigned(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else {
                    return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedSigned);
                }
            } else if Type::Is(&raw const output_type, Type::Unsigned32())
                && UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall
            {
                SimplifiedOperatorBuilder::CheckedUint32ToTaggedSigned(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                )
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedSigned);
            }
        } else if output_rep == machine_representation::kWord64 {
            if Type::Is(&raw const output_type, Type::Signed31()) {
                // int64 -> int32 -> tagged signed
                node = Self::InsertTruncateInt64ToInt32(this, node);
                SimplifiedOperatorBuilder::ChangeInt31ToTaggedSigned(Self::simplified(this))
            } else if Type::Is(&raw const output_type, Type::Signed32()) && SmiValuesAre32Bits() {
                // int64 -> int32 -> tagged signed
                node = Self::InsertTruncateInt64ToInt32(this, node);
                SimplifiedOperatorBuilder::ChangeInt32ToTagged(Self::simplified(this))
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall {
                if Type::Is(&raw const output_type, (*(*this).cache_).kPositiveSafeInteger) {
                    SimplifiedOperatorBuilder::CheckedUint64ToTaggedSigned(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else if Type::Is(&raw const output_type, (*(*this).cache_).kSafeInteger) {
                    SimplifiedOperatorBuilder::CheckedInt64ToTaggedSigned(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else {
                    return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedSigned);
                }
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedSigned);
            }
        } else if output_rep == machine_representation::kFloat64 {
            if Type::Is(&raw const output_type, Type::Signed31()) {
                // float64 -> int32 -> tagged signed
                node = Self::InsertChangeFloat64ToInt32(this, node);
                SimplifiedOperatorBuilder::ChangeInt31ToTaggedSigned(Self::simplified(this))
            } else if Type::Is(&raw const output_type, Type::Signed32()) {
                // float64 -> int32 -> tagged signed
                node = Self::InsertChangeFloat64ToInt32(this, node);
                if SmiValuesAre32Bits() {
                    SimplifiedOperatorBuilder::ChangeInt32ToTagged(Self::simplified(this))
                } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall {
                    SimplifiedOperatorBuilder::CheckedInt32ToTaggedSigned(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else {
                    return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedSigned);
                }
            } else if Type::Is(&raw const output_type, Type::Unsigned32())
                && UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall
            {
                // float64 -> uint32 -> tagged signed
                node = Self::InsertChangeFloat64ToUint32(this, node);
                SimplifiedOperatorBuilder::CheckedUint32ToTaggedSigned(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                )
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall {
                node = Self::InsertCheckedFloat64ToInt32(
                    this,
                    node,
                    if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                        check_for_minus_zero_mode::kCheckForMinusZero
                    } else {
                        check_for_minus_zero_mode::kDontCheckForMinusZero
                    },
                    UseInfo::feedback(&raw const use_info),
                    use_node,
                );
                if SmiValuesAre32Bits() {
                    SimplifiedOperatorBuilder::ChangeInt32ToTagged(Self::simplified(this))
                } else {
                    SimplifiedOperatorBuilder::CheckedInt32ToTaggedSigned(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedSigned);
            }
        } else if output_rep == machine_representation::kFloat32 {
            if UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall {
                node = Self::InsertChangeFloat32ToFloat64(this, node);
                node = Self::InsertCheckedFloat64ToInt32(
                    this,
                    node,
                    if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                        check_for_minus_zero_mode::kCheckForMinusZero
                    } else {
                        check_for_minus_zero_mode::kDontCheckForMinusZero
                    },
                    UseInfo::feedback(&raw const use_info),
                    use_node,
                );
                if SmiValuesAre32Bits() {
                    SimplifiedOperatorBuilder::ChangeInt32ToTagged(Self::simplified(this))
                } else {
                    SimplifiedOperatorBuilder::CheckedInt32ToTaggedSigned(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedSigned);
            }
        } else if CanBeTaggedPointer(output_rep) {
            if UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall {
                SimplifiedOperatorBuilder::CheckedTaggedToTaggedSigned(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                )
            } else if Type::Is(&raw const output_type, Type::SignedSmall()) {
                SimplifiedOperatorBuilder::ChangeTaggedToTaggedSigned(Self::simplified(this))
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedSigned);
            }
        } else if output_rep == machine_representation::kBit {
            if UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall {
                // TODO(turbofan): Consider adding a Bailout operator that just deopts.
                // Also use that for MachineRepresentation::kPointer case above.
                node = Self::InsertChangeBitToTagged(this, node);
                SimplifiedOperatorBuilder::CheckedTaggedToTaggedSigned(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                )
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedSigned);
            }
        } else {
            return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedSigned);
        };
        Self::InsertConversion(this, node, op, use_node)
    }

    pub unsafe fn GetTaggedPointerRepresentationFor(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcode::kHeapConstant => 'switch: {
                if TypeCheckIsBigInt(UseInfo::type_check(&raw const use_info)) {
                    break 'switch;
                }
                // No change necessary.
                return node;
            }
            IrOpcode::kInt32Constant | IrOpcode::kFloat64Constant | IrOpcode::kFloat32Constant => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        // Select the correct X -> TaggedPointer operator.
        if Type::Is(&raw const output_type, Type::None_()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::DeadValue(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    machine_representation::kTaggedPointer,
                    1,
                ),
                node,
            );
        }
        if TypeCheckIsBigInt(UseInfo::type_check(&raw const use_info))
            && !Type::Is(&raw const output_type, Type::BigInt())
        {
            // BigInt checks can only be performed on tagged representations. Note that
            // a corresponding check is inserted down below.
            if !CanBeTaggedPointer(output_rep) {
                let unreachable = Self::InsertUnconditionalDeopt(
                    this,
                    use_node,
                    deoptimize_reason::kNotABigInt,
                    &FeedbackSource::new(),
                );
                return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    CommonOperatorBuilder::DeadValue(
                        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                        machine_representation::kTaggedPointer,
                        1,
                    ),
                    unreachable,
                );
            }
        }
        let mut op: *const Operator;
        if output_rep == machine_representation::kBit {
            if Type::Is(&raw const output_type, Type::Boolean()) {
                op = SimplifiedOperatorBuilder::ChangeBitToTagged(Self::simplified(this));
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTagged);
            }
        } else if IsWord(output_rep) {
            if Type::Is(&raw const output_type, Type::Unsigned32()) {
                // uint32 -> float64 -> tagged
                node = Self::InsertChangeUint32ToFloat64(this, node);
            } else if Type::Is(&raw const output_type, Type::Signed32()) {
                // int32 -> float64 -> tagged
                node = Self::InsertChangeInt32ToFloat64(this, node);
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedPointer);
            }
            op = SimplifiedOperatorBuilder::ChangeFloat64ToTaggedPointer(Self::simplified(this));
        } else if output_rep == machine_representation::kWord64 {
            if Type::Is(&raw const output_type, (*(*this).cache_).kSafeInteger) {
                // int64 -> float64 -> tagged pointer
                op = MachineOperatorBuilder::ChangeInt64ToFloat64(Self::machine(this));
                node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    op,
                    node,
                );
                op = SimplifiedOperatorBuilder::ChangeFloat64ToTaggedPointer(Self::simplified(this));
            } else if Type::Is(&raw const output_type, Type::SignedBigInt64())
                && UseInfo::type_check(&raw const use_info) == type_check_kind::kBigInt
            {
                // Non-kBigInt uses of kWord64 BigInts are already rematerialized in
                // GetRepresentationFor.
                op = SimplifiedOperatorBuilder::ChangeInt64ToBigInt(Self::simplified(this));
            } else if Type::Is(&raw const output_type, Type::UnsignedBigInt64())
                && UseInfo::type_check(&raw const use_info) == type_check_kind::kBigInt
            {
                op = SimplifiedOperatorBuilder::ChangeUint64ToBigInt(Self::simplified(this));
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedPointer);
            }
        } else if output_rep == machine_representation::kFloat32 {
            if Type::Is(&raw const output_type, Type::Number()) {
                // float32 -> float64 -> tagged
                node = Self::InsertChangeFloat32ToFloat64(this, node);
                op = SimplifiedOperatorBuilder::ChangeFloat64ToTaggedPointer(Self::simplified(this));
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedPointer);
            }
        } else if output_rep == machine_representation::kFloat64 {
            if Type::Is(&raw const output_type, Type::Number()) {
                // float64 -> tagged
                op = SimplifiedOperatorBuilder::ChangeFloat64ToTaggedPointer(Self::simplified(this));
            } else if Type::Is(&raw const output_type, Type::NumberOrUndefined()) {
                // ChangeFloat64OrUndefinedToTagged always produces a HeapNumber or
                // Undefined, never a Smi.
                op = SimplifiedOperatorBuilder::ChangeFloat64OrUndefinedToTagged(
                    Self::simplified(this),
                    if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                        check_for_minus_zero_mode::kCheckForMinusZero
                    } else {
                        check_for_minus_zero_mode::kDontCheckForMinusZero
                    },
                );
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedPointer);
            }
        } else if IsAnyTagged(output_rep) {
            if UseInfo::type_check(&raw const use_info) == type_check_kind::kBigInt {
                if Type::Is(&raw const output_type, Type::BigInt()) {
                    return node;
                }
                op = SimplifiedOperatorBuilder::CheckBigInt(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                );
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kBigInt64 {
                if Type::Is(&raw const output_type, Type::SignedBigInt64()) {
                    return node;
                }
                if !Type::Is(&raw const output_type, Type::BigInt()) {
                    node = Self::InsertConversion(
                        this,
                        node,
                        SimplifiedOperatorBuilder::CheckBigInt(
                            Self::simplified(this),
                            UseInfo::feedback(&raw const use_info),
                        ),
                        use_node,
                    );
                }
                op = SimplifiedOperatorBuilder::CheckedBigIntToBigInt64(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                );
            } else if output_rep == machine_representation::kTaggedPointer
                || !Type::Maybe(&raw const output_type, Type::SignedSmall())
            {
                return node;
            } else if UseInfo::type_check(&raw const use_info) != type_check_kind::kNone {
                op = SimplifiedOperatorBuilder::CheckedTaggedToTaggedPointer(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                );
            } else {
                // Known-Smi inputs are folded to HeapNumber allocation by
                // SimplifiedOptimizationReducer::ReduceConvert.
                op = SimplifiedOperatorBuilder::ChangeTaggedToTaggedPointer(Self::simplified(this));
            }
        } else {
            return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTaggedPointer);
        }
        Self::InsertConversion(this, node, op, use_node)
    }

    pub unsafe fn GetTaggedRepresentationFor(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        truncation: Truncation,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcode::kNumberConstant | IrOpcode::kHeapConstant => {
                // No change necessary.
                return node;
            }
            IrOpcode::kInt32Constant | IrOpcode::kFloat64Constant | IrOpcode::kFloat32Constant => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        if output_rep == machine_representation::kTaggedSigned
            || output_rep == machine_representation::kTaggedPointer
            || output_rep == machine_representation::kMapWord
        {
            // this is a no-op.
            return node;
        }
        // Select the correct X -> Tagged operator.
        let op: *const Operator = if Type::Is(&raw const output_type, Type::None_()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::DeadValue(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    machine_representation::kTagged,
                    1,
                ),
                node,
            );
        } else if output_rep == machine_representation::kBit {
            if Type::Is(&raw const output_type, Type::Boolean()) {
                SimplifiedOperatorBuilder::ChangeBitToTagged(Self::simplified(this))
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTagged);
            }
        } else if IsWord(output_rep) {
            if Type::Is(&raw const output_type, Type::Signed31()) {
                SimplifiedOperatorBuilder::ChangeInt31ToTaggedSigned(Self::simplified(this))
            } else if Type::Is(&raw const output_type, Type::Signed32())
                || (Type::Is(&raw const output_type, Type::Signed32OrMinusZero())
                    && truncation.IdentifiesZeroAndMinusZero())
            {
                SimplifiedOperatorBuilder::ChangeInt32ToTagged(Self::simplified(this))
            } else if Type::Is(&raw const output_type, Type::Unsigned32())
                || (Type::Is(&raw const output_type, Type::Unsigned32OrMinusZero())
                    && truncation.IdentifiesZeroAndMinusZero())
                || truncation.IsUsedAsWord32()
            {
                // Either the output is uint32 or the uses only care about the
                // low 32 bits (so we can pick uint32 safely).
                SimplifiedOperatorBuilder::ChangeUint32ToTagged(Self::simplified(this))
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTagged);
            }
        } else if output_rep == machine_representation::kWord64 {
            if Type::Is(&raw const output_type, Type::Signed31()) {
                // int64 -> int32 -> tagged signed
                node = Self::InsertTruncateInt64ToInt32(this, node);
                SimplifiedOperatorBuilder::ChangeInt31ToTaggedSigned(Self::simplified(this))
            } else if Type::Is(&raw const output_type, Type::Signed32()) {
                // int64 -> int32 -> tagged
                node = Self::InsertTruncateInt64ToInt32(this, node);
                SimplifiedOperatorBuilder::ChangeInt32ToTagged(Self::simplified(this))
            } else if Type::Is(&raw const output_type, Type::Unsigned32()) {
                // int64 -> uint32 -> tagged
                node = Self::InsertTruncateInt64ToInt32(this, node);
                SimplifiedOperatorBuilder::ChangeUint32ToTagged(Self::simplified(this))
            } else if Type::Is(&raw const output_type, (*(*this).cache_).kPositiveSafeInteger) {
                // uint64 -> tagged
                SimplifiedOperatorBuilder::ChangeUint64ToTagged(Self::simplified(this))
            } else if Type::Is(&raw const output_type, (*(*this).cache_).kSafeInteger) {
                // int64 -> tagged
                SimplifiedOperatorBuilder::ChangeInt64ToTagged(Self::simplified(this))
            } else if Type::Is(&raw const output_type, Type::SignedBigInt64()) {
                // int64 -> BigInt
                SimplifiedOperatorBuilder::ChangeInt64ToBigInt(Self::simplified(this))
            } else if Type::Is(&raw const output_type, Type::UnsignedBigInt64()) {
                // uint64 -> BigInt
                SimplifiedOperatorBuilder::ChangeUint64ToBigInt(Self::simplified(this))
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTagged);
            }
        } else if output_rep == machine_representation::kFloat32 {
            // float32 -> float64 -> tagged
            node = Self::InsertChangeFloat32ToFloat64(this, node);
            SimplifiedOperatorBuilder::ChangeFloat64ToTagged(
                Self::simplified(this),
                if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                    check_for_minus_zero_mode::kCheckForMinusZero
                } else {
                    check_for_minus_zero_mode::kDontCheckForMinusZero
                },
            )
        } else if output_rep == machine_representation::kFloat64 {
            if Type::Is(&raw const output_type, Type::Signed31()) {
                // float64 -> int32 -> tagged
                node = Self::InsertChangeFloat64ToInt32(this, node);
                SimplifiedOperatorBuilder::ChangeInt31ToTaggedSigned(Self::simplified(this))
            } else if Type::Is(&raw const output_type, Type::Signed32()) {
                // float64 -> int32 -> tagged
                node = Self::InsertChangeFloat64ToInt32(this, node);
                SimplifiedOperatorBuilder::ChangeInt32ToTagged(Self::simplified(this))
            } else if Type::Is(&raw const output_type, Type::Unsigned32()) {
                // float64 -> uint32 -> tagged
                node = Self::InsertChangeFloat64ToUint32(this, node);
                SimplifiedOperatorBuilder::ChangeUint32ToTagged(Self::simplified(this))
            } else if Type::Is(&raw const output_type, Type::Number())
                || (Type::Is(&raw const output_type, Type::NumberOrOddball())
                    && truncation.TruncatesOddballAndBigIntToNumber())
            {
                SimplifiedOperatorBuilder::ChangeFloat64ToTagged(
                    Self::simplified(this),
                    if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                        check_for_minus_zero_mode::kCheckForMinusZero
                    } else {
                        check_for_minus_zero_mode::kDontCheckForMinusZero
                    },
                )
            } else if Type::Is(&raw const output_type, Type::NumberOrUndefined()) {
                SimplifiedOperatorBuilder::ChangeFloat64OrUndefinedToTagged(
                    Self::simplified(this),
                    if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                        check_for_minus_zero_mode::kCheckForMinusZero
                    } else {
                        check_for_minus_zero_mode::kDontCheckForMinusZero
                    },
                )
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTagged);
            }
        } else {
            return Self::TypeError(this, node, output_rep, output_type, machine_representation::kTagged);
        };
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            op,
            node,
        )
    }

    pub unsafe fn GetFloat16RawBitsRepresentationFor(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        if output_rep != machine_representation::kFloat64 {
            node = Self::GetFloat64RepresentationFor(this, node, output_rep, output_type, use_node, use_info);
        }
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcode::kFloat64Constant => {
                return MachineGraph::Uint32Constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    DoubleToFloat16(Float64::get_scalar(OpParameter::<
                        Float64,
                        compiler_OpEqualTo_686cf<Float64>,
                        compiler_OpHash_b52b5<Float64>,
                    >(Node::op(node)))) as u32,
                );
            }
            IrOpcode::kNumberConstant | IrOpcode::kInt32Constant | IrOpcode::kFloat32Constant => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        // This is an impossible value; it should not be used at runtime.
        if Type::Is(&raw const output_type, Type::None_()) {
            return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::DeadValue(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    machine_representation::kFloat16RawBits,
                    1,
                ),
                node,
            );
        }
        // Insert a float64 -> float16 node.
        if MachineOperatorBuilder::TruncateFloat64ToFloat16RawBits(Self::machine(this)).IsSupported() {
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::TruncateFloat64ToFloat16RawBits(Self::machine(this)).op(),
                node,
            )
        } else {
            Self::InsertTruncateFloat64ToFloat16RawBitsFallback(this, node)
        }
    }

    pub unsafe fn GetFloat32RepresentationFor(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        truncation: Truncation,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcode::kNumberConstant => {
                return MachineGraph::Float32Constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    DoubleToFloat32(*OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(Node::op(node))),
                );
            }
            IrOpcode::kInt32Constant | IrOpcode::kFloat64Constant | IrOpcode::kFloat32Constant => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        // Select the correct X -> Float32 operator.
        let mut op: *const Operator = std::ptr::null::<Operator>();
        if Type::Is(&raw const output_type, Type::None_()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::DeadValue(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    machine_representation::kFloat32,
                    1,
                ),
                node,
            );
        } else if IsWord(output_rep) {
            if Type::Is(&raw const output_type, Type::Signed32()) {
                // int32 -> float64 -> float32
                op = MachineOperatorBuilder::ChangeInt32ToFloat64(Self::machine(this));
                node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    op,
                    node,
                );
                op = MachineOperatorBuilder::TruncateFloat64ToFloat32(Self::machine(this));
            } else if Type::Is(&raw const output_type, Type::Unsigned32()) || truncation.IsUsedAsWord32() {
                // Either the output is uint32 or the uses only care about the
                // low 32 bits (so we can pick uint32 safely).

                // uint32 -> float64 -> float32
                op = MachineOperatorBuilder::ChangeUint32ToFloat64(Self::machine(this));
                node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    op,
                    node,
                );
                op = MachineOperatorBuilder::TruncateFloat64ToFloat32(Self::machine(this));
            }
        } else if IsAnyTagged(output_rep) {
            if Type::Is(&raw const output_type, Type::NumberOrOddball()) {
                // tagged -> float64 -> float32
                if Type::Is(&raw const output_type, Type::Number()) {
                    op = SimplifiedOperatorBuilder::ChangeTaggedToFloat64(Self::simplified(this));
                } else {
                    op = SimplifiedOperatorBuilder::TruncateTaggedToFloat64(Self::simplified(this));
                }
                node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    op,
                    node,
                );
                op = MachineOperatorBuilder::TruncateFloat64ToFloat32(Self::machine(this));
            }
        } else if output_rep == machine_representation::kFloat64 {
            op = MachineOperatorBuilder::TruncateFloat64ToFloat32(Self::machine(this));
        } else if output_rep == machine_representation::kWord64 {
            if Type::Is(&raw const output_type, (*(*this).cache_).kSafeInteger) {
                // int64 -> float64 -> float32
                op = MachineOperatorBuilder::ChangeInt64ToFloat64(Self::machine(this));
                node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    op,
                    node,
                );
                op = MachineOperatorBuilder::TruncateFloat64ToFloat32(Self::machine(this));
            }
        }
        if op.is_null() {
            return Self::TypeError(this, node, output_rep, output_type, machine_representation::kFloat32);
        }
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            op,
            node,
        )
    }

    pub unsafe fn GetFloat64RepresentationFor(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        let m = FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(node);
        if ValueMatcher::<f64, 23>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            // BigInts are not used as number constants.
            match UseInfo::type_check(&raw const use_info) {
                type_check_kind::kNone
                | type_check_kind::kNumber
                | type_check_kind::kNumberOrBoolean
                | type_check_kind::kNumberOrOddball => {
                    return MachineGraph::Float64Constant(
                        Self::jsgraph(this) as *mut MachineGraph,
                        *ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(&raw const m.base),
                    );
                }
                type_check_kind::kBigInt
                | type_check_kind::kBigInt64
                | type_check_kind::kHeapObject
                | type_check_kind::kSigned32
                | type_check_kind::kSigned64
                | type_check_kind::kUnsigned64
                | type_check_kind::kSignedSmall
                | type_check_kind::kArrayIndex
                | type_check_kind::kAdditiveSafeInteger => {}
                _ => {}
            }
        }
        let hm = HeapObjectMatcher::new(node);
        if HeapObjectMatcher::Is(
            &raw const hm,
            &Handle::<HeapObject>::new_T_172::<TheHole>(FactoryBase::<Factory>::internal_the_hole_value_53af7(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
        ) {
            return MachineGraph::Float64Constant_Float64(
                Self::jsgraph(this) as *mut MachineGraph,
                Float64::FromBits(kHoleNanInt64),
            );
        }
        // Select the correct X -> Float64 operator.
        let mut op: *const Operator = std::ptr::null::<Operator>();
        if Type::Is(&raw const output_type, Type::None_()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::DeadValue(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    machine_representation::kFloat64,
                    1,
                ),
                node,
            );
        } else if IsWord(output_rep) {
            if Type::Is(&raw const output_type, Type::Signed32())
                || (Type::Is(&raw const output_type, Type::Signed32OrMinusZero())
                    && UseInfo::truncation(&raw const use_info).IdentifiesZeroAndMinusZero())
            {
                op = MachineOperatorBuilder::ChangeInt32ToFloat64(Self::machine(this));
            } else if Type::Is(&raw const output_type, Type::Unsigned32())
                || (Type::Is(&raw const output_type, Type::Unsigned32OrMinusZero())
                    && UseInfo::truncation(&raw const use_info).IdentifiesZeroAndMinusZero())
                || UseInfo::truncation(&raw const use_info).IsUsedAsWord32()
            {
                // Either the output is uint32 or the uses only care about the
                // low 32 bits (so we can pick uint32 safely).
                op = MachineOperatorBuilder::ChangeUint32ToFloat64(Self::machine(this));
            }
        } else if output_rep == machine_representation::kBit {
            rt::check!(Type::Is(&raw const output_type, Type::Boolean()), V8_Fatal, c"output_type.Is(Type::Boolean())");
            if UseInfo::truncation(&raw const use_info).TruncatesOddballAndBigIntToNumber()
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kNumberOrBoolean
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kNumberOrOddball
            {
                op = MachineOperatorBuilder::ChangeUint32ToFloat64(Self::machine(this));
            } else {
                let _cmp = CmpNEImpl_TypeCheckKind_TypeCheckKind(
                    UseInfo::type_check(&raw const use_info),
                    type_check_kind::kNone,
                );
                rt::check!(_cmp, V8_Fatal, c"use_info.type_check() != TypeCheckKind::kNone");
                let unreachable = Self::InsertUnconditionalDeopt(
                    this,
                    use_node,
                    deoptimize_reason::kNotAHeapNumber,
                    &FeedbackSource::new(),
                );
                return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    CommonOperatorBuilder::DeadValue(
                        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                        machine_representation::kFloat64,
                        1,
                    ),
                    unreachable,
                );
            }
        } else if IsAnyTagged(output_rep) {
            if Type::Is(&raw const output_type, Type::Undefined()) {
                if UseInfo::type_check(&raw const use_info) == type_check_kind::kNumberOrOddball
                    || (UseInfo::type_check(&raw const use_info) == type_check_kind::kNone
                        && UseInfo::truncation(&raw const use_info).TruncatesOddballAndBigIntToNumber())
                {
                    return MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, f64::NAN);
                } else if UseInfo::truncation(&raw const use_info).TruncatesBooleanAndNullAndBigIntToNumber() {
                    return MachineGraph::Float64Constant_Float64(
                        Self::jsgraph(this) as *mut MachineGraph,
                        Float64::undefined_nan(),
                    );
                } else {
                    let unreachable = Self::InsertUnconditionalDeopt(
                        this,
                        use_node,
                        if UseInfo::type_check(&raw const use_info) == type_check_kind::kNumber {
                            deoptimize_reason::kNotANumber
                        } else {
                            deoptimize_reason::kNotANumberOrBoolean
                        },
                        &FeedbackSource::new(),
                    );
                    return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                        CommonOperatorBuilder::DeadValue(
                            MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                            machine_representation::kFloat64,
                            1,
                        ),
                        unreachable,
                    );
                }
            } else if output_rep == machine_representation::kTaggedSigned {
                node = Self::InsertChangeTaggedSignedToInt32(this, node);
                op = MachineOperatorBuilder::ChangeInt32ToFloat64(Self::machine(this));
            } else if Type::Is(&raw const output_type, Type::Number()) {
                op = SimplifiedOperatorBuilder::ChangeTaggedToFloat64(Self::simplified(this));
            } else if Type::Is(&raw const output_type, Type::NumberOrOddball())
                && UseInfo::truncation(&raw const use_info).TruncatesOddballAndBigIntToNumber()
            {
                // JavaScript 'null' is an Oddball that results in +0 when truncated to
                // Number. In a context like -0 == null, which must evaluate to false,
                // this truncation must not happen. For this reason we restrict this
                // case to when either the user explicitly requested a float (and thus
                // wants +0 if null is the input) or we know from the types that the
                // input can only be Number | Hole. The latter is necessary to handle
                // the operator CheckFloat64Hole. We did not put in the type (Number |
                // Oddball \ Null) to discover more bugs related to this conversion via
                // crashes.
                op = SimplifiedOperatorBuilder::TruncateTaggedToFloat64(Self::simplified(this));
            } else if Type::Is(&raw const output_type, Type::NumberOrUndefined())
                && UseInfo::truncation(&raw const use_info).TruncatesBooleanAndNullAndBigIntToNumber()
            {
                op = SimplifiedOperatorBuilder::TruncateTaggedToFloat64PreserveUndefined(Self::simplified(this));
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kNumber
                || (UseInfo::type_check(&raw const use_info) == type_check_kind::kNumberOrOddball
                    && !Type::Maybe(&raw const output_type, Type::BooleanOrNullOrNumber()))
            {
                op = SimplifiedOperatorBuilder::CheckedTaggedToFloat64(
                    Self::simplified(this),
                    check_tagged_input_mode::kNumber,
                    UseInfo::feedback(&raw const use_info),
                );
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kNumberOrBoolean {
                op = SimplifiedOperatorBuilder::CheckedTaggedToFloat64(
                    Self::simplified(this),
                    check_tagged_input_mode::kNumberOrBoolean,
                    UseInfo::feedback(&raw const use_info),
                );
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kNumberOrOddball {
                op = SimplifiedOperatorBuilder::CheckedTaggedToFloat64(
                    Self::simplified(this),
                    check_tagged_input_mode::kNumberOrOddball,
                    UseInfo::feedback(&raw const use_info),
                );
            } else if Type::Is(
                &raw const output_type,
                Type::Union(
                    Type::SignedSmall(),
                    Type::Hole(),
                    MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                ),
            ) {
                op = SimplifiedOperatorBuilder::ChangeSmiOrHoleToFloat64(Self::simplified(this));
            } else if Type::Is(&raw const output_type, Type::NumberOrHole()) {
                op = SimplifiedOperatorBuilder::ChangeNumberOrHoleToFloat64(Self::simplified(this));
            }
        } else if output_rep == machine_representation::kFloat32 {
            op = MachineOperatorBuilder::ChangeFloat32ToFloat64(Self::machine(this));
        } else if output_rep == machine_representation::kWord64 {
            if Type::Is(&raw const output_type, (*(*this).cache_).kSafeInteger) {
                op = MachineOperatorBuilder::ChangeInt64ToFloat64(Self::machine(this));
            }
        }
        if op.is_null() {
            return Self::TypeError(this, node, output_rep, output_type, machine_representation::kFloat64);
        }
        Self::InsertConversion(this, node, op, use_node)
    }

    pub unsafe fn MakeTruncatedInt32Constant(this: *mut Self, value: f64) -> *mut Node {
        MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, DoubleToInt32(value))
    }

    pub unsafe fn InsertUnconditionalDeopt(
        this: *mut Self,
        node: *mut Node,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
    ) -> *mut Node {
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            SimplifiedOperatorBuilder::CheckIf(Self::simplified(this), reason, feedback),
            MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            effect,
            control,
        );
        effect = TFGraph::NewNode_Node_ptr_Node_ptr(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            CommonOperatorBuilder::Unreachable(MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)),
            effect,
            control,
        );
        let unreachable = effect;
        NodeProperties::ReplaceEffectInput(node, effect, 0);
        unreachable
    }

    pub unsafe fn GetWord32RepresentationFor(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcode::kInt32Constant
            | IrOpcode::kInt64Constant
            | IrOpcode::kFloat32Constant
            | IrOpcode::kFloat64Constant => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            IrOpcode::kNumberConstant => {
                let fv = *OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(Node::op(node));
                if UseInfo::type_check(&raw const use_info) == type_check_kind::kNone
                    || ((UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall
                        || UseInfo::type_check(&raw const use_info) == type_check_kind::kSigned32
                        || UseInfo::type_check(&raw const use_info) == type_check_kind::kAdditiveSafeInteger
                        || UseInfo::type_check(&raw const use_info) == type_check_kind::kNumber
                        || UseInfo::type_check(&raw const use_info) == type_check_kind::kNumberOrOddball
                        || UseInfo::type_check(&raw const use_info) == type_check_kind::kArrayIndex)
                        && IsInt32Double(fv))
                {
                    return Self::InsertTypeOverrideForVerifier(
                        this,
                        &NodeProperties::GetType(node),
                        Self::MakeTruncatedInt32Constant(this, fv),
                    );
                }
            }
            _ => {}
        }
        // Select the correct X -> Word32 operator.
        let mut op: *const Operator = std::ptr::null::<Operator>();
        if Type::Is(&raw const output_type, Type::None_()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::DeadValue(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    machine_representation::kWord32,
                    1,
                ),
                node,
            );
        } else if output_rep == machine_representation::kBit {
            rt::check!(Type::Is(&raw const output_type, Type::Boolean()), V8_Fatal, c"output_type.Is(Type::Boolean())");
            if UseInfo::truncation(&raw const use_info).IsUsedAsWord32() {
                return node;
            } else {
                rt::check!(
                    Truncation::IsLessGeneralThan(
                        &Truncation::Any(kIdentifyZeros, false),
                        UseInfo::truncation(&raw const use_info)
                    ),
                    V8_Fatal,
                    c"Truncation::Any(kIdentifyZeros) .IsLessGeneralThan(use_info.truncation())"
                );
                let _cmp = CmpNEImpl_TypeCheckKind_TypeCheckKind(
                    UseInfo::type_check(&raw const use_info),
                    type_check_kind::kNone,
                );
                rt::check!(_cmp, V8_Fatal, c"use_info.type_check() != TypeCheckKind::kNone");
                let _cmp = CmpNEImpl_TypeCheckKind_TypeCheckKind(
                    UseInfo::type_check(&raw const use_info),
                    type_check_kind::kNumberOrOddball,
                );
                rt::check!(_cmp, V8_Fatal, c"use_info.type_check() != TypeCheckKind::kNumberOrOddball");
                let unreachable =
                    Self::InsertUnconditionalDeopt(this, use_node, deoptimize_reason::kNotASmi, &FeedbackSource::new());
                return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    CommonOperatorBuilder::DeadValue(
                        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                        machine_representation::kWord32,
                        1,
                    ),
                    unreachable,
                );
            }
        } else if output_rep == machine_representation::kFloat64 {
            if Type::Is(&raw const output_type, Type::Signed32()) {
                op = MachineOperatorBuilder::ChangeFloat64ToInt32(Self::machine(this));
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kSigned32
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kArrayIndex
            {
                op = SimplifiedOperatorBuilder::CheckedFloat64ToInt32(
                    Self::simplified(this),
                    if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                        UseInfo::minus_zero_check(&raw const use_info)
                    } else {
                        check_for_minus_zero_mode::kDontCheckForMinusZero
                    },
                    UseInfo::feedback(&raw const use_info),
                );
            } else if Type::Is(&raw const output_type, Type::Unsigned32()) {
                op = MachineOperatorBuilder::ChangeFloat64ToUint32(Self::machine(this));
            } else if UseInfo::truncation(&raw const use_info).IsUsedAsWord32() {
                if UseInfo::type_check(&raw const use_info) == type_check_kind::kAdditiveSafeInteger {
                    if Type::Is(&raw const output_type, (*(*this).cache_).kAdditiveSafeIntegerFeedback) {
                        op = MachineOperatorBuilder::TruncateFloat64ToWord32(Self::machine(this));
                    } else {
                        op = SimplifiedOperatorBuilder::CheckedFloat64ToAdditiveSafeInteger(
                            Self::simplified(this),
                            if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                                UseInfo::minus_zero_check(&raw const use_info)
                            } else {
                                check_for_minus_zero_mode::kDontCheckForMinusZero
                            },
                            UseInfo::feedback(&raw const use_info),
                        );
                        node = Self::InsertConversion(this, node, op, use_node);
                        op = MachineOperatorBuilder::TruncateInt64ToInt32(Self::machine(this));
                    }
                } else {
                    op = MachineOperatorBuilder::TruncateFloat64ToWord32(Self::machine(this));
                }
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord32);
            }
        } else if output_rep == machine_representation::kFloat32 {
            node = Self::InsertChangeFloat32ToFloat64(this, node); // float32 -> float64 -> int32
            if Type::Is(&raw const output_type, Type::Signed32()) {
                op = MachineOperatorBuilder::ChangeFloat64ToInt32(Self::machine(this));
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kSigned32
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kArrayIndex
            {
                op = SimplifiedOperatorBuilder::CheckedFloat64ToInt32(
                    Self::simplified(this),
                    if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                        UseInfo::minus_zero_check(&raw const use_info)
                    } else {
                        check_for_minus_zero_mode::kDontCheckForMinusZero
                    },
                    UseInfo::feedback(&raw const use_info),
                );
            } else if Type::Is(&raw const output_type, Type::Unsigned32()) {
                op = MachineOperatorBuilder::ChangeFloat64ToUint32(Self::machine(this));
            } else if UseInfo::truncation(&raw const use_info).IsUsedAsWord32() {
                if UseInfo::type_check(&raw const use_info) == type_check_kind::kAdditiveSafeInteger {
                    if Type::Is(&raw const output_type, (*(*this).cache_).kAdditiveSafeIntegerFeedback) {
                        op = MachineOperatorBuilder::TruncateFloat64ToWord32(Self::machine(this));
                    } else {
                        op = SimplifiedOperatorBuilder::CheckedFloat64ToAdditiveSafeInteger(
                            Self::simplified(this),
                            if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                                UseInfo::minus_zero_check(&raw const use_info)
                            } else {
                                check_for_minus_zero_mode::kDontCheckForMinusZero
                            },
                            UseInfo::feedback(&raw const use_info),
                        );
                        node = Self::InsertConversion(this, node, op, use_node);
                        op = MachineOperatorBuilder::TruncateInt64ToInt32(Self::machine(this));
                    }
                } else {
                    op = MachineOperatorBuilder::TruncateFloat64ToWord32(Self::machine(this));
                }
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord32);
            }
        } else if IsAnyTagged(output_rep) {
            if output_rep == machine_representation::kTaggedSigned
                && Type::Is(&raw const output_type, Type::SignedSmall())
            {
                op = SimplifiedOperatorBuilder::ChangeTaggedSignedToInt32(Self::simplified(this));
            } else if Type::Is(&raw const output_type, Type::Signed32()) {
                op = SimplifiedOperatorBuilder::ChangeTaggedToInt32(Self::simplified(this));
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall {
                op = SimplifiedOperatorBuilder::CheckedTaggedSignedToInt32(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                );
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kSigned32 {
                op = SimplifiedOperatorBuilder::CheckedTaggedToInt32(
                    Self::simplified(this),
                    if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                        UseInfo::minus_zero_check(&raw const use_info)
                    } else {
                        check_for_minus_zero_mode::kDontCheckForMinusZero
                    },
                    UseInfo::feedback(&raw const use_info),
                );
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kArrayIndex {
                op = SimplifiedOperatorBuilder::CheckedTaggedToArrayIndex(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                );
            } else if Type::Is(&raw const output_type, Type::Unsigned32()) {
                op = SimplifiedOperatorBuilder::ChangeTaggedToUint32(Self::simplified(this));
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kAdditiveSafeInteger {
                op = SimplifiedOperatorBuilder::CheckedTruncateTaggedToWord32(
                    Self::simplified(this),
                    check_tagged_input_mode::kAdditiveSafeInteger,
                    UseInfo::feedback(&raw const use_info),
                );
            } else if UseInfo::truncation(&raw const use_info).IsUsedAsWord32() {
                if UseInfo::type_check(&raw const use_info) == type_check_kind::kAdditiveSafeInteger {
                    if Type::Is(&raw const output_type, (*(*this).cache_).kAdditiveSafeIntegerFeedback) {
                        op = SimplifiedOperatorBuilder::TruncateNumberOrOddballToWord32(Self::simplified(this));
                    } else {
                        op = SimplifiedOperatorBuilder::CheckedTruncateTaggedToWord32(
                            Self::simplified(this),
                            check_tagged_input_mode::kAdditiveSafeInteger,
                            UseInfo::feedback(&raw const use_info),
                        );
                    }
                } else if Type::Is(&raw const output_type, Type::NumberOrOddball()) {
                    op = SimplifiedOperatorBuilder::TruncateNumberOrOddballToWord32(Self::simplified(this));
                } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kNumber {
                    op = SimplifiedOperatorBuilder::CheckedTruncateTaggedToWord32(
                        Self::simplified(this),
                        check_tagged_input_mode::kNumber,
                        UseInfo::feedback(&raw const use_info),
                    );
                } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kNumberOrOddball {
                    op = SimplifiedOperatorBuilder::CheckedTruncateTaggedToWord32(
                        Self::simplified(this),
                        check_tagged_input_mode::kNumberOrOddball,
                        UseInfo::feedback(&raw const use_info),
                    );
                } else if Type::Is(
                    &raw const output_type,
                    Type::Union(
                        Type::SignedSmall(),
                        Type::Hole(),
                        MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                    ),
                ) {
                    op = SimplifiedOperatorBuilder::TruncateSmiOrHoleToWord32(Self::simplified(this));
                } else if Type::Is(&raw const output_type, Type::NumberOrOddballOrHole()) {
                    op = SimplifiedOperatorBuilder::TruncateNumberOrOddballOrHoleToWord32(Self::simplified(this));
                } else {
                    return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord32);
                }
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord32);
            }
        } else if output_rep == machine_representation::kWord32 {
            // Only the checked case should get here, the non-checked case is
            // handled in GetRepresentationFor.
            if UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kSigned32
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kArrayIndex
            {
                let identify_zeros = UseInfo::truncation(&raw const use_info).IdentifiesZeroAndMinusZero();
                if Type::Is(&raw const output_type, Type::Signed32())
                    || (identify_zeros && Type::Is(&raw const output_type, Type::Signed32OrMinusZero()))
                {
                    return node;
                } else if Type::Is(&raw const output_type, Type::Unsigned32())
                    || (identify_zeros && Type::Is(&raw const output_type, Type::Unsigned32OrMinusZero()))
                {
                    op = SimplifiedOperatorBuilder::CheckedUint32ToInt32(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    );
                } else {
                    return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord32);
                }
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kAdditiveSafeInteger
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kNumber
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kNumberOrOddball
            {
                return node;
            }
        } else if output_rep == machine_representation::kWord8 || output_rep == machine_representation::kWord16 {
            return node;
        } else if output_rep == machine_representation::kWord64 {
            if Type::Is(&raw const output_type, Type::Signed32())
                || (Type::Is(&raw const output_type, Type::Unsigned32())
                    && UseInfo::type_check(&raw const use_info) == type_check_kind::kNone)
                || (Type::Is(&raw const output_type, (*(*this).cache_).kSafeInteger)
                    && UseInfo::truncation(&raw const use_info).IsUsedAsWord32())
            {
                op = MachineOperatorBuilder::TruncateInt64ToInt32(Self::machine(this));
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kSignedSmall
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kSigned32
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kArrayIndex
            {
                if Type::Is(&raw const output_type, (*(*this).cache_).kPositiveSafeInteger) {
                    op = SimplifiedOperatorBuilder::CheckedUint64ToInt32(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    );
                } else if Type::Is(&raw const output_type, (*(*this).cache_).kSafeInteger) {
                    op = SimplifiedOperatorBuilder::CheckedInt64ToInt32(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    );
                } else {
                    return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord32);
                }
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord32);
            }
        }
        if op.is_null() {
            return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord32);
        }
        Self::InsertConversion(this, node, op, use_node)
    }

    pub unsafe fn InsertConversion(
        this: *mut Self,
        node: *mut Node,
        op: *const Operator,
        use_node: *mut Node,
    ) -> *mut Node {
        if Operator::ControlInputCount(op) > 0 {
            // If the operator can deoptimize (which means it has control
            // input), we need to connect it to the effect and control chains.
            let effect = NodeProperties::GetEffectInput(use_node, 0);
            let control = NodeProperties::GetControlInput(use_node, 0);
            let conversion = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                op,
                node,
                effect,
                control,
            );
            NodeProperties::ReplaceEffectInput(use_node, conversion, 0);
            return conversion;
        }
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            op,
            node,
        )
    }

    pub unsafe fn GetBitRepresentationFor(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcode::kHeapConstant => {
                let m = HeapObjectMatcher::new(node);
                if HeapObjectMatcher::Is(
                    &raw const m,
                    &Handle::<HeapObject>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        Self::factory(this) as *mut FactoryBase<Factory>,
                    )),
                ) {
                    return Self::InsertTypeOverrideForVerifier(
                        this,
                        &Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
                            (*this).broker_,
                            JSHeapBroker::false_value((*this).broker_).base,
                            MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                        ),
                        MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0),
                    );
                } else if HeapObjectMatcher::Is(
                    &raw const m,
                    &Handle::<HeapObject>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        Self::factory(this) as *mut FactoryBase<Factory>,
                    )),
                ) {
                    return Self::InsertTypeOverrideForVerifier(
                        this,
                        &Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
                            (*this).broker_,
                            JSHeapBroker::true_value((*this).broker_).base,
                            MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                        ),
                        MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 1),
                    );
                }
            }
            _ => {}
        }
        // Select the correct X -> Bit operator.
        let op: *const Operator = if Type::Is(&raw const output_type, Type::None_()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::DeadValue(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    machine_representation::kBit,
                    1,
                ),
                node,
            );
        } else if output_rep == machine_representation::kTagged || output_rep == machine_representation::kTaggedPointer
        {
            if Type::Is(&raw const output_type, Type::BooleanOrNullOrUndefined()) {
                // true is the only trueish Oddball.
                SimplifiedOperatorBuilder::ChangeTaggedToBit(Self::simplified(this))
            } else if output_rep == machine_representation::kTagged
                && Type::Maybe(&raw const output_type, Type::SignedSmall())
            {
                SimplifiedOperatorBuilder::TruncateTaggedToBit(Self::simplified(this))
            } else {
                // The {output_type} either doesn't include the Smi range,
                // or the {output_rep} is known to be TaggedPointer.
                SimplifiedOperatorBuilder::TruncateTaggedPointerToBit(Self::simplified(this))
            }
        } else if output_rep == machine_representation::kTaggedSigned {
            node = TFGraph::NewNode_Node_ptr_Node_ptr(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::Word32Equal(Self::machine(this)),
                node,
                MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            );
            return TFGraph::NewNode_Node_ptr_Node_ptr(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::Word32Equal(Self::machine(this)),
                node,
                MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            );
        } else if IsWord(output_rep) {
            node = TFGraph::NewNode_Node_ptr_Node_ptr(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::Word32Equal(Self::machine(this)),
                node,
                MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            );
            return TFGraph::NewNode_Node_ptr_Node_ptr(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::Word32Equal(Self::machine(this)),
                node,
                MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            );
        } else if output_rep == machine_representation::kWord64 {
            node = TFGraph::NewNode_Node_ptr_Node_ptr(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::Word64Equal(Self::machine(this)),
                node,
                MachineGraph::Int64Constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            );
            return TFGraph::NewNode_Node_ptr_Node_ptr(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::Word32Equal(Self::machine(this)),
                node,
                MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            );
        } else if output_rep == machine_representation::kFloat32 {
            node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::Float32Abs(Self::machine(this)),
                node,
            );
            return TFGraph::NewNode_Node_ptr_Node_ptr(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::Float32LessThan(Self::machine(this)),
                MachineGraph::Float32Constant(Self::jsgraph(this) as *mut MachineGraph, 0.0f64 as f32),
                node,
            );
        } else if output_rep == machine_representation::kFloat64 {
            node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::Float64Abs(Self::machine(this)),
                node,
            );
            return TFGraph::NewNode_Node_ptr_Node_ptr(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::Float64LessThan(Self::machine(this)),
                MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, 0.0),
                node,
            );
        } else {
            return Self::TypeError(this, node, output_rep, output_type, machine_representation::kBit);
        };
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            op,
            node,
        )
    }

    pub unsafe fn GetWord64RepresentationFor(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcode::kInt32Constant
            | IrOpcode::kInt64Constant
            | IrOpcode::kFloat32Constant
            | IrOpcode::kFloat64Constant => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            IrOpcode::kNumberConstant => 'switch: {
                if !TypeCheckIsBigInt(UseInfo::type_check(&raw const use_info)) {
                    let fv = *OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(Node::op(node));
                    if UseInfo::type_check(&raw const use_info) == type_check_kind::kUnsigned64 {
                        if IsValueInRangeForNumericType_usize_f64(fv) {
                            let uv: usize = rt::f64_to_usize(fv);
                            if uv as f64 == fv {
                                if uv == 0
                                    && signbit_void_f64(fv)
                                    && UseInfo::minus_zero_check(&raw const use_info)
                                        == check_for_minus_zero_mode::kCheckForMinusZero
                                {
                                    break 'switch;
                                }
                                return Self::InsertTypeOverrideForVerifier(
                                    this,
                                    &NodeProperties::GetType(node),
                                    MachineGraph::Uint64Constant(Self::jsgraph(this) as *mut MachineGraph, uv),
                                );
                            }
                        }
                        break 'switch;
                    }
                    if IsValueInRangeForNumericType_isize_f64(fv) {
                        let iv: isize = rt::f64_to_isize(fv);
                        if iv as f64 == fv {
                            if UseInfo::type_check(&raw const use_info) == type_check_kind::kAdditiveSafeInteger {
                                if iv < kMinAdditiveSafeIntegerFeedback
                                    || kMaxAdditiveSafeIntegerFeedback < iv
                                    || (iv == 0 && signbit_void_f64(fv))
                                {
                                    let unreachable = Self::InsertUnconditionalDeopt(
                                        this,
                                        use_node,
                                        deoptimize_reason::kNotAdditiveSafeInteger,
                                        UseInfo::feedback(&raw const use_info),
                                    );
                                    return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                                        CommonOperatorBuilder::DeadValue(
                                            MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                                            machine_representation::kWord64,
                                            1,
                                        ),
                                        unreachable,
                                    );
                                }
                            }
                            return Self::InsertTypeOverrideForVerifier(
                                this,
                                &NodeProperties::GetType(node),
                                MachineGraph::Int64Constant(Self::jsgraph(this) as *mut MachineGraph, iv),
                            );
                        }
                    }
                }
            }
            IrOpcode::kHeapConstant => {
                let m = HeapObjectMatcher::new(node);
                if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
                    && ObjectRef::IsBigInt(&HeapObjectMatcher::Ref(&raw const m, (*this).broker_).base)
                    && (Is64() && UseInfo::truncation(&raw const use_info).IsUsedAsWord64())
                {
                    let bigint = ObjectRef::AsBigInt(&HeapObjectMatcher::Ref(&raw const m, (*this).broker_).base);
                    return Self::InsertTypeOverrideForVerifier(
                        this,
                        &NodeProperties::GetType(node),
                        MachineGraph::Int64Constant(
                            Self::jsgraph(this) as *mut MachineGraph,
                            BigIntRef::AsUint64(&raw const bigint) as isize,
                        ),
                    );
                }
            }
            _ => {}
        }
        if TypeCheckIsBigInt(UseInfo::type_check(&raw const use_info)) {
            // BigInts are only represented as tagged pointer and word64.
            if !CanBeTaggedPointer(output_rep) && output_rep != machine_representation::kWord64 {
                let unreachable = Self::InsertUnconditionalDeopt(
                    this,
                    use_node,
                    deoptimize_reason::kNotABigInt,
                    UseInfo::feedback(&raw const use_info),
                );
                return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    CommonOperatorBuilder::DeadValue(
                        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                        machine_representation::kWord64,
                        1,
                    ),
                    unreachable,
                );
            }
        }
        // Select the correct X -> Word64 operator.
        let op: *const Operator = if Type::Is(&raw const output_type, Type::None_()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::DeadValue(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    machine_representation::kWord64,
                    1,
                ),
                node,
            );
        } else if output_rep == machine_representation::kBit {
            rt::check!(Type::Is(&raw const output_type, Type::Boolean()), V8_Fatal, c"output_type.Is(Type::Boolean())");
            let _cmp =
                CmpNEImpl_TypeCheckKind_TypeCheckKind(UseInfo::type_check(&raw const use_info), type_check_kind::kNone);
            rt::check!(_cmp, V8_Fatal, c"use_info.type_check() != TypeCheckKind::kNone");
            let _cmp = CmpNEImpl_TypeCheckKind_TypeCheckKind(
                UseInfo::type_check(&raw const use_info),
                type_check_kind::kNumberOrOddball,
            );
            rt::check!(_cmp, V8_Fatal, c"use_info.type_check() != TypeCheckKind::kNumberOrOddball");
            let _cmp = CmpNEImpl_TypeCheckKind_TypeCheckKind(
                UseInfo::type_check(&raw const use_info),
                type_check_kind::kBigInt,
            );
            rt::check!(_cmp, V8_Fatal, c"use_info.type_check() != TypeCheckKind::kBigInt");
            let _cmp = CmpNEImpl_TypeCheckKind_TypeCheckKind(
                UseInfo::type_check(&raw const use_info),
                type_check_kind::kBigInt64,
            );
            rt::check!(_cmp, V8_Fatal, c"use_info.type_check() != TypeCheckKind::kBigInt64");
            let unreachable =
                Self::InsertUnconditionalDeopt(this, use_node, deoptimize_reason::kNotASmi, &FeedbackSource::new());
            return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::DeadValue(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    machine_representation::kWord64,
                    1,
                ),
                unreachable,
            );
        } else if IsWord(output_rep) {
            if Type::Is(&raw const output_type, Type::Unsigned32OrMinusZero()) {
                // uint32 -> uint64
                rt::check!(
                    !Type::Maybe(&raw const output_type, Type::MinusZero())
                        || UseInfo::truncation(&raw const use_info).IdentifiesZeroAndMinusZero(),
                    V8_Fatal,
                    c"output_type.Maybe(Type::MinusZero()) implies use_info.truncation().IdentifiesZeroAndMinusZero()"
                );
                MachineOperatorBuilder::ChangeUint32ToUint64(Self::machine(this))
            } else if Type::Is(&raw const output_type, Type::Signed32OrMinusZero()) {
                rt::check!(
                    !Type::Maybe(&raw const output_type, Type::MinusZero())
                        || UseInfo::truncation(&raw const use_info).IdentifiesZeroAndMinusZero(),
                    V8_Fatal,
                    c"output_type.Maybe(Type::MinusZero()) implies use_info.truncation().IdentifiesZeroAndMinusZero()"
                );
                if UseInfo::type_check(&raw const use_info) == type_check_kind::kUnsigned64 {
                    SimplifiedOperatorBuilder::CheckedInt32ToUint64(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else {
                    MachineOperatorBuilder::ChangeInt32ToInt64(Self::machine(this))
                }
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kAdditiveSafeInteger {
                // If it is a word representation, but not word32 type, then it is not an
                // integer.
                let unreachable = Self::InsertUnconditionalDeopt(
                    this,
                    use_node,
                    deoptimize_reason::kNotAdditiveSafeInteger,
                    UseInfo::feedback(&raw const use_info),
                );
                return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    CommonOperatorBuilder::DeadValue(
                        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                        output_rep,
                        1,
                    ),
                    unreachable,
                );
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord64);
            }
        } else if output_rep == machine_representation::kFloat32 {
            node = Self::InsertChangeFloat32ToFloat64(this, node);
            if UseInfo::type_check(&raw const use_info) == type_check_kind::kAdditiveSafeInteger {
                if Type::Is(&raw const output_type, (*(*this).cache_).kAdditiveSafeIntegerFeedback) {
                    MachineOperatorBuilder::ChangeFloat64ToInt64(Self::machine(this))
                } else {
                    SimplifiedOperatorBuilder::CheckedFloat64ToAdditiveSafeInteger(
                        Self::simplified(this),
                        if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            check_for_minus_zero_mode::kDontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kSigned64
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kArrayIndex
            {
                if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableInt64) {
                    MachineOperatorBuilder::ChangeFloat64ToInt64(Self::machine(this))
                } else if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableInt64OrMinusZero)
                    && UseInfo::truncation(&raw const use_info).IdentifiesZeroAndMinusZero()
                {
                    MachineOperatorBuilder::TruncateFloat64ToInt64(
                        Self::machine(this),
                        truncate_kind::kArchitectureDefault,
                    )
                } else {
                    SimplifiedOperatorBuilder::CheckedFloat64ToInt64(
                        Self::simplified(this),
                        if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            check_for_minus_zero_mode::kDontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kUnsigned64 {
                if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableUint64) {
                    MachineOperatorBuilder::ChangeFloat64ToUint64(Self::machine(this))
                } else {
                    SimplifiedOperatorBuilder::CheckedFloat64ToUint64(
                        Self::simplified(this),
                        if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            check_for_minus_zero_mode::kDontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableInt64) {
                MachineOperatorBuilder::ChangeFloat64ToInt64(Self::machine(this))
            } else if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableInt64OrMinusZero)
                && UseInfo::truncation(&raw const use_info).IdentifiesZeroAndMinusZero()
            {
                MachineOperatorBuilder::TruncateFloat64ToInt64(Self::machine(this), truncate_kind::kArchitectureDefault)
            } else if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableUint64) {
                MachineOperatorBuilder::ChangeFloat64ToUint64(Self::machine(this))
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord64);
            }
        } else if output_rep == machine_representation::kFloat64 {
            if UseInfo::type_check(&raw const use_info) == type_check_kind::kAdditiveSafeInteger {
                if Type::Is(&raw const output_type, (*(*this).cache_).kAdditiveSafeIntegerFeedback) {
                    MachineOperatorBuilder::ChangeFloat64ToInt64(Self::machine(this))
                } else {
                    SimplifiedOperatorBuilder::CheckedFloat64ToAdditiveSafeInteger(
                        Self::simplified(this),
                        if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            check_for_minus_zero_mode::kDontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kSigned64
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kArrayIndex
            {
                if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableInt64) {
                    MachineOperatorBuilder::ChangeFloat64ToInt64(Self::machine(this))
                } else if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableInt64OrMinusZero)
                    && UseInfo::truncation(&raw const use_info).IdentifiesZeroAndMinusZero()
                {
                    MachineOperatorBuilder::TruncateFloat64ToInt64(
                        Self::machine(this),
                        truncate_kind::kArchitectureDefault,
                    )
                } else {
                    SimplifiedOperatorBuilder::CheckedFloat64ToInt64(
                        Self::simplified(this),
                        if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            check_for_minus_zero_mode::kDontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kUnsigned64 {
                if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableUint64) {
                    MachineOperatorBuilder::ChangeFloat64ToUint64(Self::machine(this))
                } else {
                    SimplifiedOperatorBuilder::CheckedFloat64ToUint64(
                        Self::simplified(this),
                        if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            check_for_minus_zero_mode::kDontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableInt64) {
                MachineOperatorBuilder::ChangeFloat64ToInt64(Self::machine(this))
            } else if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableInt64OrMinusZero)
                && UseInfo::truncation(&raw const use_info).IdentifiesZeroAndMinusZero()
            {
                MachineOperatorBuilder::TruncateFloat64ToInt64(Self::machine(this), truncate_kind::kArchitectureDefault)
            } else if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableUint64) {
                MachineOperatorBuilder::ChangeFloat64ToUint64(Self::machine(this))
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord64);
            }
        } else if output_rep == machine_representation::kTaggedSigned {
            if Type::Is(&raw const output_type, Type::SignedSmall()) {
                if output_type.IsRange() && RangeType::Min(Type::AsRange(&raw const output_type)) >= 0.0 {
                    node = Self::InsertChangeTaggedSignedToInt32(this, node);
                    MachineOperatorBuilder::ChangeUint32ToUint64(Self::machine(this))
                } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kUnsigned64 {
                    node = Self::InsertChangeTaggedSignedToInt32(this, node);
                    SimplifiedOperatorBuilder::CheckedInt32ToUint64(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else {
                    SimplifiedOperatorBuilder::ChangeTaggedSignedToInt64(Self::simplified(this))
                }
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord64);
            }
        } else if IsAnyTagged(output_rep)
            && ((Is64()
                && UseInfo::truncation(&raw const use_info).IsUsedAsWord64()
                && (UseInfo::type_check(&raw const use_info) == type_check_kind::kBigInt
                    || Type::Is(&raw const output_type, Type::BigInt())))
                || UseInfo::type_check(&raw const use_info) == type_check_kind::kBigInt64)
        {
            node = Self::GetTaggedPointerRepresentationFor(this, node, output_rep, output_type, use_node, use_info);
            SimplifiedOperatorBuilder::TruncateBigIntToWord64(Self::simplified(this))
        } else if CanBeTaggedPointer(output_rep) {
            if UseInfo::type_check(&raw const use_info) == type_check_kind::kAdditiveSafeInteger {
                if Type::Is(&raw const output_type, (*(*this).cache_).kAdditiveSafeIntegerFeedback) {
                    SimplifiedOperatorBuilder::ChangeTaggedToInt64(Self::simplified(this))
                } else {
                    SimplifiedOperatorBuilder::CheckedTaggedToAdditiveSafeInteger(
                        Self::simplified(this),
                        if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            check_for_minus_zero_mode::kDontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kSigned64 {
                if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableInt64) {
                    SimplifiedOperatorBuilder::ChangeTaggedToInt64(Self::simplified(this))
                } else if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableInt64OrMinusZero)
                    && UseInfo::truncation(&raw const use_info).IdentifiesZeroAndMinusZero()
                {
                    node = Self::InsertChangeTaggedToFloat64(this, node);
                    MachineOperatorBuilder::TruncateFloat64ToInt64(
                        Self::machine(this),
                        truncate_kind::kArchitectureDefault,
                    )
                } else {
                    SimplifiedOperatorBuilder::CheckedTaggedToInt64(
                        Self::simplified(this),
                        if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            check_for_minus_zero_mode::kDontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kUnsigned64 {
                SimplifiedOperatorBuilder::CheckedTaggedToUint64(
                    Self::simplified(this),
                    if Type::Maybe(&raw const output_type, Type::MinusZero()) {
                        UseInfo::minus_zero_check(&raw const use_info)
                    } else {
                        check_for_minus_zero_mode::kDontCheckForMinusZero
                    },
                    UseInfo::feedback(&raw const use_info),
                )
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kArrayIndex {
                SimplifiedOperatorBuilder::CheckedTaggedToArrayIndex(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                )
            } else if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableInt64) {
                SimplifiedOperatorBuilder::ChangeTaggedToInt64(Self::simplified(this))
            } else if Type::Is(&raw const output_type, (*(*this).cache_).kDoubleRepresentableInt64OrMinusZero)
                && UseInfo::truncation(&raw const use_info).IdentifiesZeroAndMinusZero()
            {
                node = Self::InsertChangeTaggedToFloat64(this, node);
                MachineOperatorBuilder::TruncateFloat64ToInt64(Self::machine(this), truncate_kind::kArchitectureDefault)
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord64);
            }
        } else if output_rep == machine_representation::kWord64 {
            if UseInfo::type_check(&raw const use_info) == type_check_kind::kAdditiveSafeInteger {
                if Type::Is(&raw const output_type, (*(*this).cache_).kAdditiveSafeIntegerFeedback) {
                    return node;
                } else {
                    SimplifiedOperatorBuilder::CheckedInt64ToAdditiveSafeInteger(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if UseInfo::type_check(&raw const use_info) == type_check_kind::kUnsigned64 {
                SimplifiedOperatorBuilder::CheckedInt64ToUint64(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                )
            } else if TypeCheckIsBigInt(UseInfo::type_check(&raw const use_info)) {
                if Type::Is(&raw const output_type, Type::UnsignedBigInt64())
                    && UseInfo::type_check(&raw const use_info) == type_check_kind::kBigInt64
                {
                    SimplifiedOperatorBuilder::CheckedUint64ToInt64(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else if (Type::Is(&raw const output_type, Type::BigInt())
                    && UseInfo::type_check(&raw const use_info) == type_check_kind::kBigInt)
                    || (Type::Is(&raw const output_type, Type::SignedBigInt64())
                        && UseInfo::type_check(&raw const use_info) == type_check_kind::kBigInt64)
                {
                    return node;
                } else {
                    let unreachable = Self::InsertUnconditionalDeopt(
                        this,
                        use_node,
                        deoptimize_reason::kNotABigInt,
                        UseInfo::feedback(&raw const use_info),
                    );
                    return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                        CommonOperatorBuilder::DeadValue(
                            MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                            machine_representation::kWord64,
                            1,
                        ),
                        unreachable,
                    );
                }
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord64);
            }
        } else if output_rep == machine_representation::kSandboxedPointer {
            if Type::Is(&raw const output_type, Type::SandboxedPointer()) {
                return node;
            } else {
                return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord64);
            }
        } else {
            return Self::TypeError(this, node, output_rep, output_type, machine_representation::kWord64);
        };
        Self::InsertConversion(this, node, op, use_node)
    }

    pub unsafe fn Int32OperatorFor(this: *mut Self, opcode: IrOpcode_Value) -> *const Operator {
        match opcode {
            // Fall through.
            IrOpcode::kSpeculativeNumberAdd
            | IrOpcode::kSpeculativeAdditiveSafeIntegerAdd
            | IrOpcode::kSpeculativeSmallIntegerAdd
            | IrOpcode::kNumberAdd => MachineOperatorBuilder::Int32Add(Self::machine(this)),
            // Fall through.
            IrOpcode::kSpeculativeNumberSubtract
            | IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract
            | IrOpcode::kSpeculativeSmallIntegerSubtract
            | IrOpcode::kNumberSubtract => MachineOperatorBuilder::Int32Sub(Self::machine(this)),
            IrOpcode::kSpeculativeNumberMultiply | IrOpcode::kNumberMultiply => {
                MachineOperatorBuilder::Int32Mul(Self::machine(this))
            }
            IrOpcode::kSpeculativeNumberDivide | IrOpcode::kNumberDivide => {
                MachineOperatorBuilder::Int32Div(Self::machine(this))
            }
            IrOpcode::kSpeculativeNumberModulus | IrOpcode::kNumberModulus => {
                MachineOperatorBuilder::Int32Mod(Self::machine(this))
            }
            // Fall through.
            IrOpcode::kSpeculativeNumberBitwiseOr | IrOpcode::kNumberBitwiseOr => {
                MachineOperatorBuilder::Word32Or(Self::machine(this))
            }
            // Fall through.
            IrOpcode::kSpeculativeNumberBitwiseXor | IrOpcode::kNumberBitwiseXor => {
                MachineOperatorBuilder::Word32Xor(Self::machine(this))
            }
            // Fall through.
            IrOpcode::kSpeculativeNumberBitwiseAnd | IrOpcode::kNumberBitwiseAnd => {
                MachineOperatorBuilder::Word32And(Self::machine(this))
            }
            IrOpcode::kNumberEqual | IrOpcode::kSpeculativeNumberEqual => {
                MachineOperatorBuilder::Word32Equal(Self::machine(this))
            }
            IrOpcode::kNumberLessThan | IrOpcode::kSpeculativeNumberLessThan => {
                MachineOperatorBuilder::Int32LessThan(Self::machine(this))
            }
            IrOpcode::kNumberLessThanOrEqual | IrOpcode::kSpeculativeNumberLessThanOrEqual => {
                MachineOperatorBuilder::Int32LessThanOrEqual(Self::machine(this))
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn Int32OverflowOperatorFor(this: *mut Self, opcode: IrOpcode_Value) -> *const Operator {
        match opcode {
            IrOpcode::kSpeculativeSmallIntegerAdd => SimplifiedOperatorBuilder::CheckedInt32Add(Self::simplified(this)),
            IrOpcode::kSpeculativeSmallIntegerSubtract => {
                SimplifiedOperatorBuilder::CheckedInt32Sub(Self::simplified(this))
            }
            IrOpcode::kSpeculativeNumberDivide => SimplifiedOperatorBuilder::CheckedInt32Div(Self::simplified(this)),
            IrOpcode::kSpeculativeNumberModulus => SimplifiedOperatorBuilder::CheckedInt32Mod(Self::simplified(this)),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn AdditiveSafeIntegerOverflowOperatorFor(this: *mut Self, opcode: IrOpcode_Value) -> *const Operator {
        match opcode {
            IrOpcode::kSpeculativeAdditiveSafeIntegerAdd => {
                SimplifiedOperatorBuilder::CheckedAdditiveSafeIntegerAdd(Self::simplified(this))
            }
            IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract => {
                SimplifiedOperatorBuilder::CheckedAdditiveSafeIntegerSub(Self::simplified(this))
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn Int64OperatorFor(this: *mut Self, opcode: IrOpcode_Value) -> *const Operator {
        match opcode {
            // Fall through.
            IrOpcode::kSpeculativeNumberAdd
            | IrOpcode::kSpeculativeSmallIntegerAdd
            | IrOpcode::kNumberAdd
            | IrOpcode::kSpeculativeBigIntAdd => MachineOperatorBuilder::Int64Add(Self::machine(this)),
            // Fall through.
            IrOpcode::kSpeculativeNumberSubtract
            | IrOpcode::kSpeculativeSmallIntegerSubtract
            | IrOpcode::kNumberSubtract
            | IrOpcode::kSpeculativeBigIntSubtract => MachineOperatorBuilder::Int64Sub(Self::machine(this)),
            IrOpcode::kSpeculativeBigIntMultiply => MachineOperatorBuilder::Int64Mul(Self::machine(this)),
            IrOpcode::kSpeculativeBigIntBitwiseAnd => MachineOperatorBuilder::Word64And(Self::machine(this)),
            IrOpcode::kSpeculativeBigIntBitwiseOr => MachineOperatorBuilder::Word64Or(Self::machine(this)),
            IrOpcode::kSpeculativeBigIntBitwiseXor => MachineOperatorBuilder::Word64Xor(Self::machine(this)),
            IrOpcode::kSpeculativeBigIntEqual => MachineOperatorBuilder::Word64Equal(Self::machine(this)),
            IrOpcode::kSpeculativeBigIntLessThan => MachineOperatorBuilder::Int64LessThan(Self::machine(this)),
            IrOpcode::kSpeculativeBigIntLessThanOrEqual => {
                MachineOperatorBuilder::Int64LessThanOrEqual(Self::machine(this))
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn Int64OverflowOperatorFor(this: *mut Self, opcode: IrOpcode_Value) -> *const Operator {
        match opcode {
            IrOpcode::kSpeculativeBigIntAdd => SimplifiedOperatorBuilder::CheckedInt64Add(Self::simplified(this)),
            IrOpcode::kSpeculativeBigIntSubtract => SimplifiedOperatorBuilder::CheckedInt64Sub(Self::simplified(this)),
            IrOpcode::kSpeculativeBigIntMultiply => SimplifiedOperatorBuilder::CheckedInt64Mul(Self::simplified(this)),
            IrOpcode::kSpeculativeBigIntDivide => SimplifiedOperatorBuilder::CheckedInt64Div(Self::simplified(this)),
            IrOpcode::kSpeculativeBigIntModulus => SimplifiedOperatorBuilder::CheckedInt64Mod(Self::simplified(this)),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn BigIntOperatorFor(this: *mut Self, opcode: IrOpcode_Value) -> *const Operator {
        match opcode {
            IrOpcode::kSpeculativeBigIntAdd => SimplifiedOperatorBuilder::BigIntAdd(Self::simplified(this)),
            IrOpcode::kSpeculativeBigIntSubtract => SimplifiedOperatorBuilder::BigIntSubtract(Self::simplified(this)),
            IrOpcode::kSpeculativeBigIntMultiply => SimplifiedOperatorBuilder::BigIntMultiply(Self::simplified(this)),
            IrOpcode::kSpeculativeBigIntDivide => SimplifiedOperatorBuilder::BigIntDivide(Self::simplified(this)),
            IrOpcode::kSpeculativeBigIntModulus => SimplifiedOperatorBuilder::BigIntModulus(Self::simplified(this)),
            IrOpcode::kSpeculativeBigIntBitwiseAnd => {
                SimplifiedOperatorBuilder::BigIntBitwiseAnd(Self::simplified(this))
            }
            IrOpcode::kSpeculativeBigIntBitwiseOr => SimplifiedOperatorBuilder::BigIntBitwiseOr(Self::simplified(this)),
            IrOpcode::kSpeculativeBigIntBitwiseXor => {
                SimplifiedOperatorBuilder::BigIntBitwiseXor(Self::simplified(this))
            }
            IrOpcode::kSpeculativeBigIntShiftLeft => SimplifiedOperatorBuilder::BigIntShiftLeft(Self::simplified(this)),
            IrOpcode::kSpeculativeBigIntShiftRight => {
                SimplifiedOperatorBuilder::BigIntShiftRight(Self::simplified(this))
            }
            IrOpcode::kSpeculativeBigIntEqual => SimplifiedOperatorBuilder::BigIntEqual(Self::simplified(this)),
            IrOpcode::kSpeculativeBigIntLessThan => SimplifiedOperatorBuilder::BigIntLessThan(Self::simplified(this)),
            IrOpcode::kSpeculativeBigIntLessThanOrEqual => {
                SimplifiedOperatorBuilder::BigIntLessThanOrEqual(Self::simplified(this))
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn TaggedSignedOperatorFor(this: *mut Self, opcode: IrOpcode_Value) -> *const Operator {
        match opcode {
            IrOpcode::kSpeculativeNumberLessThan => MachineOperatorBuilder::Int32LessThan(Self::machine(this)),
            IrOpcode::kSpeculativeNumberLessThanOrEqual => {
                MachineOperatorBuilder::Int32LessThanOrEqual(Self::machine(this))
            }
            IrOpcode::kSpeculativeNumberEqual => MachineOperatorBuilder::Word32Equal(Self::machine(this)),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn Uint32OperatorFor(this: *mut Self, opcode: IrOpcode_Value) -> *const Operator {
        match opcode {
            IrOpcode::kNumberAdd => MachineOperatorBuilder::Int32Add(Self::machine(this)),
            IrOpcode::kNumberSubtract => MachineOperatorBuilder::Int32Sub(Self::machine(this)),
            IrOpcode::kSpeculativeNumberMultiply | IrOpcode::kNumberMultiply => {
                MachineOperatorBuilder::Int32Mul(Self::machine(this))
            }
            IrOpcode::kSpeculativeNumberDivide | IrOpcode::kNumberDivide => {
                MachineOperatorBuilder::Uint32Div(Self::machine(this))
            }
            IrOpcode::kSpeculativeNumberModulus | IrOpcode::kNumberModulus => {
                MachineOperatorBuilder::Uint32Mod(Self::machine(this))
            }
            IrOpcode::kNumberEqual | IrOpcode::kSpeculativeNumberEqual => {
                MachineOperatorBuilder::Word32Equal(Self::machine(this))
            }
            IrOpcode::kNumberLessThan | IrOpcode::kSpeculativeNumberLessThan => {
                MachineOperatorBuilder::Uint32LessThan(Self::machine(this))
            }
            IrOpcode::kNumberLessThanOrEqual | IrOpcode::kSpeculativeNumberLessThanOrEqual => {
                MachineOperatorBuilder::Uint32LessThanOrEqual(Self::machine(this))
            }
            IrOpcode::kNumberClz32 => MachineOperatorBuilder::Word32Clz(Self::machine(this)),
            IrOpcode::kNumberImul => MachineOperatorBuilder::Int32Mul(Self::machine(this)),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn Uint32OverflowOperatorFor(this: *mut Self, opcode: IrOpcode_Value) -> *const Operator {
        match opcode {
            IrOpcode::kSpeculativeNumberDivide => SimplifiedOperatorBuilder::CheckedUint32Div(Self::simplified(this)),
            IrOpcode::kSpeculativeNumberModulus => SimplifiedOperatorBuilder::CheckedUint32Mod(Self::simplified(this)),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn Float64OperatorFor(this: *mut Self, opcode: IrOpcode_Value) -> *const Operator {
        match opcode {
            IrOpcode::kSpeculativeNumberAdd
            | IrOpcode::kSpeculativeAdditiveSafeIntegerAdd
            | IrOpcode::kSpeculativeSmallIntegerAdd
            | IrOpcode::kNumberAdd => MachineOperatorBuilder::Float64Add(Self::machine(this)),
            IrOpcode::kSpeculativeNumberSubtract
            | IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract
            | IrOpcode::kSpeculativeSmallIntegerSubtract
            | IrOpcode::kNumberSubtract => MachineOperatorBuilder::Float64Sub(Self::machine(this)),
            IrOpcode::kSpeculativeNumberMultiply | IrOpcode::kNumberMultiply => {
                MachineOperatorBuilder::Float64Mul(Self::machine(this))
            }
            IrOpcode::kSpeculativeNumberDivide | IrOpcode::kNumberDivide => {
                MachineOperatorBuilder::Float64Div(Self::machine(this))
            }
            IrOpcode::kSpeculativeNumberModulus | IrOpcode::kNumberModulus => {
                MachineOperatorBuilder::Float64Mod(Self::machine(this))
            }
            IrOpcode::kNumberEqual | IrOpcode::kSpeculativeNumberEqual => {
                MachineOperatorBuilder::Float64Equal(Self::machine(this))
            }
            IrOpcode::kNumberLessThan | IrOpcode::kSpeculativeNumberLessThan => {
                MachineOperatorBuilder::Float64LessThan(Self::machine(this))
            }
            IrOpcode::kNumberLessThanOrEqual | IrOpcode::kSpeculativeNumberLessThanOrEqual => {
                MachineOperatorBuilder::Float64LessThanOrEqual(Self::machine(this))
            }
            IrOpcode::kNumberAbs => MachineOperatorBuilder::Float64Abs(Self::machine(this)),
            IrOpcode::kNumberAcos => MachineOperatorBuilder::Float64Acos(Self::machine(this)),
            IrOpcode::kNumberAcosh => MachineOperatorBuilder::Float64Acosh(Self::machine(this)),
            IrOpcode::kNumberAsin => MachineOperatorBuilder::Float64Asin(Self::machine(this)),
            IrOpcode::kNumberAsinh => MachineOperatorBuilder::Float64Asinh(Self::machine(this)),
            IrOpcode::kNumberAtan => MachineOperatorBuilder::Float64Atan(Self::machine(this)),
            IrOpcode::kNumberAtanh => MachineOperatorBuilder::Float64Atanh(Self::machine(this)),
            IrOpcode::kNumberAtan2 => MachineOperatorBuilder::Float64Atan2(Self::machine(this)),
            IrOpcode::kNumberCbrt => MachineOperatorBuilder::Float64Cbrt(Self::machine(this)),
            IrOpcode::kNumberCeil => MachineOperatorBuilder::Float64RoundUp(Self::machine(this)).placeholder(),
            IrOpcode::kNumberCos => MachineOperatorBuilder::Float64Cos(Self::machine(this)),
            IrOpcode::kNumberCosh => MachineOperatorBuilder::Float64Cosh(Self::machine(this)),
            IrOpcode::kNumberExp => MachineOperatorBuilder::Float64Exp(Self::machine(this)),
            IrOpcode::kNumberExpm1 => MachineOperatorBuilder::Float64Expm1(Self::machine(this)),
            IrOpcode::kNumberFloor => MachineOperatorBuilder::Float64RoundDown(Self::machine(this)).placeholder(),
            IrOpcode::kNumberFround => MachineOperatorBuilder::TruncateFloat64ToFloat32(Self::machine(this)),
            IrOpcode::kNumberLog => MachineOperatorBuilder::Float64Log(Self::machine(this)),
            IrOpcode::kNumberLog1p => MachineOperatorBuilder::Float64Log1p(Self::machine(this)),
            IrOpcode::kNumberLog2 => MachineOperatorBuilder::Float64Log2(Self::machine(this)),
            IrOpcode::kNumberLog10 => MachineOperatorBuilder::Float64Log10(Self::machine(this)),
            IrOpcode::kNumberMax => MachineOperatorBuilder::Float64Max(Self::machine(this)),
            IrOpcode::kNumberMin => MachineOperatorBuilder::Float64Min(Self::machine(this)),
            IrOpcode::kSpeculativeNumberPow | IrOpcode::kNumberPow => {
                MachineOperatorBuilder::Float64Pow(Self::machine(this))
            }
            IrOpcode::kNumberSin => MachineOperatorBuilder::Float64Sin(Self::machine(this)),
            IrOpcode::kNumberSinh => MachineOperatorBuilder::Float64Sinh(Self::machine(this)),
            IrOpcode::kNumberSqrt => MachineOperatorBuilder::Float64Sqrt(Self::machine(this)),
            IrOpcode::kNumberTan => MachineOperatorBuilder::Float64Tan(Self::machine(this)),
            IrOpcode::kNumberTanh => MachineOperatorBuilder::Float64Tanh(Self::machine(this)),
            IrOpcode::kNumberTrunc => MachineOperatorBuilder::Float64RoundTruncate(Self::machine(this)).placeholder(),
            IrOpcode::kNumberSilenceNaN => MachineOperatorBuilder::Float64SilenceNaN(Self::machine(this)),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn TypeError(
        this: *mut Self,
        node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_: MachineRepresentation,
    ) -> *mut Node {
        (*this).type_error_ = true;
        if !(*this).testing_type_errors_ {
            rt::local!(out_str, ostringstream);
            ostringstream::ctor(out_str);
            let _out_str = rt::guard(out_str);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_MachineRepresentation(out_str as *mut ostream, output_rep),
                c" (".as_ptr(),
            );
            Type::PrintTo(&raw const output_type, out_str as *mut ostream);
            op_shl_char_traits_i8_i8_ptr(out_str as *mut ostream, c")".as_ptr());
            rt::local!(use_str, ostringstream);
            ostringstream::ctor(use_str);
            let _use_str = rt::guard(use_str);
            op_shl_MachineRepresentation(use_str as *mut ostream, use_);
            {
                rt::temp!(t_1, string);
                rt::temp!(t_2, string);
                V8_Fatal(
                    c"RepresentationChangerError: node #%d:%s of %s cannot be changed to %s".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        string::__Cr_c_str_const_e0295({
                            ostringstream::str__const(t_1.p(), out_str);
                            t_1.live()
                        }),
                        string::__Cr_c_str_const_e0295({
                            ostringstream::str__const(t_2.p(), use_str);
                            t_2.live()
                        })
                    ),
                )
            }
        }
        node
    }

    pub unsafe fn InsertChangeBitToTagged(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            SimplifiedOperatorBuilder::ChangeBitToTagged(Self::simplified(this)),
            node,
        )
    }

    pub unsafe fn InsertChangeFloat32ToFloat64(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            MachineOperatorBuilder::ChangeFloat32ToFloat64(Self::machine(this)),
            node,
        )
    }

    pub unsafe fn InsertChangeFloat64ToUint32(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            MachineOperatorBuilder::ChangeFloat64ToUint32(Self::machine(this)),
            node,
        )
    }

    pub unsafe fn InsertChangeFloat64ToInt32(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            MachineOperatorBuilder::ChangeFloat64ToInt32(Self::machine(this)),
            node,
        )
    }

    pub unsafe fn InsertChangeInt32ToFloat64(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            MachineOperatorBuilder::ChangeInt32ToFloat64(Self::machine(this)),
            node,
        )
    }

    pub unsafe fn InsertChangeTaggedSignedToInt32(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            SimplifiedOperatorBuilder::ChangeTaggedSignedToInt32(Self::simplified(this)),
            node,
        )
    }

    pub unsafe fn InsertChangeTaggedToFloat64(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            SimplifiedOperatorBuilder::ChangeTaggedToFloat64(Self::simplified(this)),
            node,
        )
    }

    pub unsafe fn InsertChangeUint32ToFloat64(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            MachineOperatorBuilder::ChangeUint32ToFloat64(Self::machine(this)),
            node,
        )
    }

    pub unsafe fn InsertTruncateInt64ToInt32(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            MachineOperatorBuilder::TruncateInt64ToInt32(Self::machine(this)),
            node,
        )
    }

    pub unsafe fn InsertCheckedFloat64ToInt32(
        this: *mut Self,
        node: *mut Node,
        check: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
        use_node: *mut Node,
    ) -> *mut Node {
        Self::InsertConversion(
            this,
            node,
            SimplifiedOperatorBuilder::CheckedFloat64ToInt32(Self::simplified(this), check, feedback),
            use_node,
        )
    }

    pub unsafe fn Ieee754Fp16RawBitsToFp32RawBitsCode(this: *mut Self) -> *mut Node {
        if !(*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_code_.internal_is_set_const_c61d0() {
            SetOncePointer::<Node, *mut Node>::set(
                &raw mut (*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_code_,
                MachineGraph::ExternalConstant_ExternalReference(
                    Self::jsgraph(this) as *mut MachineGraph,
                    ExternalReference::ieee754_fp16_raw_bits_to_fp32_raw_bits(),
                ),
            );
        }
        (*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_code_.get()
    }

    pub unsafe fn Ieee754Fp64ToFp16RawBitsCode(this: *mut Self) -> *mut Node {
        if !(*this).ieee754_fp64_to_fp16_raw_bits_code_.internal_is_set_const_c61d0() {
            SetOncePointer::<Node, *mut Node>::set(
                &raw mut (*this).ieee754_fp64_to_fp16_raw_bits_code_,
                MachineGraph::ExternalConstant_ExternalReference(
                    Self::jsgraph(this) as *mut MachineGraph,
                    ExternalReference::ieee754_fp64_to_fp16_raw_bits(),
                ),
            );
        }
        (*this).ieee754_fp64_to_fp16_raw_bits_code_.get()
    }

    pub unsafe fn Ieee754Fp16RawBitsToFp32RawBitsOperator(this: *mut Self) -> *const Operator {
        if !(*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_operator_.internal_is_set_const_6db27() {
            let graph_zone = MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph);
            let mut builder = SignatureBuilder_MachineSignature_MachineType::new(graph_zone, 1, 1);
            SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, MachineType::Uint32());
            SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Uint32());
            let desc = Linkage::GetSimplifiedCDescriptor(
                graph_zone,
                SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder),
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kPure),
            );
            SetOncePointer::<Operator, *const Operator>::set(
                &raw mut (*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_operator_,
                CommonOperatorBuilder::Call(MachineGraph::common(Self::jsgraph(this) as *const MachineGraph), desc),
            );
        }
        (*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_operator_.get()
    }

    pub unsafe fn Ieee754Fp64ToFp16RawBitsOperator(this: *mut Self) -> *const Operator {
        if !(*this).ieee754_fp64_to_fp16_raw_bits_operator_.internal_is_set_const_6db27() {
            let graph_zone = MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph);
            let mut builder = SignatureBuilder_MachineSignature_MachineType::new(graph_zone, 1, 1);
            SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, MachineType::Uint32());
            SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Float64());
            let desc = Linkage::GetSimplifiedCDescriptor(
                graph_zone,
                SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder),
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kPure),
            );
            SetOncePointer::<Operator, *const Operator>::set(
                &raw mut (*this).ieee754_fp64_to_fp16_raw_bits_operator_,
                CommonOperatorBuilder::Call(MachineGraph::common(Self::jsgraph(this) as *const MachineGraph), desc),
            );
        }
        (*this).ieee754_fp64_to_fp16_raw_bits_operator_.get()
    }

    pub unsafe fn InsertChangeFloat16RawBitsToFloat64Fallback(this: *mut Self, node: *mut Node) -> *mut Node {
        // Replace the op directly if the underlying architecture has support.
        // On architectures that don't have fp16 support, Float16Array elements are
        // loaded as raw bits in a word16, converted to float32 in software, then
        // converted to float64.
        let float32_raw_bits = TFGraph::NewNode_Node_ptr_Node_ptr(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            Self::Ieee754Fp16RawBitsToFp32RawBitsOperator(this),
            Self::Ieee754Fp16RawBitsToFp32RawBitsCode(this),
            node,
        );
        Self::InsertChangeFloat32ToFloat64(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::BitcastInt32ToFloat32(Self::machine(this)),
                float32_raw_bits,
            ),
        )
    }

    pub unsafe fn InsertTruncateFloat64ToFloat16RawBitsFallback(this: *mut Self, node: *mut Node) -> *mut Node {
        // Use the op directly if the underlying architecture has support.
        // On architectures that don't have fp16 support, the input to be stored in
        // Float16Array elements are converted from float64 to float16 in software.
        TFGraph::NewNode_Node_ptr_Node_ptr(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            Self::Ieee754Fp64ToFp16RawBitsOperator(this),
            Self::Ieee754Fp64ToFp16RawBitsCode(this),
            node,
        )
    }

    pub unsafe fn InsertTypeOverrideForVerifier(this: *mut Self, type_: *const Type, mut node: *mut Node) -> *mut Node {
        if Self::verification_enabled(this) {
            node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::SLVerifierHint(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    std::ptr::null::<Operator>(),
                    &__Cr_optional_15d95::<Type>::__Cr_new_T_389_124fd(*type_),
                ),
                node,
            );
            SimplifiedLoweringVerifier::RecordHint((*this).verifier_, node);
        }
        node
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSHeapBroker::isolate((*this).broker_) }
}

/// Contains logic related to changing the representation of values for constants
/// and other nodes, as well as lowering Simplified->Machine operators.
/// Eagerly folds any representation changes for constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChanger {
    pub cache_: *const TypeCache,
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
    pub verifier_: *mut SimplifiedLoweringVerifier,
    /// If {true}, don't abort on a type error.
    pub testing_type_errors_: bool,
    /// Set when a type error is detected.
    pub type_error_: bool,
    pub ieee754_fp16_raw_bits_to_fp32_raw_bits_code_: SetOncePointer<Node, *mut Node>,
    pub ieee754_fp64_to_fp16_raw_bits_code_: SetOncePointer<Node, *mut Node>,
    pub ieee754_fp16_raw_bits_to_fp32_raw_bits_operator_: SetOncePointer<Operator, *const Operator>,
    pub ieee754_fp64_to_fp16_raw_bits_operator_: SetOncePointer<Operator, *const Operator>,
}

impl RepresentationChanger {
    #[inline]
    pub unsafe fn verification_enabled(this: *const Self) -> bool { !(*this).verifier_.is_null() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory(Self::isolate(this)) }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }

    #[inline]
    pub unsafe fn machine(this: *mut Self) -> *mut MachineOperatorBuilder {
        MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph)
    }
}
