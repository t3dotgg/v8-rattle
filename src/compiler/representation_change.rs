// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/representation-change.cc, src/compiler/representation-change.h

use crate::include::v8_internal::{is64, smi_values_are32_bits};
use crate::lib::optional::optional_3;
use crate::lib::ostream::print_str;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_implies, check_ne, fatal, unreachable, v8_fatal};
use crate::src::base::numerics::safe_conversions::{IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type};
use crate::src::base::numerics::safe_conversions_impl::{
    DstRangeRelationToSrcRangeImpl, DstRangeRelationToSrcRangeImplUnsigned,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{
    MachineRepresentation, MachineType, can_be_tagged_pointer, is_any_tagged, print_machine_representation,
};
use crate::src::codegen::signature::{MachineSignature, SignatureBuilder};
use crate::src::common::globals::{HOLE_NAN_INT64, MAX_ADDITIVE_SAFE_INTEGER_FEEDBACK, MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, TruncateKind};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{HeapObjectMatcher, NumberMatcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpEqualToF64, OpHash, OpHashF64, Operator, OperatorProperty, op_parameter};
use crate::src::compiler::simplified_lowering_verifier::SimplifiedLoweringVerifier;
use crate::src::compiler::simplified_operator::{CheckTaggedInputMode, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::{IdentifyZeros, Truncation, TruncationKind, TypeCheckKind, UseInfo};
use crate::src::copies::lib::math::signbit_f64;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_2;
use crate::src::heap::factory::Factory;
use crate::src::numbers::conversions::{double_to_float16, double_to_float32, double_to_int32, is_int32_double};
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::SetOncePointer;
use rt::{Place as _, Ptr, Text as _};

/// Contains logic related to changing the representation of values for constants
/// and other nodes, as well as lowering Simplified->machine operators.
/// Eagerly folds any representation changes for constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChanger {
    pub cache: Ptr<TypeCache>,
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
    pub verifier: Ptr<SimplifiedLoweringVerifier>,
    /// If {true}, don't abort on a type error.
    pub testing_type_errors: bool,
    /// Set when a type error is detected.
    pub type_error: bool,
    pub ieee754_fp16_raw_bits_to_fp32_raw_bits_code: SetOncePointer<Node>,
    pub ieee754_fp64_to_fp16_raw_bits_code: SetOncePointer<Node>,
    pub ieee754_fp16_raw_bits_to_fp32_raw_bits_operator: SetOncePointer<Operator>,
    pub ieee754_fp64_to_fp16_raw_bits_operator: SetOncePointer<Operator>,
}

impl RepresentationChanger {
    #[inline]
    pub unsafe fn verification_enabled(&self) -> bool { !self.verifier.is_null() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate().factory() }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }

    #[inline]
    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.jsgraph().machine() }
}

impl Truncation {
    /// Debug utilities.
    pub unsafe fn description(&self) -> Ptr<i8> {
        match self.kind() {
            TruncationKind::None => c"no-value-use".p(),
            TruncationKind::Bool => c"truncate-to-bool".p(),
            TruncationKind::Word32 => c"truncate-to-word32".p(),
            TruncationKind::Word64 => c"truncate-to-word64".p(),
            TruncationKind::OddballAndBigIntToNumber => match self.identify_zeros() {
                IdentifyZeros::IdentifyZeros => c"truncate-oddball&bigint-to-number (identify zeros)".p(),
                IdentifyZeros::DistinguishZeros => c"truncate-oddball&bigint-to-number (distinguish zeros)".p(),
            },
            TruncationKind::BooleanAndNullAndBigIntToNumber => match self.identify_zeros() {
                IdentifyZeros::IdentifyZeros => c"truncate-boolean&null&bigint-to-number (identify zeros)".p(),
                IdentifyZeros::DistinguishZeros => c"truncate-boolean&null&bigint-to-number (distinguish zeros)".p(),
            },
            TruncationKind::Any => match self.identify_zeros() {
                IdentifyZeros::IdentifyZeros => c"no-truncation (but identify zeros)".p(),
                IdentifyZeros::DistinguishZeros => c"no-truncation (but distinguish zeros)".p(),
            },
        }
    }

    // Partial order for truncations:
    //
    //               kAny <-------+
    //                 ^          |
    //                 |          |
    //  OddballAndBigIntToNumber |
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
    // TODO(jarin) We might consider making kBool < OddballAndBigIntToNumber.

    pub unsafe fn generalize_truncation_kind(rep1: TruncationKind, rep2: TruncationKind) -> TruncationKind {
        if Self::less_general(rep1, rep2) {
            return rep2;
        }
        if Self::less_general(rep2, rep1) {
            return rep1;
        }
        // Handle the generalization of float64-representable values.
        if Self::less_general(rep1, TruncationKind::OddballAndBigIntToNumber)
            && Self::less_general(rep2, TruncationKind::OddballAndBigIntToNumber)
        {
            return TruncationKind::OddballAndBigIntToNumber;
        }
        // Handle the generalization of any-representable values.
        if Self::less_general(rep1, TruncationKind::Any) && Self::less_general(rep2, TruncationKind::Any) {
            return TruncationKind::Any;
        }
        // All other combinations are illegal.
        fatal!(c"Tried to combine incompatible truncations")
    }

    pub unsafe fn generalize_identify_zeros(i1: IdentifyZeros, i2: IdentifyZeros) -> IdentifyZeros {
        if i1 == i2 { i1 } else { IdentifyZeros::DistinguishZeros }
    }

    pub unsafe fn less_general(rep1: TruncationKind, rep2: TruncationKind) -> bool {
        match rep1 {
            TruncationKind::None => true,
            TruncationKind::Bool => matches!(rep2, TruncationKind::Bool | TruncationKind::Any),
            TruncationKind::Word32 => matches!(
                rep2,
                TruncationKind::Word32
                    | TruncationKind::Word64
                    | TruncationKind::OddballAndBigIntToNumber
                    | TruncationKind::BooleanAndNullAndBigIntToNumber
                    | TruncationKind::Any
            ),
            TruncationKind::Word64 => matches!(
                rep2,
                TruncationKind::Word64
                    | TruncationKind::OddballAndBigIntToNumber
                    | TruncationKind::BooleanAndNullAndBigIntToNumber
                    | TruncationKind::Any
            ),
            TruncationKind::OddballAndBigIntToNumber => matches!(
                rep2,
                TruncationKind::OddballAndBigIntToNumber
                    | TruncationKind::BooleanAndNullAndBigIntToNumber
                    | TruncationKind::Any
            ),
            TruncationKind::BooleanAndNullAndBigIntToNumber => {
                matches!(rep2, TruncationKind::BooleanAndNullAndBigIntToNumber | TruncationKind::Any)
            }
            TruncationKind::Any => matches!(rep2, TruncationKind::Any),
        }
    }

    pub unsafe fn less_general_identify_zeros(i1: IdentifyZeros, i2: IdentifyZeros) -> bool {
        i1 == i2 || matches!(i1, IdentifyZeros::IdentifyZeros)
    }
}

pub unsafe fn is_word(rep: MachineRepresentation) -> bool {
    matches!(rep, MachineRepresentation::Word8 | MachineRepresentation::Word16 | MachineRepresentation::Word32)
}

pub unsafe fn type_check_is_bigint(type_check: TypeCheckKind) -> bool {
    matches!(type_check, TypeCheckKind::BigInt | TypeCheckKind::BigInt64)
}

impl RepresentationChanger {
    pub unsafe fn construct(
        &self,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
        verifier: Ptr<SimplifiedLoweringVerifier>,
    ) {
        self.m().cache = TypeCache::get();
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
        self.m().verifier = verifier;
        self.m().testing_type_errors = false;
        self.m().type_error = false;
        self.m().ieee754_fp16_raw_bits_to_fp32_raw_bits_code = SetOncePointer::<Node>::new();
        self.m().ieee754_fp64_to_fp16_raw_bits_code = SetOncePointer::<Node>::new();
        self.m().ieee754_fp16_raw_bits_to_fp32_raw_bits_operator = SetOncePointer::<Operator>::new();
        self.m().ieee754_fp64_to_fp16_raw_bits_operator = SetOncePointer::<Operator>::new();
    }

    /// Changes representation from {output_type} to {use_rep}. The {truncation}
    /// parameter is only used for checking - if the changer cannot figure
    /// out signedness for the word32->float64 conversion, then we check that the
    /// uses truncate to word32 (so they do not care about signedness).
    /// Changes representation from {output_rep} to {use_rep}. The {truncation}
    /// parameter is only used for checking - if the changer cannot figure
    /// out signedness for the word32->float64 conversion, then we check that the
    /// uses truncate to word32 (so they do not care about signedness).
    pub unsafe fn get_representation_for(
        &self,
        mut node: Ptr<Node>,
        mut output_rep: MachineRepresentation,
        output_type: Type,
        use_node: Ptr<Node>,
        use_info: UseInfo,
    ) -> Ptr<Node> {
        // We are currently not inserting conversions in machine graphs.
        // We might add that, though.
        rt::dcheck!(!!output_type.is_none() || !output_type.is(Type::machine()));
        if matches!(output_rep, MachineRepresentation::None) && !output_type.is_none() {
            // The output representation should be set if the type is inhabited (i.e.,
            // if the value is possible).
            return self.type_error(node, output_rep, output_type, use_info.representation());
        }
        if output_type.is(Type::bigint())
            && matches!(output_rep, MachineRepresentation::Word64)
            && !type_check_is_bigint(use_info.type_check())
        {
            // Rematerialize any truncated BigInt if user is not expecting a BigInt.
            if output_type.is(Type::unsigned_bigint64()) {
                node = self.insert_conversion(node, self.simplified().change_uint64_to_bigint(), use_node);
            } else {
                node = self.insert_conversion(node, self.simplified().change_int64_to_bigint(), use_node);
            }
            output_rep = MachineRepresentation::TaggedPointer;
        } else if matches!(output_rep, MachineRepresentation::Float16RawBits) {
            // Float16Array elements are loaded as raw bits in a word16 then converted
            // to float64, since architectures have spotty support for fp16.
            rt::dcheck!(output_type.is(Type::number()));
            if self.machine().change_float16_raw_bits_to_float64().is_supported() {
                node = self
                    .jsgraph()
                    .graph()
                    .new_node_with_node(self.machine().change_float16_raw_bits_to_float64().op(), node);
            } else {
                node = self.insert_change_float16_raw_bits_to_float64_fallback(node);
            }
            output_rep = MachineRepresentation::Float64;
        }
        // Handle the no-op shortcuts when no checking is necessary.
        // TODO(nicohartmann@, chromium:1077804): Ignoring {use_info.type_check()}
        // in case the representation already matches is not correct. For now,
        // this behavior is disabled only for TypeCheckKind::kBigInt, but should
        // be fixed for all other type checks.
        if matches!(use_info.type_check(), TypeCheckKind::None)
            || (!matches!(output_rep, MachineRepresentation::Word32)
                && (!matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger)
                    && !matches!(use_info.type_check(), TypeCheckKind::Unsigned64)
                    && !type_check_is_bigint(use_info.type_check())))
        {
            if use_info.representation() == output_rep {
                // Representations are the same. That's a no-op.
                return node;
            }
            if is_word(use_info.representation()) && is_word(output_rep) {
                // Both are words less than or equal to 32-bits.
                // Since loads of integers from memory implicitly sign or zero extend the
                // value to the full machine word size and stores implicitly truncate,
                // no representation change is necessary.
                return node;
            }
        }
        match use_info.representation() {
            MachineRepresentation::TaggedSigned => {
                self.get_tagged_signed_representation_for(node, output_rep, output_type, use_node, use_info)
            }
            MachineRepresentation::TaggedPointer => {
                self.get_tagged_pointer_representation_for(node, output_rep, output_type, use_node, use_info)
            }
            MachineRepresentation::Tagged => {
                self.get_tagged_representation_for(node, output_rep, output_type, use_info.truncation())
            }
            MachineRepresentation::Float16RawBits => {
                self.get_float16_raw_bits_representation_for(node, output_rep, output_type, use_node, use_info)
            }
            MachineRepresentation::Float32 => {
                self.get_float32_representation_for(node, output_rep, output_type, use_info.truncation())
            }
            MachineRepresentation::Float64 => {
                self.get_float64_representation_for(node, output_rep, output_type, use_node, use_info)
            }
            MachineRepresentation::Bit => self.get_bit_representation_for(node, output_rep, output_type),
            MachineRepresentation::Word8 | MachineRepresentation::Word16 | MachineRepresentation::Word32 => {
                self.get_word32_representation_for(node, output_rep, output_type, use_node, use_info)
            }
            // DCHECK(use_info.type_check() == TypeCheckKind::kNone || use_info.type_check() == TypeCheckKind::Signed64 ||
            //     use_info.type_check() == TypeCheckKind::Unsigned64 || use_info.type_check() ==
            //     TypeCheckKind::AdditiveSafeInteger || type_check_is_bigint(use_info.type_check()) || use_info.type_check()
            //     == TypeCheckKind::ArrayIndex);
            MachineRepresentation::Word64 => {
                self.get_word64_representation_for(node, output_rep, output_type, use_node, use_info)
            }
            MachineRepresentation::Simd128 | MachineRepresentation::Simd256 | MachineRepresentation::None => node,
            MachineRepresentation::Float16
            | MachineRepresentation::Compressed
            | MachineRepresentation::CompressedPointer
            | MachineRepresentation::SandboxedPointer
            | MachineRepresentation::ProtectedPointer
            | MachineRepresentation::TrustedPointer
            | MachineRepresentation::MapWord => unreachable!(),
        }
    }

    pub unsafe fn get_tagged_signed_representation_for(
        &self,
        mut node: Ptr<Node>,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: Ptr<Node>,
        use_info: UseInfo,
    ) -> Ptr<Node> {
        // Eagerly fold representation changes for constants.
        match node.opcode() {
            IrOpcodeValue::NumberConstant => {
                if output_type.is(Type::signed_small()) {
                    return node;
                }
            }
            _ => {}
        }
        // Select the correct X -> Tagged operator.
        let op: Ptr<Operator> = if output_type.is(Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return self
                .jsgraph()
                .graph()
                .new_node_with_node(self.jsgraph().common().dead_value(MachineRepresentation::TaggedSigned, 1), node);
        } else if is_word(output_rep) {
            if output_type.is(Type::signed31()) {
                self.simplified().change_int31_to_tagged_signed()
            } else if output_type.is(Type::signed32()) {
                if smi_values_are32_bits() {
                    self.simplified().change_int32_to_tagged()
                } else if matches!(use_info.type_check(), TypeCheckKind::SignedSmall) {
                    self.simplified().checked_int32_to_tagged_signed(use_info.feedback())
                } else {
                    return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedSigned);
                }
            } else if output_type.is(Type::unsigned32()) && matches!(use_info.type_check(), TypeCheckKind::SignedSmall)
            {
                self.simplified().checked_uint32_to_tagged_signed(use_info.feedback())
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedSigned);
            }
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if output_type.is(Type::signed31()) {
                // int64 -> int32 -> tagged signed
                node = self.insert_truncate_int64_to_int32(node);
                self.simplified().change_int31_to_tagged_signed()
            } else if output_type.is(Type::signed32()) && smi_values_are32_bits() {
                // int64 -> int32 -> tagged signed
                node = self.insert_truncate_int64_to_int32(node);
                self.simplified().change_int32_to_tagged()
            } else if matches!(use_info.type_check(), TypeCheckKind::SignedSmall) {
                if output_type.is(self.cache.positive_safe_integer) {
                    self.simplified().checked_uint64_to_tagged_signed(use_info.feedback())
                } else if output_type.is(self.cache.safe_integer) {
                    self.simplified().checked_int64_to_tagged_signed(use_info.feedback())
                } else {
                    return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedSigned);
                }
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedSigned);
            }
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            if output_type.is(Type::signed31()) {
                // float64 -> int32 -> tagged signed
                node = self.insert_change_float64_to_int32(node);
                self.simplified().change_int31_to_tagged_signed()
            } else if output_type.is(Type::signed32()) {
                // float64 -> int32 -> tagged signed
                node = self.insert_change_float64_to_int32(node);
                if smi_values_are32_bits() {
                    self.simplified().change_int32_to_tagged()
                } else if matches!(use_info.type_check(), TypeCheckKind::SignedSmall) {
                    self.simplified().checked_int32_to_tagged_signed(use_info.feedback())
                } else {
                    return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedSigned);
                }
            } else if output_type.is(Type::unsigned32()) && matches!(use_info.type_check(), TypeCheckKind::SignedSmall)
            {
                // float64 -> uint32 -> tagged signed
                node = self.insert_change_float64_to_uint32(node);
                self.simplified().checked_uint32_to_tagged_signed(use_info.feedback())
            } else if matches!(use_info.type_check(), TypeCheckKind::SignedSmall) {
                node = self.insert_checked_float64_to_int32(
                    node,
                    if output_type.maybe(Type::minus_zero()) {
                        CheckForMinusZeroMode::CheckForMinusZero
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                    use_info.feedback(),
                    use_node,
                );
                if smi_values_are32_bits() {
                    self.simplified().change_int32_to_tagged()
                } else {
                    self.simplified().checked_int32_to_tagged_signed(use_info.feedback())
                }
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedSigned);
            }
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            if matches!(use_info.type_check(), TypeCheckKind::SignedSmall) {
                node = self.insert_change_float32_to_float64(node);
                node = self.insert_checked_float64_to_int32(
                    node,
                    if output_type.maybe(Type::minus_zero()) {
                        CheckForMinusZeroMode::CheckForMinusZero
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                    use_info.feedback(),
                    use_node,
                );
                if smi_values_are32_bits() {
                    self.simplified().change_int32_to_tagged()
                } else {
                    self.simplified().checked_int32_to_tagged_signed(use_info.feedback())
                }
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedSigned);
            }
        } else if can_be_tagged_pointer(output_rep) {
            if matches!(use_info.type_check(), TypeCheckKind::SignedSmall) {
                self.simplified().checked_tagged_to_tagged_signed(use_info.feedback())
            } else if output_type.is(Type::signed_small()) {
                self.simplified().change_tagged_to_tagged_signed()
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedSigned);
            }
        } else if matches!(output_rep, MachineRepresentation::Bit) {
            if matches!(use_info.type_check(), TypeCheckKind::SignedSmall) {
                // TODO(turbofan): Consider adding a Bailout operator that just deopts.
                // Also use that for MachineRepresentation::POINTER case above.
                node = self.insert_change_bit_to_tagged(node);
                self.simplified().checked_tagged_to_tagged_signed(use_info.feedback())
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedSigned);
            }
        } else {
            return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedSigned);
        };
        self.insert_conversion(node, op, use_node)
    }

    pub unsafe fn get_tagged_pointer_representation_for(
        &self,
        mut node: Ptr<Node>,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: Ptr<Node>,
        use_info: UseInfo,
    ) -> Ptr<Node> {
        // Eagerly fold representation changes for constants.
        match node.opcode() {
            IrOpcodeValue::HeapConstant => 'switch: {
                if type_check_is_bigint(use_info.type_check()) {
                    break 'switch;
                }
                // No change necessary.
                return node;
            }
            IrOpcodeValue::Int32Constant | IrOpcodeValue::Float64Constant | IrOpcodeValue::Float32Constant => {
                unreachable!();
            }
            _ => {}
        }
        // Select the correct X -> tagged_pointer operator.
        if output_type.is(Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return self
                .jsgraph()
                .graph()
                .new_node_with_node(self.jsgraph().common().dead_value(MachineRepresentation::TaggedPointer, 1), node);
        }
        if type_check_is_bigint(use_info.type_check()) && !output_type.is(Type::bigint()) {
            // BigInt checks can only be performed on tagged representations. Note that
            // a corresponding check is inserted down below.
            if !can_be_tagged_pointer(output_rep) {
                let unreachable = self.insert_unconditional_deopt(
                    use_node,
                    DeoptimizeReason::NotABigInt,
                    Ptr::to(&mut FeedbackSource::new()),
                );
                return self.jsgraph().graph().new_node_with_node(
                    self.jsgraph().common().dead_value(MachineRepresentation::TaggedPointer, 1),
                    unreachable,
                );
            }
        }
        let mut op: Ptr<Operator>;
        if matches!(output_rep, MachineRepresentation::Bit) {
            if output_type.is(Type::boolean()) {
                op = self.simplified().change_bit_to_tagged();
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Tagged);
            }
        } else if is_word(output_rep) {
            if output_type.is(Type::unsigned32()) {
                // uint32 -> float64 -> tagged
                node = self.insert_change_uint32_to_float64(node);
            } else if output_type.is(Type::signed32()) {
                // int32 -> float64 -> tagged
                node = self.insert_change_int32_to_float64(node);
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedPointer);
            }
            op = self.simplified().change_float64_to_tagged_pointer();
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if output_type.is(self.cache.safe_integer) {
                // int64 -> float64 -> tagged pointer
                op = self.machine().change_int64_to_float64();
                node = self.jsgraph().graph().new_node_with_node(op, node);
                op = self.simplified().change_float64_to_tagged_pointer();
            } else if output_type.is(Type::signed_bigint64()) && matches!(use_info.type_check(), TypeCheckKind::BigInt)
            {
                // Non-kBigInt uses of Word64 BigInts are already rematerialized in
                // get_representation_for.
                op = self.simplified().change_int64_to_bigint();
            } else if output_type.is(Type::unsigned_bigint64())
                && matches!(use_info.type_check(), TypeCheckKind::BigInt)
            {
                op = self.simplified().change_uint64_to_bigint();
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedPointer);
            }
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            if output_type.is(Type::number()) {
                // float32 -> float64 -> tagged
                node = self.insert_change_float32_to_float64(node);
                op = self.simplified().change_float64_to_tagged_pointer();
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedPointer);
            }
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            if output_type.is(Type::number()) {
                // float64 -> tagged
                op = self.simplified().change_float64_to_tagged_pointer();
            } else if output_type.is(Type::number_or_undefined()) {
                // change_float64_or_undefined_to_tagged always produces a HeapNumber or
                // Undefined, never a Smi.
                op =
                    self.simplified().change_float64_or_undefined_to_tagged(if output_type.maybe(Type::minus_zero()) {
                        CheckForMinusZeroMode::CheckForMinusZero
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    });
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedPointer);
            }
        } else if is_any_tagged(output_rep) {
            if matches!(use_info.type_check(), TypeCheckKind::BigInt) {
                if output_type.is(Type::bigint()) {
                    rt::dcheck!(!matches!(output_rep, MachineRepresentation::TaggedSigned));
                    return node;
                }
                op = self.simplified().check_bigint(use_info.feedback());
            } else if matches!(use_info.type_check(), TypeCheckKind::BigInt64) {
                if output_type.is(Type::signed_bigint64()) {
                    rt::dcheck!(!matches!(output_rep, MachineRepresentation::TaggedSigned));
                    return node;
                }
                if !output_type.is(Type::bigint()) {
                    node = self.insert_conversion(node, self.simplified().check_bigint(use_info.feedback()), use_node);
                }
                op = self.simplified().checked_bigint_to_bigint64(use_info.feedback());
            } else if matches!(output_rep, MachineRepresentation::TaggedPointer)
                || !output_type.maybe(Type::signed_small())
            {
                rt::dcheck!(!matches!(output_rep, MachineRepresentation::TaggedSigned));
                return node;
            } else if !matches!(use_info.type_check(), TypeCheckKind::None) {
                rt::dcheck!(matches!(use_info.type_check(), TypeCheckKind::HeapObject));
                op = self.simplified().checked_tagged_to_tagged_pointer(use_info.feedback());
            } else {
                // Known-Smi inputs are folded to HeapNumber allocation by
                // SimplifiedOptimizationReducer::ReduceConvert.
                op = self.simplified().change_tagged_to_tagged_pointer();
            }
        } else {
            return self.type_error(node, output_rep, output_type, MachineRepresentation::TaggedPointer);
        }
        self.insert_conversion(node, op, use_node)
    }

    pub unsafe fn get_tagged_representation_for(
        &self,
        mut node: Ptr<Node>,
        output_rep: MachineRepresentation,
        output_type: Type,
        truncation: Truncation,
    ) -> Ptr<Node> {
        // Eagerly fold representation changes for constants.
        match node.opcode() {
            IrOpcodeValue::NumberConstant | IrOpcodeValue::HeapConstant => {
                // No change necessary.
                return node;
            }
            IrOpcodeValue::Int32Constant | IrOpcodeValue::Float64Constant | IrOpcodeValue::Float32Constant => {
                unreachable!();
            }
            _ => {}
        }
        if matches!(
            output_rep,
            MachineRepresentation::TaggedSigned | MachineRepresentation::TaggedPointer | MachineRepresentation::MapWord
        ) {
            // this is a no-op.
            return node;
        }
        // Select the correct X -> Tagged operator.
        let op: Ptr<Operator> = if output_type.is(Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return self
                .jsgraph()
                .graph()
                .new_node_with_node(self.jsgraph().common().dead_value(MachineRepresentation::Tagged, 1), node);
        } else if matches!(output_rep, MachineRepresentation::Bit) {
            if output_type.is(Type::boolean()) {
                self.simplified().change_bit_to_tagged()
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Tagged);
            }
        } else if is_word(output_rep) {
            if output_type.is(Type::signed31()) {
                self.simplified().change_int31_to_tagged_signed()
            } else if output_type.is(Type::signed32())
                || (output_type.is(Type::signed32_or_minus_zero()) && truncation.identifies_zero_and_minus_zero())
            {
                self.simplified().change_int32_to_tagged()
            } else if output_type.is(Type::unsigned32())
                || (output_type.is(Type::unsigned32_or_minus_zero()) && truncation.identifies_zero_and_minus_zero())
                || truncation.is_used_as_word32()
            {
                // Either the output is uint32 or the uses only care about the
                // low 32 bits (so we can pick uint32 safely).
                self.simplified().change_uint32_to_tagged()
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Tagged);
            }
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if output_type.is(Type::signed31()) {
                // int64 -> int32 -> tagged signed
                node = self.insert_truncate_int64_to_int32(node);
                self.simplified().change_int31_to_tagged_signed()
            } else if output_type.is(Type::signed32()) {
                // int64 -> int32 -> tagged
                node = self.insert_truncate_int64_to_int32(node);
                self.simplified().change_int32_to_tagged()
            } else if output_type.is(Type::unsigned32()) {
                // int64 -> uint32 -> tagged
                node = self.insert_truncate_int64_to_int32(node);
                self.simplified().change_uint32_to_tagged()
            } else if output_type.is(self.cache.positive_safe_integer) {
                // uint64 -> tagged
                self.simplified().change_uint64_to_tagged()
            } else if output_type.is(self.cache.safe_integer) {
                // int64 -> tagged
                self.simplified().change_int64_to_tagged()
            } else if output_type.is(Type::signed_bigint64()) {
                // int64 -> BigInt
                self.simplified().change_int64_to_bigint()
            } else if output_type.is(Type::unsigned_bigint64()) {
                // uint64 -> BigInt
                self.simplified().change_uint64_to_bigint()
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Tagged);
            }
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            // float32 -> float64 -> tagged
            node = self.insert_change_float32_to_float64(node);
            self.simplified().change_float64_to_tagged(if output_type.maybe(Type::minus_zero()) {
                CheckForMinusZeroMode::CheckForMinusZero
            } else {
                CheckForMinusZeroMode::DontCheckForMinusZero
            })
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            if output_type.is(Type::signed31()) {
                // float64 -> int32 -> tagged
                node = self.insert_change_float64_to_int32(node);
                self.simplified().change_int31_to_tagged_signed()
            } else if output_type.is(Type::signed32()) {
                // float64 -> int32 -> tagged
                node = self.insert_change_float64_to_int32(node);
                self.simplified().change_int32_to_tagged()
            } else if output_type.is(Type::unsigned32()) {
                // float64 -> uint32 -> tagged
                node = self.insert_change_float64_to_uint32(node);
                self.simplified().change_uint32_to_tagged()
            } else if output_type.is(Type::number())
                || (output_type.is(Type::number_or_oddball()) && truncation.truncates_oddball_and_bigint_to_number())
            {
                self.simplified().change_float64_to_tagged(if output_type.maybe(Type::minus_zero()) {
                    CheckForMinusZeroMode::CheckForMinusZero
                } else {
                    CheckForMinusZeroMode::DontCheckForMinusZero
                })
            } else if output_type.is(Type::number_or_undefined()) {
                self.simplified().change_float64_or_undefined_to_tagged(if output_type.maybe(Type::minus_zero()) {
                    CheckForMinusZeroMode::CheckForMinusZero
                } else {
                    CheckForMinusZeroMode::DontCheckForMinusZero
                })
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Tagged);
            }
        } else {
            return self.type_error(node, output_rep, output_type, MachineRepresentation::Tagged);
        };
        self.jsgraph().graph().new_node_with_node(op, node)
    }

    pub unsafe fn get_float16_raw_bits_representation_for(
        &self,
        mut node: Ptr<Node>,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: Ptr<Node>,
        use_info: UseInfo,
    ) -> Ptr<Node> {
        if !matches!(output_rep, MachineRepresentation::Float64) {
            node = self.get_float64_representation_for(node, output_rep, output_type, use_node, use_info);
        }
        // Eagerly fold representation changes for constants.
        match node.opcode() {
            IrOpcodeValue::Float64Constant => {
                return self.jsgraph().uint32_constant(double_to_float16(
                    op_parameter::<Float64, OpEqualTo<Float64>, OpHash<Float64>>(node.op()).get_scalar(),
                ) as u32);
            }
            IrOpcodeValue::NumberConstant | IrOpcodeValue::Int32Constant | IrOpcodeValue::Float32Constant => {
                unreachable!();
            }
            _ => {}
        }
        // This is an impossible value; it should not be used at runtime.
        if output_type.is(Type::none()) {
            return self.jsgraph().graph().new_node_with_node(
                self.jsgraph().common().dead_value(MachineRepresentation::Float16RawBits, 1),
                node,
            );
        }
        // Insert a float64 -> float16 node.
        if self.machine().truncate_float64_to_float16_raw_bits().is_supported() {
            self.jsgraph().graph().new_node_with_node(self.machine().truncate_float64_to_float16_raw_bits().op(), node)
        } else {
            self.insert_truncate_float64_to_float16_raw_bits_fallback(node)
        }
    }

    pub unsafe fn get_float32_representation_for(
        &self,
        mut node: Ptr<Node>,
        output_rep: MachineRepresentation,
        output_type: Type,
        truncation: Truncation,
    ) -> Ptr<Node> {
        // Eagerly fold representation changes for constants.
        match node.opcode() {
            IrOpcodeValue::NumberConstant => {
                return self
                    .jsgraph()
                    .float32_constant(double_to_float32(*op_parameter::<f64, OpEqualToF64, OpHashF64>(node.op())));
            }
            IrOpcodeValue::Int32Constant | IrOpcodeValue::Float64Constant | IrOpcodeValue::Float32Constant => {
                unreachable!();
            }
            _ => {}
        }
        // Select the correct X -> Float32 operator.
        let mut op: Ptr<Operator> = Ptr::null();
        if output_type.is(Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return self
                .jsgraph()
                .graph()
                .new_node_with_node(self.jsgraph().common().dead_value(MachineRepresentation::Float32, 1), node);
        } else if is_word(output_rep) {
            if output_type.is(Type::signed32()) {
                // int32 -> float64 -> float32
                op = self.machine().change_int32_to_float64();
                node = self.jsgraph().graph().new_node_with_node(op, node);
                op = self.machine().truncate_float64_to_float32();
            } else if output_type.is(Type::unsigned32()) || truncation.is_used_as_word32() {
                // Either the output is uint32 or the uses only care about the
                // low 32 bits (so we can pick uint32 safely).

                // uint32 -> float64 -> float32
                op = self.machine().change_uint32_to_float64();
                node = self.jsgraph().graph().new_node_with_node(op, node);
                op = self.machine().truncate_float64_to_float32();
            }
        } else if is_any_tagged(output_rep) {
            if output_type.is(Type::number_or_oddball()) {
                // tagged -> float64 -> float32
                if output_type.is(Type::number()) {
                    op = self.simplified().change_tagged_to_float64();
                } else {
                    op = self.simplified().truncate_tagged_to_float64();
                }
                node = self.jsgraph().graph().new_node_with_node(op, node);
                op = self.machine().truncate_float64_to_float32();
            }
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            op = self.machine().truncate_float64_to_float32();
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if output_type.is(self.cache.safe_integer) {
                // int64 -> float64 -> float32
                op = self.machine().change_int64_to_float64();
                node = self.jsgraph().graph().new_node_with_node(op, node);
                op = self.machine().truncate_float64_to_float32();
            }
        }
        if op.is_null() {
            return self.type_error(node, output_rep, output_type, MachineRepresentation::Float32);
        }
        self.jsgraph().graph().new_node_with_node(op, node)
    }

    pub unsafe fn get_float64_representation_for(
        &self,
        mut node: Ptr<Node>,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: Ptr<Node>,
        use_info: UseInfo,
    ) -> Ptr<Node> {
        let m = NumberMatcher::new(node);
        if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&m) {
            // BigInts are not used as number constants.
            rt::dcheck!(!type_check_is_bigint(use_info.type_check()));
            match use_info.type_check() {
                TypeCheckKind::None
                | TypeCheckKind::Number
                | TypeCheckKind::NumberOrBoolean
                | TypeCheckKind::NumberOrOddball => {
                    return self
                        .jsgraph()
                        .float64_constant(
                            *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&m),
                        );
                }
                TypeCheckKind::BigInt
                | TypeCheckKind::BigInt64
                | TypeCheckKind::HeapObject
                | TypeCheckKind::Signed32
                | TypeCheckKind::Signed64
                | TypeCheckKind::Unsigned64
                | TypeCheckKind::SignedSmall
                | TypeCheckKind::ArrayIndex
                | TypeCheckKind::AdditiveSafeInteger => {}
            }
        }
        let hm = HeapObjectMatcher::new(node);
        if hm.is(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(self.factory().the_hole_value()))) {
            return self.jsgraph().float64_constant_float64(Float64::from_bits(HOLE_NAN_INT64));
        }
        // Select the correct X -> Float64 operator.
        let mut op: Ptr<Operator> = Ptr::null();
        if output_type.is(Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return self
                .jsgraph()
                .graph()
                .new_node_with_node(self.jsgraph().common().dead_value(MachineRepresentation::Float64, 1), node);
        } else if is_word(output_rep) {
            if output_type.is(Type::signed32())
                || (output_type.is(Type::signed32_or_minus_zero())
                    && use_info.truncation().identifies_zero_and_minus_zero())
            {
                op = self.machine().change_int32_to_float64();
            } else if output_type.is(Type::unsigned32())
                || (output_type.is(Type::unsigned32_or_minus_zero())
                    && use_info.truncation().identifies_zero_and_minus_zero())
                || use_info.truncation().is_used_as_word32()
            {
                // Either the output is uint32 or the uses only care about the
                // low 32 bits (so we can pick uint32 safely).
                op = self.machine().change_uint32_to_float64();
            }
        } else if matches!(output_rep, MachineRepresentation::Bit) {
            check!(output_type.is(Type::boolean()), c"output_type.Is(Type::Boolean())");
            if use_info.truncation().truncates_oddball_and_bigint_to_number()
                || matches!(use_info.type_check(), TypeCheckKind::NumberOrBoolean)
                || matches!(use_info.type_check(), TypeCheckKind::NumberOrOddball)
            {
                op = self.machine().change_uint32_to_float64();
            } else {
                check_ne!(use_info.type_check());
                let unreachable = self.insert_unconditional_deopt(
                    use_node,
                    DeoptimizeReason::NotAHeapNumber,
                    Ptr::to(&mut FeedbackSource::new()),
                );
                return self.jsgraph().graph().new_node_with_node(
                    self.jsgraph().common().dead_value(MachineRepresentation::Float64, 1),
                    unreachable,
                );
            }
        } else if is_any_tagged(output_rep) {
            if output_type.is(Type::undefined()) {
                if matches!(use_info.type_check(), TypeCheckKind::NumberOrOddball)
                    || (matches!(use_info.type_check(), TypeCheckKind::None)
                        && use_info.truncation().truncates_oddball_and_bigint_to_number())
                {
                    return self.jsgraph().float64_constant(f64::NAN);
                } else if use_info.truncation().truncates_boolean_and_null_and_bigint_to_number() {
                    return self.jsgraph().float64_constant_float64(Float64::undefined_nan());
                } else {
                    rt::dcheck!(
                        matches!(use_info.type_check(), TypeCheckKind::None)
                            || matches!(use_info.type_check(), TypeCheckKind::Number)
                            || matches!(use_info.type_check(), TypeCheckKind::NumberOrBoolean)
                    );
                    let unreachable = self.insert_unconditional_deopt(
                        use_node,
                        if matches!(use_info.type_check(), TypeCheckKind::Number) {
                            DeoptimizeReason::NotANumber
                        } else {
                            DeoptimizeReason::NotANumberOrBoolean
                        },
                        Ptr::to(&mut FeedbackSource::new()),
                    );
                    return self.jsgraph().graph().new_node_with_node(
                        self.jsgraph().common().dead_value(MachineRepresentation::Float64, 1),
                        unreachable,
                    );
                }
            } else if matches!(output_rep, MachineRepresentation::TaggedSigned) {
                node = self.insert_change_tagged_signed_to_int32(node);
                op = self.machine().change_int32_to_float64();
            } else if output_type.is(Type::number()) {
                op = self.simplified().change_tagged_to_float64();
            } else if output_type.is(Type::number_or_oddball())
                && use_info.truncation().truncates_oddball_and_bigint_to_number()
            {
                // JavaScript 'null' is an Oddball that results in +0 when truncated to
                // Number. In a context like -0 == null, which must evaluate to false,
                // this truncation must not happen. For this reason we restrict this
                // case to when either the user explicitly requested a float (and thus
                // wants +0 if null is the input) or we know from the types that the
                // input can only be Number | Hole. The latter is necessary to handle
                // the operator check_float64_hole. We did not put in the type (Number |
                // Oddball \ Null) to discover more bugs related to this conversion via
                // crashes.
                op = self.simplified().truncate_tagged_to_float64();
            } else if output_type.is(Type::number_or_undefined())
                && use_info.truncation().truncates_boolean_and_null_and_bigint_to_number()
            {
                op = self.simplified().truncate_tagged_to_float64_preserve_undefined();
            } else if matches!(use_info.type_check(), TypeCheckKind::Number)
                || (matches!(use_info.type_check(), TypeCheckKind::NumberOrOddball)
                    && !output_type.maybe(Type::boolean_or_null_or_number()))
            {
                op = self.simplified().checked_tagged_to_float64(CheckTaggedInputMode::Number, use_info.feedback());
            } else if matches!(use_info.type_check(), TypeCheckKind::NumberOrBoolean) {
                op = self
                    .simplified()
                    .checked_tagged_to_float64(CheckTaggedInputMode::NumberOrBoolean, use_info.feedback());
            } else if matches!(use_info.type_check(), TypeCheckKind::NumberOrOddball) {
                op = self
                    .simplified()
                    .checked_tagged_to_float64(CheckTaggedInputMode::NumberOrOddball, use_info.feedback());
            } else if output_type.is(Type::union_(Type::signed_small(), Type::hole(), self.jsgraph().zone())) {
                op = self.simplified().change_smi_or_hole_to_float64();
            } else if output_type.is(Type::number_or_hole()) {
                op = self.simplified().change_number_or_hole_to_float64();
            }
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            op = self.machine().change_float32_to_float64();
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if output_type.is(self.cache.safe_integer) {
                op = self.machine().change_int64_to_float64();
            }
        }
        if op.is_null() {
            return self.type_error(node, output_rep, output_type, MachineRepresentation::Float64);
        }
        self.insert_conversion(node, op, use_node)
    }

    pub unsafe fn make_truncated_int32_constant(&self, value: f64) -> Ptr<Node> {
        self.jsgraph().int32_constant(double_to_int32(value))
    }

    pub unsafe fn insert_unconditional_deopt(
        &self,
        node: Ptr<Node>,
        reason: DeoptimizeReason,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Node> {
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        effect = self.jsgraph().graph().new_node_with_3_nodes(
            self.simplified().check_if(reason, feedback),
            self.jsgraph().int32_constant(0),
            effect,
            control,
        );
        effect = self.jsgraph().graph().new_node_with_2_nodes(self.jsgraph().common().unreachable(), effect, control);
        let unreachable = effect;
        NodeProperties::replace_effect_input(node, effect, 0);
        unreachable
    }

    pub unsafe fn get_word32_representation_for(
        &self,
        mut node: Ptr<Node>,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: Ptr<Node>,
        use_info: UseInfo,
    ) -> Ptr<Node> {
        // Eagerly fold representation changes for constants.
        match node.opcode() {
            IrOpcodeValue::Int32Constant
            | IrOpcodeValue::Int64Constant
            | IrOpcodeValue::Float32Constant
            | IrOpcodeValue::Float64Constant => {
                unreachable!();
            }
            IrOpcodeValue::NumberConstant => {
                let fv = *op_parameter::<f64, OpEqualToF64, OpHashF64>(node.op());
                if matches!(use_info.type_check(), TypeCheckKind::None)
                    || ((matches!(use_info.type_check(), TypeCheckKind::SignedSmall)
                        || matches!(use_info.type_check(), TypeCheckKind::Signed32)
                        || matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger)
                        || matches!(use_info.type_check(), TypeCheckKind::Number)
                        || matches!(use_info.type_check(), TypeCheckKind::NumberOrOddball)
                        || matches!(use_info.type_check(), TypeCheckKind::ArrayIndex))
                        && is_int32_double(fv))
                {
                    return self.insert_type_override_for_verifier(
                        Ptr::to(&mut NodeProperties::get_type(node)),
                        self.make_truncated_int32_constant(fv),
                    );
                }
            }
            _ => {}
        }
        // Select the correct X -> Word32 operator.
        let mut op: Ptr<Operator> = Ptr::null();
        if output_type.is(Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return self
                .jsgraph()
                .graph()
                .new_node_with_node(self.jsgraph().common().dead_value(MachineRepresentation::Word32, 1), node);
        } else if matches!(output_rep, MachineRepresentation::Bit) {
            check!(output_type.is(Type::boolean()), c"output_type.Is(Type::Boolean())");
            if use_info.truncation().is_used_as_word32() {
                return node;
            } else {
                check!(
                    Truncation::any(IdentifyZeros::IdentifyZeros, false).is_less_general_than(use_info.truncation()),
                    c"Truncation::Any(kIdentifyZeros) .IsLessGeneralThan(use_info.truncation())"
                );
                check_ne!(use_info.type_check());
                let _cmp = !matches!(use_info.type_check(), TypeCheckKind::NumberOrOddball);
                rt::check!(_cmp, v8_fatal, c"use_info.type_check() != TypeCheckKind::kNumberOrOddball");
                let unreachable = self.insert_unconditional_deopt(
                    use_node,
                    DeoptimizeReason::NotASmi,
                    Ptr::to(&mut FeedbackSource::new()),
                );
                return self.jsgraph().graph().new_node_with_node(
                    self.jsgraph().common().dead_value(MachineRepresentation::Word32, 1),
                    unreachable,
                );
            }
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            if output_type.is(Type::signed32()) {
                op = self.machine().change_float64_to_int32();
            } else if matches!(use_info.type_check(), TypeCheckKind::SignedSmall)
                || matches!(use_info.type_check(), TypeCheckKind::Signed32)
                || matches!(use_info.type_check(), TypeCheckKind::ArrayIndex)
            {
                op = self.simplified().checked_float64_to_int32(
                    if output_type.maybe(Type::minus_zero()) {
                        use_info.minus_zero_check()
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                    use_info.feedback(),
                );
            } else if output_type.is(Type::unsigned32()) {
                op = self.machine().change_float64_to_uint32();
            } else if use_info.truncation().is_used_as_word32() {
                if matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger) {
                    if output_type.is(self.cache.additive_safe_integer_feedback) {
                        op = self.machine().truncate_float64_to_word32();
                    } else {
                        op = self.simplified().checked_float64_to_additive_safe_integer(
                            if output_type.maybe(Type::minus_zero()) {
                                use_info.minus_zero_check()
                            } else {
                                CheckForMinusZeroMode::DontCheckForMinusZero
                            },
                            use_info.feedback(),
                        );
                        node = self.insert_conversion(node, op, use_node);
                        op = self.machine().truncate_int64_to_int32();
                    }
                } else {
                    op = self.machine().truncate_float64_to_word32();
                }
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Word32);
            }
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            node = self.insert_change_float32_to_float64(node); // float32 -> float64 -> int32
            if output_type.is(Type::signed32()) {
                op = self.machine().change_float64_to_int32();
            } else if matches!(use_info.type_check(), TypeCheckKind::SignedSmall)
                || matches!(use_info.type_check(), TypeCheckKind::Signed32)
                || matches!(use_info.type_check(), TypeCheckKind::ArrayIndex)
            {
                op = self.simplified().checked_float64_to_int32(
                    if output_type.maybe(Type::minus_zero()) {
                        use_info.minus_zero_check()
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                    use_info.feedback(),
                );
            } else if output_type.is(Type::unsigned32()) {
                op = self.machine().change_float64_to_uint32();
            } else if use_info.truncation().is_used_as_word32() {
                if matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger) {
                    if output_type.is(self.cache.additive_safe_integer_feedback) {
                        op = self.machine().truncate_float64_to_word32();
                    } else {
                        op = self.simplified().checked_float64_to_additive_safe_integer(
                            if output_type.maybe(Type::minus_zero()) {
                                use_info.minus_zero_check()
                            } else {
                                CheckForMinusZeroMode::DontCheckForMinusZero
                            },
                            use_info.feedback(),
                        );
                        node = self.insert_conversion(node, op, use_node);
                        op = self.machine().truncate_int64_to_int32();
                    }
                } else {
                    op = self.machine().truncate_float64_to_word32();
                }
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Word32);
            }
        } else if is_any_tagged(output_rep) {
            if matches!(output_rep, MachineRepresentation::TaggedSigned) && output_type.is(Type::signed_small()) {
                op = self.simplified().change_tagged_signed_to_int32();
            } else if output_type.is(Type::signed32()) {
                op = self.simplified().change_tagged_to_int32();
            } else if matches!(use_info.type_check(), TypeCheckKind::SignedSmall) {
                op = self.simplified().checked_tagged_signed_to_int32(use_info.feedback());
            } else if matches!(use_info.type_check(), TypeCheckKind::Signed32) {
                op = self.simplified().checked_tagged_to_int32(
                    if output_type.maybe(Type::minus_zero()) {
                        use_info.minus_zero_check()
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                    use_info.feedback(),
                );
            } else if matches!(use_info.type_check(), TypeCheckKind::ArrayIndex) {
                op = self.simplified().checked_tagged_to_array_index(use_info.feedback());
            } else if output_type.is(Type::unsigned32()) {
                op = self.simplified().change_tagged_to_uint32();
            } else if matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger) {
                op = self
                    .simplified()
                    .checked_truncate_tagged_to_word32(CheckTaggedInputMode::AdditiveSafeInteger, use_info.feedback());
            } else if use_info.truncation().is_used_as_word32() {
                if matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger) {
                    if output_type.is(self.cache.additive_safe_integer_feedback) {
                        op = self.simplified().truncate_number_or_oddball_to_word32();
                    } else {
                        op = self.simplified().checked_truncate_tagged_to_word32(
                            CheckTaggedInputMode::AdditiveSafeInteger,
                            use_info.feedback(),
                        );
                    }
                } else if output_type.is(Type::number_or_oddball()) {
                    op = self.simplified().truncate_number_or_oddball_to_word32();
                } else if matches!(use_info.type_check(), TypeCheckKind::Number) {
                    op = self
                        .simplified()
                        .checked_truncate_tagged_to_word32(CheckTaggedInputMode::Number, use_info.feedback());
                } else if matches!(use_info.type_check(), TypeCheckKind::NumberOrOddball) {
                    op = self
                        .simplified()
                        .checked_truncate_tagged_to_word32(CheckTaggedInputMode::NumberOrOddball, use_info.feedback());
                } else if output_type.is(Type::union_(Type::signed_small(), Type::hole(), self.jsgraph().zone())) {
                    op = self.simplified().truncate_smi_or_hole_to_word32();
                } else if output_type.is(Type::number_or_oddball_or_hole()) {
                    op = self.simplified().truncate_number_or_oddball_or_hole_to_word32();
                } else {
                    return self.type_error(node, output_rep, output_type, MachineRepresentation::Word32);
                }
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Word32);
            }
        } else if matches!(output_rep, MachineRepresentation::Word32) {
            // Only the checked case should get here, the non-checked case is
            // handled in get_representation_for.
            if matches!(use_info.type_check(), TypeCheckKind::SignedSmall)
                || matches!(use_info.type_check(), TypeCheckKind::Signed32)
                || matches!(use_info.type_check(), TypeCheckKind::ArrayIndex)
            {
                let identify_zeros = use_info.truncation().identifies_zero_and_minus_zero();
                if output_type.is(Type::signed32())
                    || (identify_zeros && output_type.is(Type::signed32_or_minus_zero()))
                {
                    return node;
                } else if output_type.is(Type::unsigned32())
                    || (identify_zeros && output_type.is(Type::unsigned32_or_minus_zero()))
                {
                    op = self.simplified().checked_uint32_to_int32(use_info.feedback());
                } else {
                    return self.type_error(node, output_rep, output_type, MachineRepresentation::Word32);
                }
            } else if matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger)
                || matches!(use_info.type_check(), TypeCheckKind::Number)
                || matches!(use_info.type_check(), TypeCheckKind::NumberOrOddball)
            {
                return node;
            }
        } else if matches!(output_rep, MachineRepresentation::Word8 | MachineRepresentation::Word16) {
            rt::dcheck!(matches!(use_info.representation(), MachineRepresentation::Word32));
            rt::dcheck!(
                matches!(use_info.type_check(), TypeCheckKind::SignedSmall)
                    || matches!(use_info.type_check(), TypeCheckKind::Signed32)
                    || matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger)
            );
            return node;
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if output_type.is(Type::signed32())
                || (output_type.is(Type::unsigned32()) && matches!(use_info.type_check(), TypeCheckKind::None))
                || (output_type.is(self.cache.safe_integer) && use_info.truncation().is_used_as_word32())
            {
                op = self.machine().truncate_int64_to_int32();
            } else if matches!(use_info.type_check(), TypeCheckKind::SignedSmall)
                || matches!(use_info.type_check(), TypeCheckKind::Signed32)
                || matches!(use_info.type_check(), TypeCheckKind::ArrayIndex)
            {
                if output_type.is(self.cache.positive_safe_integer) {
                    op = self.simplified().checked_uint64_to_int32(use_info.feedback());
                } else if output_type.is(self.cache.safe_integer) {
                    op = self.simplified().checked_int64_to_int32(use_info.feedback());
                } else {
                    return self.type_error(node, output_rep, output_type, MachineRepresentation::Word32);
                }
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Word32);
            }
        }
        if op.is_null() {
            return self.type_error(node, output_rep, output_type, MachineRepresentation::Word32);
        }
        self.insert_conversion(node, op, use_node)
    }

    pub unsafe fn insert_conversion(&self, node: Ptr<Node>, op: Ptr<Operator>, use_node: Ptr<Node>) -> Ptr<Node> {
        if op.control_input_count() > 0 {
            // If the operator can deoptimize (which means it has control
            // input), we need to connect it to the effect and control chains.
            let effect = NodeProperties::get_effect_input(use_node, 0);
            let control = NodeProperties::get_control_input(use_node, 0);
            let conversion = self.jsgraph().graph().new_node_with_3_nodes(op, node, effect, control);
            NodeProperties::replace_effect_input(use_node, conversion, 0);
            return conversion;
        }
        self.jsgraph().graph().new_node_with_node(op, node)
    }

    pub unsafe fn get_bit_representation_for(
        &self,
        mut node: Ptr<Node>,
        output_rep: MachineRepresentation,
        output_type: Type,
    ) -> Ptr<Node> {
        // Eagerly fold representation changes for constants.
        match node.opcode() {
            IrOpcodeValue::HeapConstant => {
                let m = HeapObjectMatcher::new(node);
                if m.is(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(self.factory().false_value()))) {
                    return self.insert_type_override_for_verifier(
                        Ptr::to(&mut Type::constant_js_heap_broker_object_ref(
                            self.broker,
                            self.broker.false_value().base,
                            self.jsgraph().zone(),
                        )),
                        self.jsgraph().int32_constant(0),
                    );
                } else if m.is(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(self.factory().true_value()))) {
                    return self.insert_type_override_for_verifier(
                        Ptr::to(&mut Type::constant_js_heap_broker_object_ref(
                            self.broker,
                            self.broker.true_value().base,
                            self.jsgraph().zone(),
                        )),
                        self.jsgraph().int32_constant(1),
                    );
                }
            }
            _ => {}
        }
        // Select the correct X -> Bit operator.
        let op: Ptr<Operator> = if output_type.is(Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return self
                .jsgraph()
                .graph()
                .new_node_with_node(self.jsgraph().common().dead_value(MachineRepresentation::Bit, 1), node);
        } else if matches!(output_rep, MachineRepresentation::Tagged | MachineRepresentation::TaggedPointer) {
            if output_type.is(Type::boolean_or_null_or_undefined()) {
                // true is the only trueish Oddball.
                self.simplified().change_tagged_to_bit()
            } else if matches!(output_rep, MachineRepresentation::Tagged) && output_type.maybe(Type::signed_small()) {
                self.simplified().truncate_tagged_to_bit()
            } else {
                // The {output_type} either doesn't include the Smi range,
                // or the {output_rep} is known to be tagged_pointer.
                self.simplified().truncate_tagged_pointer_to_bit()
            }
        } else if matches!(output_rep, MachineRepresentation::TaggedSigned) {
            node = self.jsgraph().graph().new_node_with_2_nodes(
                self.machine().word32_equal(),
                node,
                self.jsgraph().int32_constant(0),
            );
            return self.jsgraph().graph().new_node_with_2_nodes(
                self.machine().word32_equal(),
                node,
                self.jsgraph().int32_constant(0),
            );
        } else if is_word(output_rep) {
            node = self.jsgraph().graph().new_node_with_2_nodes(
                self.machine().word32_equal(),
                node,
                self.jsgraph().int32_constant(0),
            );
            return self.jsgraph().graph().new_node_with_2_nodes(
                self.machine().word32_equal(),
                node,
                self.jsgraph().int32_constant(0),
            );
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            node = self.jsgraph().graph().new_node_with_2_nodes(
                self.machine().word64_equal(),
                node,
                self.jsgraph().int64_constant(0),
            );
            return self.jsgraph().graph().new_node_with_2_nodes(
                self.machine().word32_equal(),
                node,
                self.jsgraph().int32_constant(0),
            );
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            node = self.jsgraph().graph().new_node_with_node(self.machine().float32_abs(), node);
            return self.jsgraph().graph().new_node_with_2_nodes(
                self.machine().float32_less_than(),
                self.jsgraph().float32_constant(0.0f64 as f32),
                node,
            );
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            node = self.jsgraph().graph().new_node_with_node(self.machine().float64_abs(), node);
            return self.jsgraph().graph().new_node_with_2_nodes(
                self.machine().float64_less_than(),
                self.jsgraph().float64_constant(0.0),
                node,
            );
        } else {
            return self.type_error(node, output_rep, output_type, MachineRepresentation::Bit);
        };
        self.jsgraph().graph().new_node_with_node(op, node)
    }

    pub unsafe fn get_word64_representation_for(
        &self,
        mut node: Ptr<Node>,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: Ptr<Node>,
        use_info: UseInfo,
    ) -> Ptr<Node> {
        // Eagerly fold representation changes for constants.
        match node.opcode() {
            IrOpcodeValue::Int32Constant
            | IrOpcodeValue::Int64Constant
            | IrOpcodeValue::Float32Constant
            | IrOpcodeValue::Float64Constant => {
                unreachable!();
            }
            IrOpcodeValue::NumberConstant => 'switch: {
                if !type_check_is_bigint(use_info.type_check()) {
                    let fv = *op_parameter::<f64, OpEqualToF64, OpHashF64>(node.op());
                    if matches!(use_info.type_check(), TypeCheckKind::Unsigned64) {
                        if is_value_in_range_for_numeric_type::<
                            _,
                            { IS_SUPPORTED },
                            IsValueInRangeFastOp<usize, f64>,
                            _,
                            DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
                        >(fv)
                        {
                            let uv: usize = rt::f64_to_usize(fv);
                            if uv as f64 == fv {
                                if uv == 0
                                    && signbit_f64(fv)
                                    && matches!(use_info.minus_zero_check(), CheckForMinusZeroMode::CheckForMinusZero)
                                {
                                    break 'switch;
                                }
                                return self.insert_type_override_for_verifier(
                                    Ptr::to(&mut NodeProperties::get_type(node)),
                                    self.jsgraph().uint64_constant(uv),
                                );
                            }
                        }
                        break 'switch;
                    }
                    if is_value_in_range_for_numeric_type::<
                        _,
                        { IS_SUPPORTED },
                        IsValueInRangeFastOp<isize, f64>,
                        _,
                        DstRangeRelationToSrcRangeImpl<isize, f64>,
                    >(fv)
                    {
                        let iv: isize = rt::f64_to_isize(fv);
                        if iv as f64 == fv {
                            if matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger) {
                                if iv < MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK
                                    || MAX_ADDITIVE_SAFE_INTEGER_FEEDBACK < iv
                                    || (iv == 0 && signbit_f64(fv))
                                {
                                    let unreachable = self.insert_unconditional_deopt(
                                        use_node,
                                        DeoptimizeReason::NotAdditiveSafeInteger,
                                        use_info.feedback(),
                                    );
                                    return self.jsgraph().graph().new_node_with_node(
                                        self.jsgraph().common().dead_value(MachineRepresentation::Word64, 1),
                                        unreachable,
                                    );
                                }
                            }
                            return self.insert_type_override_for_verifier(
                                Ptr::to(&mut NodeProperties::get_type(node)),
                                self.jsgraph().int64_constant(iv),
                            );
                        }
                    }
                }
            }
            IrOpcodeValue::HeapConstant => {
                let m = HeapObjectMatcher::new(node);
                if m.has_resolved_value()
                    && m.ref_(self.broker).is_bigint()
                    && (is64() && use_info.truncation().is_used_as_word64())
                {
                    let bigint = m.ref_(self.broker).as_bigint();
                    return self.insert_type_override_for_verifier(
                        Ptr::to(&mut NodeProperties::get_type(node)),
                        self.jsgraph().int64_constant(bigint.as_uint64() as isize),
                    );
                }
            }
            _ => {}
        }
        if type_check_is_bigint(use_info.type_check()) {
            // BigInts are only represented as tagged pointer and word64.
            if !can_be_tagged_pointer(output_rep) && !matches!(output_rep, MachineRepresentation::Word64) {
                rt::dcheck!(!output_type.equals(Type::bigint()));
                let unreachable =
                    self.insert_unconditional_deopt(use_node, DeoptimizeReason::NotABigInt, use_info.feedback());
                return self.jsgraph().graph().new_node_with_node(
                    self.jsgraph().common().dead_value(MachineRepresentation::Word64, 1),
                    unreachable,
                );
            }
        }
        // Select the correct X -> Word64 operator.
        let op: Ptr<Operator> = if output_type.is(Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return self
                .jsgraph()
                .graph()
                .new_node_with_node(self.jsgraph().common().dead_value(MachineRepresentation::Word64, 1), node);
        } else if matches!(output_rep, MachineRepresentation::Bit) {
            check!(output_type.is(Type::boolean()), c"output_type.Is(Type::Boolean())");
            check_ne!(use_info.type_check());
            let _cmp = !matches!(use_info.type_check(), TypeCheckKind::NumberOrOddball);
            rt::check!(_cmp, v8_fatal, c"use_info.type_check() != TypeCheckKind::kNumberOrOddball");
            let _cmp = !matches!(use_info.type_check(), TypeCheckKind::BigInt);
            rt::check!(_cmp, v8_fatal, c"use_info.type_check() != TypeCheckKind::kBigInt");
            let _cmp = !matches!(use_info.type_check(), TypeCheckKind::BigInt64);
            rt::check!(_cmp, v8_fatal, c"use_info.type_check() != TypeCheckKind::kBigInt64");
            let unreachable = self.insert_unconditional_deopt(
                use_node,
                DeoptimizeReason::NotASmi,
                Ptr::to(&mut FeedbackSource::new()),
            );
            return self
                .jsgraph()
                .graph()
                .new_node_with_node(self.jsgraph().common().dead_value(MachineRepresentation::Word64, 1), unreachable);
        } else if is_word(output_rep) {
            if output_type.is(Type::unsigned32_or_minus_zero()) {
                // uint32 -> uint64
                check_implies!(
                    output_type.maybe(Type::minus_zero()),
                    use_info.truncation().identifies_zero_and_minus_zero(),
                    c"output_type.Maybe(Type::MinusZero()) implies use_info.truncation().IdentifiesZeroAndMinusZero()"
                );
                self.machine().change_uint32_to_uint64()
            } else if output_type.is(Type::signed32_or_minus_zero()) {
                check_implies!(
                    output_type.maybe(Type::minus_zero()),
                    use_info.truncation().identifies_zero_and_minus_zero(),
                    c"output_type.Maybe(Type::MinusZero()) implies use_info.truncation().IdentifiesZeroAndMinusZero()"
                );
                if matches!(use_info.type_check(), TypeCheckKind::Unsigned64) {
                    self.simplified().checked_int32_to_uint64(use_info.feedback())
                } else {
                    self.machine().change_int32_to_int64()
                }
            } else if matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger) {
                // If it is a word representation, but not word32 type, then it is not an
                // integer.
                let unreachable = self.insert_unconditional_deopt(
                    use_node,
                    DeoptimizeReason::NotAdditiveSafeInteger,
                    use_info.feedback(),
                );
                return self
                    .jsgraph()
                    .graph()
                    .new_node_with_node(self.jsgraph().common().dead_value(output_rep, 1), unreachable);
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            node = self.insert_change_float32_to_float64(node);
            if matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger) {
                if output_type.is(self.cache.additive_safe_integer_feedback) {
                    self.machine().change_float64_to_int64()
                } else {
                    self.simplified().checked_float64_to_additive_safe_integer(
                        if output_type.maybe(Type::minus_zero()) {
                            use_info.minus_zero_check()
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        use_info.feedback(),
                    )
                }
            } else if matches!(use_info.type_check(), TypeCheckKind::Signed64)
                || matches!(use_info.type_check(), TypeCheckKind::ArrayIndex)
            {
                if output_type.is(self.cache.double_representable_int64) {
                    self.machine().change_float64_to_int64()
                } else if output_type.is(self.cache.double_representable_int64_or_minus_zero)
                    && use_info.truncation().identifies_zero_and_minus_zero()
                {
                    self.machine().truncate_float64_to_int64(TruncateKind::ArchitectureDefault)
                } else {
                    self.simplified().checked_float64_to_int64(
                        if output_type.maybe(Type::minus_zero()) {
                            use_info.minus_zero_check()
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        use_info.feedback(),
                    )
                }
            } else if matches!(use_info.type_check(), TypeCheckKind::Unsigned64) {
                if output_type.is(self.cache.double_representable_uint64) {
                    self.machine().change_float64_to_uint64()
                } else {
                    self.simplified().checked_float64_to_uint64(
                        if output_type.maybe(Type::minus_zero()) {
                            use_info.minus_zero_check()
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        use_info.feedback(),
                    )
                }
            } else if output_type.is(self.cache.double_representable_int64) {
                self.machine().change_float64_to_int64()
            } else if output_type.is(self.cache.double_representable_int64_or_minus_zero)
                && use_info.truncation().identifies_zero_and_minus_zero()
            {
                self.machine().truncate_float64_to_int64(TruncateKind::ArchitectureDefault)
            } else if output_type.is(self.cache.double_representable_uint64) {
                self.machine().change_float64_to_uint64()
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            if matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger) {
                if output_type.is(self.cache.additive_safe_integer_feedback) {
                    self.machine().change_float64_to_int64()
                } else {
                    self.simplified().checked_float64_to_additive_safe_integer(
                        if output_type.maybe(Type::minus_zero()) {
                            use_info.minus_zero_check()
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        use_info.feedback(),
                    )
                }
            } else if matches!(use_info.type_check(), TypeCheckKind::Signed64)
                || matches!(use_info.type_check(), TypeCheckKind::ArrayIndex)
            {
                if output_type.is(self.cache.double_representable_int64) {
                    self.machine().change_float64_to_int64()
                } else if output_type.is(self.cache.double_representable_int64_or_minus_zero)
                    && use_info.truncation().identifies_zero_and_minus_zero()
                {
                    self.machine().truncate_float64_to_int64(TruncateKind::ArchitectureDefault)
                } else {
                    self.simplified().checked_float64_to_int64(
                        if output_type.maybe(Type::minus_zero()) {
                            use_info.minus_zero_check()
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        use_info.feedback(),
                    )
                }
            } else if matches!(use_info.type_check(), TypeCheckKind::Unsigned64) {
                if output_type.is(self.cache.double_representable_uint64) {
                    self.machine().change_float64_to_uint64()
                } else {
                    self.simplified().checked_float64_to_uint64(
                        if output_type.maybe(Type::minus_zero()) {
                            use_info.minus_zero_check()
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        use_info.feedback(),
                    )
                }
            } else if output_type.is(self.cache.double_representable_int64) {
                self.machine().change_float64_to_int64()
            } else if output_type.is(self.cache.double_representable_int64_or_minus_zero)
                && use_info.truncation().identifies_zero_and_minus_zero()
            {
                self.machine().truncate_float64_to_int64(TruncateKind::ArchitectureDefault)
            } else if output_type.is(self.cache.double_representable_uint64) {
                self.machine().change_float64_to_uint64()
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else if matches!(output_rep, MachineRepresentation::TaggedSigned) {
            if output_type.is(Type::signed_small()) {
                if output_type.is_range() && output_type.as_range().min() >= 0.0 {
                    node = self.insert_change_tagged_signed_to_int32(node);
                    self.machine().change_uint32_to_uint64()
                } else if matches!(use_info.type_check(), TypeCheckKind::Unsigned64) {
                    node = self.insert_change_tagged_signed_to_int32(node);
                    self.simplified().checked_int32_to_uint64(use_info.feedback())
                } else {
                    self.simplified().change_tagged_signed_to_int64()
                }
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else if is_any_tagged(output_rep)
            && ((is64()
                && use_info.truncation().is_used_as_word64()
                && (matches!(use_info.type_check(), TypeCheckKind::BigInt) || output_type.is(Type::bigint())))
                || matches!(use_info.type_check(), TypeCheckKind::BigInt64))
        {
            node = self.get_tagged_pointer_representation_for(node, output_rep, output_type, use_node, use_info);
            self.simplified().truncate_bigint_to_word64()
        } else if can_be_tagged_pointer(output_rep) {
            if matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger) {
                if output_type.is(self.cache.additive_safe_integer_feedback) {
                    self.simplified().change_tagged_to_int64()
                } else {
                    self.simplified().checked_tagged_to_additive_safe_integer(
                        if output_type.maybe(Type::minus_zero()) {
                            use_info.minus_zero_check()
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        use_info.feedback(),
                    )
                }
            } else if matches!(use_info.type_check(), TypeCheckKind::Signed64) {
                if output_type.is(self.cache.double_representable_int64) {
                    self.simplified().change_tagged_to_int64()
                } else if output_type.is(self.cache.double_representable_int64_or_minus_zero)
                    && use_info.truncation().identifies_zero_and_minus_zero()
                {
                    node = self.insert_change_tagged_to_float64(node);
                    self.machine().truncate_float64_to_int64(TruncateKind::ArchitectureDefault)
                } else {
                    self.simplified().checked_tagged_to_int64(
                        if output_type.maybe(Type::minus_zero()) {
                            use_info.minus_zero_check()
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        use_info.feedback(),
                    )
                }
            } else if matches!(use_info.type_check(), TypeCheckKind::Unsigned64) {
                self.simplified().checked_tagged_to_uint64(
                    if output_type.maybe(Type::minus_zero()) {
                        use_info.minus_zero_check()
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                    use_info.feedback(),
                )
            } else if matches!(use_info.type_check(), TypeCheckKind::ArrayIndex) {
                self.simplified().checked_tagged_to_array_index(use_info.feedback())
            } else if output_type.is(self.cache.double_representable_int64) {
                self.simplified().change_tagged_to_int64()
            } else if output_type.is(self.cache.double_representable_int64_or_minus_zero)
                && use_info.truncation().identifies_zero_and_minus_zero()
            {
                node = self.insert_change_tagged_to_float64(node);
                self.machine().truncate_float64_to_int64(TruncateKind::ArchitectureDefault)
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if matches!(use_info.type_check(), TypeCheckKind::AdditiveSafeInteger) {
                if output_type.is(self.cache.additive_safe_integer_feedback) {
                    return node;
                } else {
                    self.simplified().checked_int64_to_additive_safe_integer(use_info.feedback())
                }
            } else if matches!(use_info.type_check(), TypeCheckKind::Unsigned64) {
                self.simplified().checked_int64_to_uint64(use_info.feedback())
            } else if type_check_is_bigint(use_info.type_check()) {
                if output_type.is(Type::unsigned_bigint64()) && matches!(use_info.type_check(), TypeCheckKind::BigInt64)
                {
                    self.simplified().checked_uint64_to_int64(use_info.feedback())
                } else if (output_type.is(Type::bigint()) && matches!(use_info.type_check(), TypeCheckKind::BigInt))
                    || (output_type.is(Type::signed_bigint64())
                        && matches!(use_info.type_check(), TypeCheckKind::BigInt64))
                {
                    return node;
                } else {
                    rt::dcheck!(
                        output_type.ne(Type::bigint()) || !matches!(use_info.type_check(), TypeCheckKind::BigInt64)
                    );
                    let unreachable =
                        self.insert_unconditional_deopt(use_node, DeoptimizeReason::NotABigInt, use_info.feedback());
                    return self.jsgraph().graph().new_node_with_node(
                        self.jsgraph().common().dead_value(MachineRepresentation::Word64, 1),
                        unreachable,
                    );
                }
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else if matches!(output_rep, MachineRepresentation::SandboxedPointer) {
            if output_type.is(Type::sandboxed_pointer()) {
                return node;
            } else {
                return self.type_error(node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else {
            return self.type_error(node, output_rep, output_type, MachineRepresentation::Word64);
        };
        self.insert_conversion(node, op, use_node)
    }

    pub unsafe fn int32_operator_for(&self, opcode: IrOpcodeValue) -> Ptr<Operator> {
        match opcode {
            // Fall through.
            IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeSmallIntegerAdd
            | IrOpcodeValue::NumberAdd => self.machine().int32_add(),
            // Fall through.
            IrOpcodeValue::SpeculativeNumberSubtract
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeSmallIntegerSubtract
            | IrOpcodeValue::NumberSubtract => self.machine().int32_sub(),
            IrOpcodeValue::SpeculativeNumberMultiply | IrOpcodeValue::NumberMultiply => self.machine().int32_mul(),
            IrOpcodeValue::SpeculativeNumberDivide | IrOpcodeValue::NumberDivide => self.machine().int32_div(),
            IrOpcodeValue::SpeculativeNumberModulus | IrOpcodeValue::NumberModulus => self.machine().int32_mod(),
            // Fall through.
            IrOpcodeValue::SpeculativeNumberBitwiseOr | IrOpcodeValue::NumberBitwiseOr => self.machine().word32_or(),
            // Fall through.
            IrOpcodeValue::SpeculativeNumberBitwiseXor | IrOpcodeValue::NumberBitwiseXor => self.machine().word32_xor(),
            // Fall through.
            IrOpcodeValue::SpeculativeNumberBitwiseAnd | IrOpcodeValue::NumberBitwiseAnd => self.machine().word32_and(),
            IrOpcodeValue::NumberEqual | IrOpcodeValue::SpeculativeNumberEqual => self.machine().word32_equal(),
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::SpeculativeNumberLessThan => {
                self.machine().int32_less_than()
            }
            IrOpcodeValue::NumberLessThanOrEqual | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                self.machine().int32_less_than_or_equal()
            }
            _ => unreachable!(),
        }
    }

    pub unsafe fn int32_overflow_operator_for(&self, opcode: IrOpcodeValue) -> Ptr<Operator> {
        match opcode {
            IrOpcodeValue::SpeculativeSmallIntegerAdd => self.simplified().checked_int32_add(),
            IrOpcodeValue::SpeculativeSmallIntegerSubtract => self.simplified().checked_int32_sub(),
            IrOpcodeValue::SpeculativeNumberDivide => self.simplified().checked_int32_div(),
            IrOpcodeValue::SpeculativeNumberModulus => self.simplified().checked_int32_mod(),
            _ => unreachable!(),
        }
    }

    pub unsafe fn additive_safe_integer_overflow_operator_for(&self, opcode: IrOpcodeValue) -> Ptr<Operator> {
        match opcode {
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd => self.simplified().checked_additive_safe_integer_add(),
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract => {
                self.simplified().checked_additive_safe_integer_sub()
            }
            _ => unreachable!(),
        }
    }

    pub unsafe fn int64_operator_for(&self, opcode: IrOpcodeValue) -> Ptr<Operator> {
        match opcode {
            // Fall through.
            IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeSmallIntegerAdd
            | IrOpcodeValue::NumberAdd
            | IrOpcodeValue::SpeculativeBigIntAdd => self.machine().int64_add(),
            // Fall through.
            IrOpcodeValue::SpeculativeNumberSubtract
            | IrOpcodeValue::SpeculativeSmallIntegerSubtract
            | IrOpcodeValue::NumberSubtract
            | IrOpcodeValue::SpeculativeBigIntSubtract => self.machine().int64_sub(),
            IrOpcodeValue::SpeculativeBigIntMultiply => self.machine().int64_mul(),
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd => self.machine().word64_and(),
            IrOpcodeValue::SpeculativeBigIntBitwiseOr => self.machine().word64_or(),
            IrOpcodeValue::SpeculativeBigIntBitwiseXor => self.machine().word64_xor(),
            IrOpcodeValue::SpeculativeBigIntEqual => self.machine().word64_equal(),
            IrOpcodeValue::SpeculativeBigIntLessThan => self.machine().int64_less_than(),
            IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => self.machine().int64_less_than_or_equal(),
            _ => unreachable!(),
        }
    }

    pub unsafe fn int64_overflow_operator_for(&self, opcode: IrOpcodeValue) -> Ptr<Operator> {
        match opcode {
            IrOpcodeValue::SpeculativeBigIntAdd => self.simplified().checked_int64_add(),
            IrOpcodeValue::SpeculativeBigIntSubtract => self.simplified().checked_int64_sub(),
            IrOpcodeValue::SpeculativeBigIntMultiply => self.simplified().checked_int64_mul(),
            IrOpcodeValue::SpeculativeBigIntDivide => self.simplified().checked_int64_div(),
            IrOpcodeValue::SpeculativeBigIntModulus => self.simplified().checked_int64_mod(),
            _ => unreachable!(),
        }
    }

    pub unsafe fn bigint_operator_for(&self, opcode: IrOpcodeValue) -> Ptr<Operator> {
        match opcode {
            IrOpcodeValue::SpeculativeBigIntAdd => self.simplified().bigint_add(),
            IrOpcodeValue::SpeculativeBigIntSubtract => self.simplified().bigint_subtract(),
            IrOpcodeValue::SpeculativeBigIntMultiply => self.simplified().bigint_multiply(),
            IrOpcodeValue::SpeculativeBigIntDivide => self.simplified().bigint_divide(),
            IrOpcodeValue::SpeculativeBigIntModulus => self.simplified().bigint_modulus(),
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd => self.simplified().bigint_bitwise_and(),
            IrOpcodeValue::SpeculativeBigIntBitwiseOr => self.simplified().bigint_bitwise_or(),
            IrOpcodeValue::SpeculativeBigIntBitwiseXor => self.simplified().bigint_bitwise_xor(),
            IrOpcodeValue::SpeculativeBigIntShiftLeft => self.simplified().bigint_shift_left(),
            IrOpcodeValue::SpeculativeBigIntShiftRight => self.simplified().bigint_shift_right(),
            IrOpcodeValue::SpeculativeBigIntEqual => self.simplified().bigint_equal(),
            IrOpcodeValue::SpeculativeBigIntLessThan => self.simplified().bigint_less_than(),
            IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => self.simplified().bigint_less_than_or_equal(),
            _ => unreachable!(),
        }
    }

    pub unsafe fn tagged_signed_operator_for(&self, opcode: IrOpcodeValue) -> Ptr<Operator> {
        match opcode {
            IrOpcodeValue::SpeculativeNumberLessThan => self.machine().int32_less_than(),
            IrOpcodeValue::SpeculativeNumberLessThanOrEqual => self.machine().int32_less_than_or_equal(),
            IrOpcodeValue::SpeculativeNumberEqual => self.machine().word32_equal(),
            _ => unreachable!(),
        }
    }

    pub unsafe fn uint32_operator_for(&self, opcode: IrOpcodeValue) -> Ptr<Operator> {
        match opcode {
            IrOpcodeValue::NumberAdd => self.machine().int32_add(),
            IrOpcodeValue::NumberSubtract => self.machine().int32_sub(),
            IrOpcodeValue::SpeculativeNumberMultiply | IrOpcodeValue::NumberMultiply => self.machine().int32_mul(),
            IrOpcodeValue::SpeculativeNumberDivide | IrOpcodeValue::NumberDivide => self.machine().uint32_div(),
            IrOpcodeValue::SpeculativeNumberModulus | IrOpcodeValue::NumberModulus => self.machine().uint32_mod(),
            IrOpcodeValue::NumberEqual | IrOpcodeValue::SpeculativeNumberEqual => self.machine().word32_equal(),
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::SpeculativeNumberLessThan => {
                self.machine().uint32_less_than()
            }
            IrOpcodeValue::NumberLessThanOrEqual | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                self.machine().uint32_less_than_or_equal()
            }
            IrOpcodeValue::NumberClz32 => self.machine().word32_clz(),
            IrOpcodeValue::NumberImul => self.machine().int32_mul(),
            _ => unreachable!(),
        }
    }

    pub unsafe fn uint32_overflow_operator_for(&self, opcode: IrOpcodeValue) -> Ptr<Operator> {
        match opcode {
            IrOpcodeValue::SpeculativeNumberDivide => self.simplified().checked_uint32_div(),
            IrOpcodeValue::SpeculativeNumberModulus => self.simplified().checked_uint32_mod(),
            _ => unreachable!(),
        }
    }

    pub unsafe fn float64_operator_for(&self, opcode: IrOpcodeValue) -> Ptr<Operator> {
        match opcode {
            IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeSmallIntegerAdd
            | IrOpcodeValue::NumberAdd => self.machine().float64_add(),
            IrOpcodeValue::SpeculativeNumberSubtract
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeSmallIntegerSubtract
            | IrOpcodeValue::NumberSubtract => self.machine().float64_sub(),
            IrOpcodeValue::SpeculativeNumberMultiply | IrOpcodeValue::NumberMultiply => self.machine().float64_mul(),
            IrOpcodeValue::SpeculativeNumberDivide | IrOpcodeValue::NumberDivide => self.machine().float64_div(),
            IrOpcodeValue::SpeculativeNumberModulus | IrOpcodeValue::NumberModulus => self.machine().float64_mod(),
            IrOpcodeValue::NumberEqual | IrOpcodeValue::SpeculativeNumberEqual => self.machine().float64_equal(),
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::SpeculativeNumberLessThan => {
                self.machine().float64_less_than()
            }
            IrOpcodeValue::NumberLessThanOrEqual | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                self.machine().float64_less_than_or_equal()
            }
            IrOpcodeValue::NumberAbs => self.machine().float64_abs(),
            IrOpcodeValue::NumberAcos => self.machine().float64_acos(),
            IrOpcodeValue::NumberAcosh => self.machine().float64_acosh(),
            IrOpcodeValue::NumberAsin => self.machine().float64_asin(),
            IrOpcodeValue::NumberAsinh => self.machine().float64_asinh(),
            IrOpcodeValue::NumberAtan => self.machine().float64_atan(),
            IrOpcodeValue::NumberAtanh => self.machine().float64_atanh(),
            IrOpcodeValue::NumberAtan2 => self.machine().float64_atan2(),
            IrOpcodeValue::NumberCbrt => self.machine().float64_cbrt(),
            IrOpcodeValue::NumberCeil => self.machine().float64_round_up().placeholder(),
            IrOpcodeValue::NumberCos => self.machine().float64_cos(),
            IrOpcodeValue::NumberCosh => self.machine().float64_cosh(),
            IrOpcodeValue::NumberExp => self.machine().float64_exp(),
            IrOpcodeValue::NumberExpm1 => self.machine().float64_expm1(),
            IrOpcodeValue::NumberFloor => self.machine().float64_round_down().placeholder(),
            IrOpcodeValue::NumberFround => self.machine().truncate_float64_to_float32(),
            IrOpcodeValue::NumberLog => self.machine().float64_log(),
            IrOpcodeValue::NumberLog1p => self.machine().float64_log1p(),
            IrOpcodeValue::NumberLog2 => self.machine().float64_log2(),
            IrOpcodeValue::NumberLog10 => self.machine().float64_log10(),
            IrOpcodeValue::NumberMax => self.machine().float64_max(),
            IrOpcodeValue::NumberMin => self.machine().float64_min(),
            IrOpcodeValue::SpeculativeNumberPow | IrOpcodeValue::NumberPow => self.machine().float64_pow(),
            IrOpcodeValue::NumberSin => self.machine().float64_sin(),
            IrOpcodeValue::NumberSinh => self.machine().float64_sinh(),
            IrOpcodeValue::NumberSqrt => self.machine().float64_sqrt(),
            IrOpcodeValue::NumberTan => self.machine().float64_tan(),
            IrOpcodeValue::NumberTanh => self.machine().float64_tanh(),
            IrOpcodeValue::NumberTrunc => self.machine().float64_round_truncate().placeholder(),
            IrOpcodeValue::NumberSilenceNaN => self.machine().float64_silence_nan(),
            _ => unreachable!(),
        }
    }

    pub unsafe fn type_error(
        &self,
        node: Ptr<Node>,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_: MachineRepresentation,
    ) -> Ptr<Node> {
        self.m().type_error = true;
        if !self.testing_type_errors {
            rt::object!(out_str = ostringstream::construct());
            print_str(print_machine_representation(out_str.cast(), output_rep), c" (".p());
            output_type.print_to(out_str.cast());
            print_str(out_str.cast(), c")".p());
            rt::object!(use_str = ostringstream::construct());
            print_machine_representation(use_str.cast(), use_);
            {
                let a = node.id();
                let a_2 = node.op().mnemonic();
                rt::temp!(t, string);
                out_str.str(t.p());
                let a_3 = t.live().c_str();
                rt::temp!(t_2, string);
                use_str.str(t_2.p());
                v8_fatal(
                    c"RepresentationChangerError: node #%d:%s of %s cannot be changed to %s".p(),
                    rt::va!(a, a_2, a_3, t_2.live().c_str()),
                )
            }
        }
        node
    }

    pub unsafe fn insert_change_bit_to_tagged(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.jsgraph().graph().new_node_with_node(self.simplified().change_bit_to_tagged(), node)
    }

    pub unsafe fn insert_change_float32_to_float64(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.jsgraph().graph().new_node_with_node(self.machine().change_float32_to_float64(), node)
    }

    pub unsafe fn insert_change_float64_to_uint32(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.jsgraph().graph().new_node_with_node(self.machine().change_float64_to_uint32(), node)
    }

    pub unsafe fn insert_change_float64_to_int32(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.jsgraph().graph().new_node_with_node(self.machine().change_float64_to_int32(), node)
    }

    pub unsafe fn insert_change_int32_to_float64(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.jsgraph().graph().new_node_with_node(self.machine().change_int32_to_float64(), node)
    }

    pub unsafe fn insert_change_tagged_signed_to_int32(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.jsgraph().graph().new_node_with_node(self.simplified().change_tagged_signed_to_int32(), node)
    }

    pub unsafe fn insert_change_tagged_to_float64(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.jsgraph().graph().new_node_with_node(self.simplified().change_tagged_to_float64(), node)
    }

    pub unsafe fn insert_change_uint32_to_float64(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.jsgraph().graph().new_node_with_node(self.machine().change_uint32_to_float64(), node)
    }

    pub unsafe fn insert_truncate_int64_to_int32(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.jsgraph().graph().new_node_with_node(self.machine().truncate_int64_to_int32(), node)
    }

    pub unsafe fn insert_checked_float64_to_int32(
        &self,
        node: Ptr<Node>,
        check: CheckForMinusZeroMode,
        feedback: Ptr<FeedbackSource>,
        use_node: Ptr<Node>,
    ) -> Ptr<Node> {
        self.insert_conversion(node, self.simplified().checked_float64_to_int32(check, feedback), use_node)
    }

    pub unsafe fn ieee754_fp16_raw_bits_to_fp32_raw_bits_code(&self) -> Ptr<Node> {
        if !self.ieee754_fp16_raw_bits_to_fp32_raw_bits_code.is_set() {
            self.ieee754_fp16_raw_bits_to_fp32_raw_bits_code
                .set(self.jsgraph().external_constant(ExternalReference::ieee754_fp16_raw_bits_to_fp32_raw_bits()));
        }
        self.ieee754_fp16_raw_bits_to_fp32_raw_bits_code.get()
    }

    pub unsafe fn ieee754_fp64_to_fp16_raw_bits_code(&self) -> Ptr<Node> {
        if !self.ieee754_fp64_to_fp16_raw_bits_code.is_set() {
            self.ieee754_fp64_to_fp16_raw_bits_code
                .set(self.jsgraph().external_constant(ExternalReference::ieee754_fp64_to_fp16_raw_bits()));
        }
        self.ieee754_fp64_to_fp16_raw_bits_code.get()
    }

    pub unsafe fn ieee754_fp16_raw_bits_to_fp32_raw_bits_operator(&self) -> Ptr<Operator> {
        if !self.ieee754_fp16_raw_bits_to_fp32_raw_bits_operator.is_set() {
            let graph_zone = self.jsgraph().zone();
            let builder = SignatureBuilder::<MachineSignature, MachineType>::new(graph_zone, 1, 1);
            builder.add_return(MachineType::Uint32());
            builder.add_param(MachineType::Uint32());
            let desc = Linkage::get_simplified_c_descriptor(
                graph_zone,
                builder.get(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
            );
            self.ieee754_fp16_raw_bits_to_fp32_raw_bits_operator.set(self.jsgraph().common().call(desc));
        }
        self.ieee754_fp16_raw_bits_to_fp32_raw_bits_operator.get()
    }

    pub unsafe fn ieee754_fp64_to_fp16_raw_bits_operator(&self) -> Ptr<Operator> {
        if !self.ieee754_fp64_to_fp16_raw_bits_operator.is_set() {
            let graph_zone = self.jsgraph().zone();
            let builder = SignatureBuilder::<MachineSignature, MachineType>::new(graph_zone, 1, 1);
            builder.add_return(MachineType::Uint32());
            builder.add_param(MachineType::Float64());
            let desc = Linkage::get_simplified_c_descriptor(
                graph_zone,
                builder.get(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
            );
            self.ieee754_fp64_to_fp16_raw_bits_operator.set(self.jsgraph().common().call(desc));
        }
        self.ieee754_fp64_to_fp16_raw_bits_operator.get()
    }

    pub unsafe fn insert_change_float16_raw_bits_to_float64_fallback(&self, node: Ptr<Node>) -> Ptr<Node> {
        // Replace the op directly if the underlying architecture has support.
        rt::dcheck!(!self.machine().change_float16_raw_bits_to_float64().is_supported());
        rt::dcheck!(0 == self.ieee754_fp16_raw_bits_to_fp32_raw_bits_operator().control_input_count());
        // On architectures that don't have fp16 support, Float16Array elements are
        // loaded as raw bits in a word16, converted to float32 in software, then
        // converted to float64.
        let float32_raw_bits = self.jsgraph().graph().new_node_with_2_nodes(
            self.ieee754_fp16_raw_bits_to_fp32_raw_bits_operator(),
            self.ieee754_fp16_raw_bits_to_fp32_raw_bits_code(),
            node,
        );
        self.insert_change_float32_to_float64(
            self.jsgraph().graph().new_node_with_node(self.machine().bitcast_int32_to_float32(), float32_raw_bits),
        )
    }

    pub unsafe fn insert_truncate_float64_to_float16_raw_bits_fallback(&self, node: Ptr<Node>) -> Ptr<Node> {
        // Use the op directly if the underlying architecture has support.
        rt::dcheck!(!self.machine().truncate_float64_to_float16_raw_bits().is_supported());
        rt::dcheck!(0 == self.ieee754_fp64_to_fp16_raw_bits_operator().control_input_count());
        // On architectures that don't have fp16 support, the input to be stored in
        // Float16Array elements are converted from float64 to float16 in software.
        self.jsgraph().graph().new_node_with_2_nodes(
            self.ieee754_fp64_to_fp16_raw_bits_operator(),
            self.ieee754_fp64_to_fp16_raw_bits_code(),
            node,
        )
    }

    pub unsafe fn insert_type_override_for_verifier(&self, type_: Ptr<Type>, mut node: Ptr<Node>) -> Ptr<Node> {
        if self.verification_enabled() {
            rt::dcheck!(!type_.is_invalid());
            node = self.jsgraph().graph().new_node_with_node(
                self.jsgraph().common().sl_verifier_hint(Ptr::null(), Ptr::to(&mut optional_3::from_value_2(*type_))),
                node,
            );
            self.verifier.record_hint(node);
        }
        node
    }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.broker.isolate() }
}
