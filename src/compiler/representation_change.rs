// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/representation-change.cc, src/compiler/representation-change.h

use std::ptr;
use crate::include::v8_internal::{is64, smi_values_are32_bits};
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_implies, fatal, unreachable, v8_fatal};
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
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::heap_refs::{BigIntRef, ObjectRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, TruncateKind};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{HeapObjectMatcher, NumberMatcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpEqualToF64, OpHash, OpHashF64, Operator, OperatorProperty, op_parameter};
use crate::src::compiler::simplified_lowering_verifier::SimplifiedLoweringVerifier;
use crate::src::compiler::simplified_operator::{CheckTaggedInputMode, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{RangeType, Type};
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::{IdentifyZeros, Truncation, TruncationKind, TypeCheckKind, UseInfo};
use crate::src::copies::base::logging::cmp_ne_impl_type_check_kind;
use crate::src::copies::lib::math::signbit_f64;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::{double_to_float16, double_to_float32, double_to_int32, is_int32_double};
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::SetOncePointer;

/// Contains logic related to changing the representation of values for constants
/// and other nodes, as well as lowering Simplified->machine operators.
/// Eagerly folds any representation changes for constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChanger {
    pub cache: *const TypeCache,
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
    pub verifier: *mut SimplifiedLoweringVerifier,
    /// If {true}, don't abort on a type error.
    pub testing_type_errors: bool,
    /// Set when a type error is detected.
    pub type_error: bool,
    pub ieee754_fp16_raw_bits_to_fp32_raw_bits_code: SetOncePointer<Node, *mut Node>,
    pub ieee754_fp64_to_fp16_raw_bits_code: SetOncePointer<Node, *mut Node>,
    pub ieee754_fp16_raw_bits_to_fp32_raw_bits_operator: SetOncePointer<Operator>,
    pub ieee754_fp64_to_fp16_raw_bits_operator: SetOncePointer<Operator>,
}

impl RepresentationChanger {
    #[inline]
    pub unsafe fn verification_enabled(this: *const Self) -> bool { !(*this).verifier.is_null() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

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

impl Truncation {
    /// Debug utilities.
    pub unsafe fn description(this: *const Self) -> *const i8 {
        match (*this).kind() {
            TruncationKind::None => c"no-value-use".as_ptr(),
            TruncationKind::Bool => c"truncate-to-bool".as_ptr(),
            TruncationKind::Word32 => c"truncate-to-word32".as_ptr(),
            TruncationKind::Word64 => c"truncate-to-word64".as_ptr(),
            TruncationKind::OddballAndBigIntToNumber => match (*this).identify_zeros() {
                IdentifyZeros::IdentifyZeros => c"truncate-oddball&bigint-to-number (identify zeros)".as_ptr(),
                IdentifyZeros::DistinguishZeros => c"truncate-oddball&bigint-to-number (distinguish zeros)".as_ptr(),
            },
            TruncationKind::BooleanAndNullAndBigIntToNumber => match (*this).identify_zeros() {
                IdentifyZeros::IdentifyZeros => c"truncate-boolean&null&bigint-to-number (identify zeros)".as_ptr(),
                IdentifyZeros::DistinguishZeros => {
                    c"truncate-boolean&null&bigint-to-number (distinguish zeros)".as_ptr()
                }
            },
            TruncationKind::Any => match (*this).identify_zeros() {
                IdentifyZeros::IdentifyZeros => c"no-truncation (but identify zeros)".as_ptr(),
                IdentifyZeros::DistinguishZeros => c"no-truncation (but distinguish zeros)".as_ptr(),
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
        this: *mut Self,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        verifier: *mut SimplifiedLoweringVerifier,
    ) {
        (*this).cache = TypeCache::get();
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
        (*this).verifier = verifier;
        (*this).testing_type_errors = false;
        (*this).type_error = false;
        (*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_code = SetOncePointer::<Node, *mut Node>::new();
        (*this).ieee754_fp64_to_fp16_raw_bits_code = SetOncePointer::<Node, *mut Node>::new();
        (*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_operator = <SetOncePointer<Operator>>::new();
        (*this).ieee754_fp64_to_fp16_raw_bits_operator = <SetOncePointer<Operator>>::new();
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
        this: *mut Self,
        mut node: *mut Node,
        mut output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        // We are currently not inserting conversions in machine graphs.
        // We might add that, though.
        rt::dcheck!(!!output_type.is_none() || !Type::is(&raw const output_type, Type::machine()));
        if matches!(output_rep, MachineRepresentation::None) && !output_type.is_none() {
            // The output representation should be set if the type is inhabited (i.e.,
            // if the value is possible).
            return Self::type_error(this, node, output_rep, output_type, UseInfo::representation(&raw const use_info));
        }
        if Type::is(&raw const output_type, Type::bigint())
            && matches!(output_rep, MachineRepresentation::Word64)
            && !type_check_is_bigint(UseInfo::type_check(&raw const use_info))
        {
            // Rematerialize any truncated BigInt if user is not expecting a BigInt.
            if Type::is(&raw const output_type, Type::unsigned_bigint64()) {
                node = Self::insert_conversion(
                    this,
                    node,
                    SimplifiedOperatorBuilder::change_uint64_to_bigint(Self::simplified(this)),
                    use_node,
                );
            } else {
                node = Self::insert_conversion(
                    this,
                    node,
                    SimplifiedOperatorBuilder::change_int64_to_bigint(Self::simplified(this)),
                    use_node,
                );
            }
            output_rep = MachineRepresentation::TaggedPointer;
        } else if matches!(output_rep, MachineRepresentation::Float16RawBits) {
            // Float16Array elements are loaded as raw bits in a word16 then converted
            // to float64, since architectures have spotty support for fp16.
            rt::dcheck!(Type::is(&raw const output_type, Type::number()));
            if MachineOperatorBuilder::change_float16_raw_bits_to_float64(Self::machine(this)).is_supported() {
                node = TFGraph::new_node_with_node(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    MachineOperatorBuilder::change_float16_raw_bits_to_float64(Self::machine(this)).op(),
                    node,
                );
            } else {
                node = Self::insert_change_float16_raw_bits_to_float64_fallback(this, node);
            }
            output_rep = MachineRepresentation::Float64;
        }
        // Handle the no-op shortcuts when no checking is necessary.
        // TODO(nicohartmann@, chromium:1077804): Ignoring {use_info.type_check()}
        // in case the representation already matches is not correct. For now,
        // this behavior is disabled only for TypeCheckKind::kBigInt, but should
        // be fixed for all other type checks.
        if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::None)
            || (!matches!(output_rep, MachineRepresentation::Word32)
                && (!matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger)
                    && !matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Unsigned64)
                    && !type_check_is_bigint(UseInfo::type_check(&raw const use_info))))
        {
            if UseInfo::representation(&raw const use_info) == output_rep {
                // Representations are the same. That's a no-op.
                return node;
            }
            if is_word(UseInfo::representation(&raw const use_info)) && is_word(output_rep) {
                // Both are words less than or equal to 32-bits.
                // Since loads of integers from memory implicitly sign or zero extend the
                // value to the full machine word size and stores implicitly truncate,
                // no representation change is necessary.
                return node;
            }
        }
        match UseInfo::representation(&raw const use_info) {
            MachineRepresentation::TaggedSigned => {
                Self::get_tagged_signed_representation_for(this, node, output_rep, output_type, use_node, use_info)
            }
            MachineRepresentation::TaggedPointer => {
                Self::get_tagged_pointer_representation_for(this, node, output_rep, output_type, use_node, use_info)
            }
            MachineRepresentation::Tagged => Self::get_tagged_representation_for(
                this,
                node,
                output_rep,
                output_type,
                UseInfo::truncation(&raw const use_info),
            ),
            MachineRepresentation::Float16RawBits => {
                Self::get_float16_raw_bits_representation_for(this, node, output_rep, output_type, use_node, use_info)
            }
            MachineRepresentation::Float32 => Self::get_float32_representation_for(
                this,
                node,
                output_rep,
                output_type,
                UseInfo::truncation(&raw const use_info),
            ),
            MachineRepresentation::Float64 => {
                Self::get_float64_representation_for(this, node, output_rep, output_type, use_node, use_info)
            }
            MachineRepresentation::Bit => Self::get_bit_representation_for(this, node, output_rep, output_type),
            MachineRepresentation::Word8 | MachineRepresentation::Word16 | MachineRepresentation::Word32 => {
                Self::get_word32_representation_for(this, node, output_rep, output_type, use_node, use_info)
            }
            // DCHECK(use_info.type_check() == TypeCheckKind::kNone || use_info.type_check() == TypeCheckKind::Signed64 ||
            //     use_info.type_check() == TypeCheckKind::Unsigned64 || use_info.type_check() ==
            //     TypeCheckKind::AdditiveSafeInteger || type_check_is_bigint(use_info.type_check()) || use_info.type_check()
            //     == TypeCheckKind::ArrayIndex);
            MachineRepresentation::Word64 => {
                Self::get_word64_representation_for(this, node, output_rep, output_type, use_node, use_info)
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
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcodeValue::NumberConstant => {
                if Type::is(&raw const output_type, Type::signed_small()) {
                    return node;
                }
            }
            _ => {}
        }
        // Select the correct X -> Tagged operator.
        let op: *const Operator = if Type::is(&raw const output_type, Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::dead_value(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    MachineRepresentation::TaggedSigned,
                    1,
                ),
                node,
            );
        } else if is_word(output_rep) {
            if Type::is(&raw const output_type, Type::signed31()) {
                SimplifiedOperatorBuilder::change_int31_to_tagged_signed(Self::simplified(this))
            } else if Type::is(&raw const output_type, Type::signed32()) {
                if smi_values_are32_bits() {
                    SimplifiedOperatorBuilder::change_int32_to_tagged(Self::simplified(this))
                } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall) {
                    SimplifiedOperatorBuilder::checked_int32_to_tagged_signed(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else {
                    return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedSigned);
                }
            } else if Type::is(&raw const output_type, Type::unsigned32())
                && matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall)
            {
                SimplifiedOperatorBuilder::checked_uint32_to_tagged_signed(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                )
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedSigned);
            }
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if Type::is(&raw const output_type, Type::signed31()) {
                // int64 -> int32 -> tagged signed
                node = Self::insert_truncate_int64_to_int32(this, node);
                SimplifiedOperatorBuilder::change_int31_to_tagged_signed(Self::simplified(this))
            } else if Type::is(&raw const output_type, Type::signed32()) && smi_values_are32_bits() {
                // int64 -> int32 -> tagged signed
                node = Self::insert_truncate_int64_to_int32(this, node);
                SimplifiedOperatorBuilder::change_int32_to_tagged(Self::simplified(this))
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall) {
                if Type::is(&raw const output_type, (*(*this).cache).positive_safe_integer) {
                    SimplifiedOperatorBuilder::checked_uint64_to_tagged_signed(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else if Type::is(&raw const output_type, (*(*this).cache).safe_integer) {
                    SimplifiedOperatorBuilder::checked_int64_to_tagged_signed(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else {
                    return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedSigned);
                }
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedSigned);
            }
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            if Type::is(&raw const output_type, Type::signed31()) {
                // float64 -> int32 -> tagged signed
                node = Self::insert_change_float64_to_int32(this, node);
                SimplifiedOperatorBuilder::change_int31_to_tagged_signed(Self::simplified(this))
            } else if Type::is(&raw const output_type, Type::signed32()) {
                // float64 -> int32 -> tagged signed
                node = Self::insert_change_float64_to_int32(this, node);
                if smi_values_are32_bits() {
                    SimplifiedOperatorBuilder::change_int32_to_tagged(Self::simplified(this))
                } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall) {
                    SimplifiedOperatorBuilder::checked_int32_to_tagged_signed(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else {
                    return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedSigned);
                }
            } else if Type::is(&raw const output_type, Type::unsigned32())
                && matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall)
            {
                // float64 -> uint32 -> tagged signed
                node = Self::insert_change_float64_to_uint32(this, node);
                SimplifiedOperatorBuilder::checked_uint32_to_tagged_signed(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                )
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall) {
                node = Self::insert_checked_float64_to_int32(
                    this,
                    node,
                    if Type::maybe(&raw const output_type, Type::minus_zero()) {
                        CheckForMinusZeroMode::CheckForMinusZero
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                    UseInfo::feedback(&raw const use_info),
                    use_node,
                );
                if smi_values_are32_bits() {
                    SimplifiedOperatorBuilder::change_int32_to_tagged(Self::simplified(this))
                } else {
                    SimplifiedOperatorBuilder::checked_int32_to_tagged_signed(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedSigned);
            }
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall) {
                node = Self::insert_change_float32_to_float64(this, node);
                node = Self::insert_checked_float64_to_int32(
                    this,
                    node,
                    if Type::maybe(&raw const output_type, Type::minus_zero()) {
                        CheckForMinusZeroMode::CheckForMinusZero
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                    UseInfo::feedback(&raw const use_info),
                    use_node,
                );
                if smi_values_are32_bits() {
                    SimplifiedOperatorBuilder::change_int32_to_tagged(Self::simplified(this))
                } else {
                    SimplifiedOperatorBuilder::checked_int32_to_tagged_signed(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedSigned);
            }
        } else if can_be_tagged_pointer(output_rep) {
            if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall) {
                SimplifiedOperatorBuilder::checked_tagged_to_tagged_signed(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                )
            } else if Type::is(&raw const output_type, Type::signed_small()) {
                SimplifiedOperatorBuilder::change_tagged_to_tagged_signed(Self::simplified(this))
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedSigned);
            }
        } else if matches!(output_rep, MachineRepresentation::Bit) {
            if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall) {
                // TODO(turbofan): Consider adding a Bailout operator that just deopts.
                // Also use that for MachineRepresentation::POINTER case above.
                node = Self::insert_change_bit_to_tagged(this, node);
                SimplifiedOperatorBuilder::checked_tagged_to_tagged_signed(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                )
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedSigned);
            }
        } else {
            return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedSigned);
        };
        Self::insert_conversion(this, node, op, use_node)
    }

    pub unsafe fn get_tagged_pointer_representation_for(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcodeValue::HeapConstant => 'switch: {
                if type_check_is_bigint(UseInfo::type_check(&raw const use_info)) {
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
        if Type::is(&raw const output_type, Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::dead_value(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    MachineRepresentation::TaggedPointer,
                    1,
                ),
                node,
            );
        }
        if type_check_is_bigint(UseInfo::type_check(&raw const use_info))
            && !Type::is(&raw const output_type, Type::bigint())
        {
            // BigInt checks can only be performed on tagged representations. Note that
            // a corresponding check is inserted down below.
            if !can_be_tagged_pointer(output_rep) {
                let unreachable = Self::insert_unconditional_deopt(
                    this,
                    use_node,
                    DeoptimizeReason::NotABigInt,
                    &FeedbackSource::new(),
                );
                return TFGraph::new_node_with_node(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    CommonOperatorBuilder::dead_value(
                        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                        MachineRepresentation::TaggedPointer,
                        1,
                    ),
                    unreachable,
                );
            }
        }
        let mut op: *const Operator;
        if matches!(output_rep, MachineRepresentation::Bit) {
            if Type::is(&raw const output_type, Type::boolean()) {
                op = SimplifiedOperatorBuilder::change_bit_to_tagged(Self::simplified(this));
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Tagged);
            }
        } else if is_word(output_rep) {
            if Type::is(&raw const output_type, Type::unsigned32()) {
                // uint32 -> float64 -> tagged
                node = Self::insert_change_uint32_to_float64(this, node);
            } else if Type::is(&raw const output_type, Type::signed32()) {
                // int32 -> float64 -> tagged
                node = Self::insert_change_int32_to_float64(this, node);
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedPointer);
            }
            op = SimplifiedOperatorBuilder::change_float64_to_tagged_pointer(Self::simplified(this));
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if Type::is(&raw const output_type, (*(*this).cache).safe_integer) {
                // int64 -> float64 -> tagged pointer
                op = MachineOperatorBuilder::change_int64_to_float64(Self::machine(this));
                node = TFGraph::new_node_with_node(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    op,
                    node,
                );
                op = SimplifiedOperatorBuilder::change_float64_to_tagged_pointer(Self::simplified(this));
            } else if Type::is(&raw const output_type, Type::signed_bigint64())
                && matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::BigInt)
            {
                // Non-kBigInt uses of Word64 BigInts are already rematerialized in
                // get_representation_for.
                op = SimplifiedOperatorBuilder::change_int64_to_bigint(Self::simplified(this));
            } else if Type::is(&raw const output_type, Type::unsigned_bigint64())
                && matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::BigInt)
            {
                op = SimplifiedOperatorBuilder::change_uint64_to_bigint(Self::simplified(this));
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedPointer);
            }
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            if Type::is(&raw const output_type, Type::number()) {
                // float32 -> float64 -> tagged
                node = Self::insert_change_float32_to_float64(this, node);
                op = SimplifiedOperatorBuilder::change_float64_to_tagged_pointer(Self::simplified(this));
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedPointer);
            }
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            if Type::is(&raw const output_type, Type::number()) {
                // float64 -> tagged
                op = SimplifiedOperatorBuilder::change_float64_to_tagged_pointer(Self::simplified(this));
            } else if Type::is(&raw const output_type, Type::number_or_undefined()) {
                // change_float64_or_undefined_to_tagged always produces a HeapNumber or
                // Undefined, never a Smi.
                op = SimplifiedOperatorBuilder::change_float64_or_undefined_to_tagged(
                    Self::simplified(this),
                    if Type::maybe(&raw const output_type, Type::minus_zero()) {
                        CheckForMinusZeroMode::CheckForMinusZero
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                );
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedPointer);
            }
        } else if is_any_tagged(output_rep) {
            if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::BigInt) {
                if Type::is(&raw const output_type, Type::bigint()) {
                    rt::dcheck!(!matches!(output_rep, MachineRepresentation::TaggedSigned));
                    return node;
                }
                op = SimplifiedOperatorBuilder::check_bigint(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                );
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::BigInt64) {
                if Type::is(&raw const output_type, Type::signed_bigint64()) {
                    rt::dcheck!(!matches!(output_rep, MachineRepresentation::TaggedSigned));
                    return node;
                }
                if !Type::is(&raw const output_type, Type::bigint()) {
                    node = Self::insert_conversion(
                        this,
                        node,
                        SimplifiedOperatorBuilder::check_bigint(
                            Self::simplified(this),
                            UseInfo::feedback(&raw const use_info),
                        ),
                        use_node,
                    );
                }
                op = SimplifiedOperatorBuilder::checked_bigint_to_bigint64(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                );
            } else if matches!(output_rep, MachineRepresentation::TaggedPointer)
                || !Type::maybe(&raw const output_type, Type::signed_small())
            {
                rt::dcheck!(!matches!(output_rep, MachineRepresentation::TaggedSigned));
                return node;
            } else if !matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::None) {
                rt::dcheck!(matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::HeapObject));
                op = SimplifiedOperatorBuilder::checked_tagged_to_tagged_pointer(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                );
            } else {
                // Known-Smi inputs are folded to HeapNumber allocation by
                // SimplifiedOptimizationReducer::ReduceConvert.
                op = SimplifiedOperatorBuilder::change_tagged_to_tagged_pointer(Self::simplified(this));
            }
        } else {
            return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::TaggedPointer);
        }
        Self::insert_conversion(this, node, op, use_node)
    }

    pub unsafe fn get_tagged_representation_for(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        truncation: Truncation,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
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
        let op: *const Operator = if Type::is(&raw const output_type, Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::dead_value(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    MachineRepresentation::Tagged,
                    1,
                ),
                node,
            );
        } else if matches!(output_rep, MachineRepresentation::Bit) {
            if Type::is(&raw const output_type, Type::boolean()) {
                SimplifiedOperatorBuilder::change_bit_to_tagged(Self::simplified(this))
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Tagged);
            }
        } else if is_word(output_rep) {
            if Type::is(&raw const output_type, Type::signed31()) {
                SimplifiedOperatorBuilder::change_int31_to_tagged_signed(Self::simplified(this))
            } else if Type::is(&raw const output_type, Type::signed32())
                || (Type::is(&raw const output_type, Type::signed32_or_minus_zero())
                    && truncation.identifies_zero_and_minus_zero())
            {
                SimplifiedOperatorBuilder::change_int32_to_tagged(Self::simplified(this))
            } else if Type::is(&raw const output_type, Type::unsigned32())
                || (Type::is(&raw const output_type, Type::unsigned32_or_minus_zero())
                    && truncation.identifies_zero_and_minus_zero())
                || truncation.is_used_as_word32()
            {
                // Either the output is uint32 or the uses only care about the
                // low 32 bits (so we can pick uint32 safely).
                SimplifiedOperatorBuilder::change_uint32_to_tagged(Self::simplified(this))
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Tagged);
            }
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if Type::is(&raw const output_type, Type::signed31()) {
                // int64 -> int32 -> tagged signed
                node = Self::insert_truncate_int64_to_int32(this, node);
                SimplifiedOperatorBuilder::change_int31_to_tagged_signed(Self::simplified(this))
            } else if Type::is(&raw const output_type, Type::signed32()) {
                // int64 -> int32 -> tagged
                node = Self::insert_truncate_int64_to_int32(this, node);
                SimplifiedOperatorBuilder::change_int32_to_tagged(Self::simplified(this))
            } else if Type::is(&raw const output_type, Type::unsigned32()) {
                // int64 -> uint32 -> tagged
                node = Self::insert_truncate_int64_to_int32(this, node);
                SimplifiedOperatorBuilder::change_uint32_to_tagged(Self::simplified(this))
            } else if Type::is(&raw const output_type, (*(*this).cache).positive_safe_integer) {
                // uint64 -> tagged
                SimplifiedOperatorBuilder::change_uint64_to_tagged(Self::simplified(this))
            } else if Type::is(&raw const output_type, (*(*this).cache).safe_integer) {
                // int64 -> tagged
                SimplifiedOperatorBuilder::change_int64_to_tagged(Self::simplified(this))
            } else if Type::is(&raw const output_type, Type::signed_bigint64()) {
                // int64 -> BigInt
                SimplifiedOperatorBuilder::change_int64_to_bigint(Self::simplified(this))
            } else if Type::is(&raw const output_type, Type::unsigned_bigint64()) {
                // uint64 -> BigInt
                SimplifiedOperatorBuilder::change_uint64_to_bigint(Self::simplified(this))
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Tagged);
            }
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            // float32 -> float64 -> tagged
            node = Self::insert_change_float32_to_float64(this, node);
            SimplifiedOperatorBuilder::change_float64_to_tagged(
                Self::simplified(this),
                if Type::maybe(&raw const output_type, Type::minus_zero()) {
                    CheckForMinusZeroMode::CheckForMinusZero
                } else {
                    CheckForMinusZeroMode::DontCheckForMinusZero
                },
            )
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            if Type::is(&raw const output_type, Type::signed31()) {
                // float64 -> int32 -> tagged
                node = Self::insert_change_float64_to_int32(this, node);
                SimplifiedOperatorBuilder::change_int31_to_tagged_signed(Self::simplified(this))
            } else if Type::is(&raw const output_type, Type::signed32()) {
                // float64 -> int32 -> tagged
                node = Self::insert_change_float64_to_int32(this, node);
                SimplifiedOperatorBuilder::change_int32_to_tagged(Self::simplified(this))
            } else if Type::is(&raw const output_type, Type::unsigned32()) {
                // float64 -> uint32 -> tagged
                node = Self::insert_change_float64_to_uint32(this, node);
                SimplifiedOperatorBuilder::change_uint32_to_tagged(Self::simplified(this))
            } else if Type::is(&raw const output_type, Type::number())
                || (Type::is(&raw const output_type, Type::number_or_oddball())
                    && truncation.truncates_oddball_and_bigint_to_number())
            {
                SimplifiedOperatorBuilder::change_float64_to_tagged(
                    Self::simplified(this),
                    if Type::maybe(&raw const output_type, Type::minus_zero()) {
                        CheckForMinusZeroMode::CheckForMinusZero
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                )
            } else if Type::is(&raw const output_type, Type::number_or_undefined()) {
                SimplifiedOperatorBuilder::change_float64_or_undefined_to_tagged(
                    Self::simplified(this),
                    if Type::maybe(&raw const output_type, Type::minus_zero()) {
                        CheckForMinusZeroMode::CheckForMinusZero
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                )
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Tagged);
            }
        } else {
            return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Tagged);
        };
        TFGraph::new_node_with_node(MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph), op, node)
    }

    pub unsafe fn get_float16_raw_bits_representation_for(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        if !matches!(output_rep, MachineRepresentation::Float64) {
            node = Self::get_float64_representation_for(this, node, output_rep, output_type, use_node, use_info);
        }
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcodeValue::Float64Constant => {
                return MachineGraph::uint32_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    double_to_float16(Float64::get_scalar(
                        op_parameter::<Float64, OpEqualTo<Float64>, OpHash<Float64>>(Node::op(node)),
                    )) as u32,
                );
            }
            IrOpcodeValue::NumberConstant | IrOpcodeValue::Int32Constant | IrOpcodeValue::Float32Constant => {
                unreachable!();
            }
            _ => {}
        }
        // This is an impossible value; it should not be used at runtime.
        if Type::is(&raw const output_type, Type::none()) {
            return TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::dead_value(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    MachineRepresentation::Float16RawBits,
                    1,
                ),
                node,
            );
        }
        // Insert a float64 -> float16 node.
        if MachineOperatorBuilder::truncate_float64_to_float16_raw_bits(Self::machine(this)).is_supported() {
            TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::truncate_float64_to_float16_raw_bits(Self::machine(this)).op(),
                node,
            )
        } else {
            Self::insert_truncate_float64_to_float16_raw_bits_fallback(this, node)
        }
    }

    pub unsafe fn get_float32_representation_for(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        truncation: Truncation,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcodeValue::NumberConstant => {
                return MachineGraph::float32_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    double_to_float32(*op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(node))),
                );
            }
            IrOpcodeValue::Int32Constant | IrOpcodeValue::Float64Constant | IrOpcodeValue::Float32Constant => {
                unreachable!();
            }
            _ => {}
        }
        // Select the correct X -> Float32 operator.
        let mut op: *const Operator = ptr::null();
        if Type::is(&raw const output_type, Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::dead_value(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    MachineRepresentation::Float32,
                    1,
                ),
                node,
            );
        } else if is_word(output_rep) {
            if Type::is(&raw const output_type, Type::signed32()) {
                // int32 -> float64 -> float32
                op = MachineOperatorBuilder::change_int32_to_float64(Self::machine(this));
                node = TFGraph::new_node_with_node(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    op,
                    node,
                );
                op = MachineOperatorBuilder::truncate_float64_to_float32(Self::machine(this));
            } else if Type::is(&raw const output_type, Type::unsigned32()) || truncation.is_used_as_word32() {
                // Either the output is uint32 or the uses only care about the
                // low 32 bits (so we can pick uint32 safely).

                // uint32 -> float64 -> float32
                op = MachineOperatorBuilder::change_uint32_to_float64(Self::machine(this));
                node = TFGraph::new_node_with_node(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    op,
                    node,
                );
                op = MachineOperatorBuilder::truncate_float64_to_float32(Self::machine(this));
            }
        } else if is_any_tagged(output_rep) {
            if Type::is(&raw const output_type, Type::number_or_oddball()) {
                // tagged -> float64 -> float32
                if Type::is(&raw const output_type, Type::number()) {
                    op = SimplifiedOperatorBuilder::change_tagged_to_float64(Self::simplified(this));
                } else {
                    op = SimplifiedOperatorBuilder::truncate_tagged_to_float64(Self::simplified(this));
                }
                node = TFGraph::new_node_with_node(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    op,
                    node,
                );
                op = MachineOperatorBuilder::truncate_float64_to_float32(Self::machine(this));
            }
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            op = MachineOperatorBuilder::truncate_float64_to_float32(Self::machine(this));
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if Type::is(&raw const output_type, (*(*this).cache).safe_integer) {
                // int64 -> float64 -> float32
                op = MachineOperatorBuilder::change_int64_to_float64(Self::machine(this));
                node = TFGraph::new_node_with_node(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    op,
                    node,
                );
                op = MachineOperatorBuilder::truncate_float64_to_float32(Self::machine(this));
            }
        }
        if op.is_null() {
            return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Float32);
        }
        TFGraph::new_node_with_node(MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph), op, node)
    }

    pub unsafe fn get_float64_representation_for(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        let m = NumberMatcher::new(node);
        if ValueMatcher::has_resolved_value(&raw const m.base) {
            // BigInts are not used as number constants.
            rt::dcheck!(!type_check_is_bigint(UseInfo::type_check(&raw const use_info)));
            match UseInfo::type_check(&raw const use_info) {
                TypeCheckKind::None
                | TypeCheckKind::Number
                | TypeCheckKind::NumberOrBoolean
                | TypeCheckKind::NumberOrOddball => {
                    return MachineGraph::float64_constant(
                        Self::jsgraph(this) as *mut MachineGraph,
                        *ValueMatcher::resolved_value(&raw const m.base),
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
        if HeapObjectMatcher::is(
            &raw const hm,
            &Handle::<HeapObject>::from_handle(FactoryBase::<Factory>::the_hole_value(
                Self::factory(this) as *mut FactoryBase<Factory>
            )),
        ) {
            return MachineGraph::float64_constant_float64(
                Self::jsgraph(this) as *mut MachineGraph,
                Float64::from_bits(HOLE_NAN_INT64),
            );
        }
        // Select the correct X -> Float64 operator.
        let mut op: *const Operator = ptr::null();
        if Type::is(&raw const output_type, Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::dead_value(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    MachineRepresentation::Float64,
                    1,
                ),
                node,
            );
        } else if is_word(output_rep) {
            if Type::is(&raw const output_type, Type::signed32())
                || (Type::is(&raw const output_type, Type::signed32_or_minus_zero())
                    && UseInfo::truncation(&raw const use_info).identifies_zero_and_minus_zero())
            {
                op = MachineOperatorBuilder::change_int32_to_float64(Self::machine(this));
            } else if Type::is(&raw const output_type, Type::unsigned32())
                || (Type::is(&raw const output_type, Type::unsigned32_or_minus_zero())
                    && UseInfo::truncation(&raw const use_info).identifies_zero_and_minus_zero())
                || UseInfo::truncation(&raw const use_info).is_used_as_word32()
            {
                // Either the output is uint32 or the uses only care about the
                // low 32 bits (so we can pick uint32 safely).
                op = MachineOperatorBuilder::change_uint32_to_float64(Self::machine(this));
            }
        } else if matches!(output_rep, MachineRepresentation::Bit) {
            check!(Type::is(&raw const output_type, Type::boolean()), c"output_type.Is(Type::Boolean())");
            if UseInfo::truncation(&raw const use_info).truncates_oddball_and_bigint_to_number()
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::NumberOrBoolean)
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::NumberOrOddball)
            {
                op = MachineOperatorBuilder::change_uint32_to_float64(Self::machine(this));
            } else {
                let _cmp = cmp_ne_impl_type_check_kind(UseInfo::type_check(&raw const use_info), TypeCheckKind::None);
                rt::check!(_cmp, v8_fatal, c"use_info.type_check() != TypeCheckKind::kNone");
                let unreachable = Self::insert_unconditional_deopt(
                    this,
                    use_node,
                    DeoptimizeReason::NotAHeapNumber,
                    &FeedbackSource::new(),
                );
                return TFGraph::new_node_with_node(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    CommonOperatorBuilder::dead_value(
                        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                        MachineRepresentation::Float64,
                        1,
                    ),
                    unreachable,
                );
            }
        } else if is_any_tagged(output_rep) {
            if Type::is(&raw const output_type, Type::undefined()) {
                if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::NumberOrOddball)
                    || (matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::None)
                        && UseInfo::truncation(&raw const use_info).truncates_oddball_and_bigint_to_number())
                {
                    return MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, f64::NAN);
                } else if UseInfo::truncation(&raw const use_info).truncates_boolean_and_null_and_bigint_to_number() {
                    return MachineGraph::float64_constant_float64(
                        Self::jsgraph(this) as *mut MachineGraph,
                        Float64::undefined_nan(),
                    );
                } else {
                    rt::dcheck!(
                        matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::None)
                            || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Number)
                            || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::NumberOrBoolean)
                    );
                    let unreachable = Self::insert_unconditional_deopt(
                        this,
                        use_node,
                        if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Number) {
                            DeoptimizeReason::NotANumber
                        } else {
                            DeoptimizeReason::NotANumberOrBoolean
                        },
                        &FeedbackSource::new(),
                    );
                    return TFGraph::new_node_with_node(
                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                        CommonOperatorBuilder::dead_value(
                            MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                            MachineRepresentation::Float64,
                            1,
                        ),
                        unreachable,
                    );
                }
            } else if matches!(output_rep, MachineRepresentation::TaggedSigned) {
                node = Self::insert_change_tagged_signed_to_int32(this, node);
                op = MachineOperatorBuilder::change_int32_to_float64(Self::machine(this));
            } else if Type::is(&raw const output_type, Type::number()) {
                op = SimplifiedOperatorBuilder::change_tagged_to_float64(Self::simplified(this));
            } else if Type::is(&raw const output_type, Type::number_or_oddball())
                && UseInfo::truncation(&raw const use_info).truncates_oddball_and_bigint_to_number()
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
                op = SimplifiedOperatorBuilder::truncate_tagged_to_float64(Self::simplified(this));
            } else if Type::is(&raw const output_type, Type::number_or_undefined())
                && UseInfo::truncation(&raw const use_info).truncates_boolean_and_null_and_bigint_to_number()
            {
                op = SimplifiedOperatorBuilder::truncate_tagged_to_float64_preserve_undefined(Self::simplified(this));
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Number)
                || (matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::NumberOrOddball)
                    && !Type::maybe(&raw const output_type, Type::boolean_or_null_or_number()))
            {
                op = SimplifiedOperatorBuilder::checked_tagged_to_float64(
                    Self::simplified(this),
                    CheckTaggedInputMode::Number,
                    UseInfo::feedback(&raw const use_info),
                );
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::NumberOrBoolean) {
                op = SimplifiedOperatorBuilder::checked_tagged_to_float64(
                    Self::simplified(this),
                    CheckTaggedInputMode::NumberOrBoolean,
                    UseInfo::feedback(&raw const use_info),
                );
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::NumberOrOddball) {
                op = SimplifiedOperatorBuilder::checked_tagged_to_float64(
                    Self::simplified(this),
                    CheckTaggedInputMode::NumberOrOddball,
                    UseInfo::feedback(&raw const use_info),
                );
            } else if Type::is(
                &raw const output_type,
                Type::union_(
                    Type::signed_small(),
                    Type::hole(),
                    MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                ),
            ) {
                op = SimplifiedOperatorBuilder::change_smi_or_hole_to_float64(Self::simplified(this));
            } else if Type::is(&raw const output_type, Type::number_or_hole()) {
                op = SimplifiedOperatorBuilder::change_number_or_hole_to_float64(Self::simplified(this));
            }
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            op = MachineOperatorBuilder::change_float32_to_float64(Self::machine(this));
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if Type::is(&raw const output_type, (*(*this).cache).safe_integer) {
                op = MachineOperatorBuilder::change_int64_to_float64(Self::machine(this));
            }
        }
        if op.is_null() {
            return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Float64);
        }
        Self::insert_conversion(this, node, op, use_node)
    }

    pub unsafe fn make_truncated_int32_constant(this: *mut Self, value: f64) -> *mut Node {
        MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, double_to_int32(value))
    }

    pub unsafe fn insert_unconditional_deopt(
        this: *mut Self,
        node: *mut Node,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
    ) -> *mut Node {
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        effect = TFGraph::new_node_with_3_nodes(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            SimplifiedOperatorBuilder::check_if(Self::simplified(this), reason, feedback),
            MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            effect,
            control,
        );
        effect = TFGraph::new_node_with_2_nodes(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            CommonOperatorBuilder::unreachable(MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)),
            effect,
            control,
        );
        let unreachable = effect;
        NodeProperties::replace_effect_input(node, effect, 0);
        unreachable
    }

    pub unsafe fn get_word32_representation_for(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcodeValue::Int32Constant
            | IrOpcodeValue::Int64Constant
            | IrOpcodeValue::Float32Constant
            | IrOpcodeValue::Float64Constant => {
                unreachable!();
            }
            IrOpcodeValue::NumberConstant => {
                let fv = *op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(node));
                if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::None)
                    || ((matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall)
                        || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Signed32)
                        || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger)
                        || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Number)
                        || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::NumberOrOddball)
                        || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::ArrayIndex))
                        && is_int32_double(fv))
                {
                    return Self::insert_type_override_for_verifier(
                        this,
                        &NodeProperties::get_type(node),
                        Self::make_truncated_int32_constant(this, fv),
                    );
                }
            }
            _ => {}
        }
        // Select the correct X -> Word32 operator.
        let mut op: *const Operator = ptr::null();
        if Type::is(&raw const output_type, Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::dead_value(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    MachineRepresentation::Word32,
                    1,
                ),
                node,
            );
        } else if matches!(output_rep, MachineRepresentation::Bit) {
            check!(Type::is(&raw const output_type, Type::boolean()), c"output_type.Is(Type::Boolean())");
            if UseInfo::truncation(&raw const use_info).is_used_as_word32() {
                return node;
            } else {
                check!(
                    Truncation::is_less_general_than(
                        &Truncation::any(IdentifyZeros::IdentifyZeros, false),
                        UseInfo::truncation(&raw const use_info)
                    ),
                    c"Truncation::Any(kIdentifyZeros) .IsLessGeneralThan(use_info.truncation())"
                );
                let _cmp = cmp_ne_impl_type_check_kind(UseInfo::type_check(&raw const use_info), TypeCheckKind::None);
                rt::check!(_cmp, v8_fatal, c"use_info.type_check() != TypeCheckKind::kNone");
                let _cmp = cmp_ne_impl_type_check_kind(
                    UseInfo::type_check(&raw const use_info),
                    TypeCheckKind::NumberOrOddball,
                );
                rt::check!(_cmp, v8_fatal, c"use_info.type_check() != TypeCheckKind::kNumberOrOddball");
                let unreachable =
                    Self::insert_unconditional_deopt(this, use_node, DeoptimizeReason::NotASmi, &FeedbackSource::new());
                return TFGraph::new_node_with_node(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    CommonOperatorBuilder::dead_value(
                        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                        MachineRepresentation::Word32,
                        1,
                    ),
                    unreachable,
                );
            }
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            if Type::is(&raw const output_type, Type::signed32()) {
                op = MachineOperatorBuilder::change_float64_to_int32(Self::machine(this));
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall)
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Signed32)
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::ArrayIndex)
            {
                op = SimplifiedOperatorBuilder::checked_float64_to_int32(
                    Self::simplified(this),
                    if Type::maybe(&raw const output_type, Type::minus_zero()) {
                        UseInfo::minus_zero_check(&raw const use_info)
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                    UseInfo::feedback(&raw const use_info),
                );
            } else if Type::is(&raw const output_type, Type::unsigned32()) {
                op = MachineOperatorBuilder::change_float64_to_uint32(Self::machine(this));
            } else if UseInfo::truncation(&raw const use_info).is_used_as_word32() {
                if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger) {
                    if Type::is(&raw const output_type, (*(*this).cache).additive_safe_integer_feedback) {
                        op = MachineOperatorBuilder::truncate_float64_to_word32(Self::machine(this));
                    } else {
                        op = SimplifiedOperatorBuilder::checked_float64_to_additive_safe_integer(
                            Self::simplified(this),
                            if Type::maybe(&raw const output_type, Type::minus_zero()) {
                                UseInfo::minus_zero_check(&raw const use_info)
                            } else {
                                CheckForMinusZeroMode::DontCheckForMinusZero
                            },
                            UseInfo::feedback(&raw const use_info),
                        );
                        node = Self::insert_conversion(this, node, op, use_node);
                        op = MachineOperatorBuilder::truncate_int64_to_int32(Self::machine(this));
                    }
                } else {
                    op = MachineOperatorBuilder::truncate_float64_to_word32(Self::machine(this));
                }
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word32);
            }
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            node = Self::insert_change_float32_to_float64(this, node); // float32 -> float64 -> int32
            if Type::is(&raw const output_type, Type::signed32()) {
                op = MachineOperatorBuilder::change_float64_to_int32(Self::machine(this));
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall)
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Signed32)
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::ArrayIndex)
            {
                op = SimplifiedOperatorBuilder::checked_float64_to_int32(
                    Self::simplified(this),
                    if Type::maybe(&raw const output_type, Type::minus_zero()) {
                        UseInfo::minus_zero_check(&raw const use_info)
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                    UseInfo::feedback(&raw const use_info),
                );
            } else if Type::is(&raw const output_type, Type::unsigned32()) {
                op = MachineOperatorBuilder::change_float64_to_uint32(Self::machine(this));
            } else if UseInfo::truncation(&raw const use_info).is_used_as_word32() {
                if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger) {
                    if Type::is(&raw const output_type, (*(*this).cache).additive_safe_integer_feedback) {
                        op = MachineOperatorBuilder::truncate_float64_to_word32(Self::machine(this));
                    } else {
                        op = SimplifiedOperatorBuilder::checked_float64_to_additive_safe_integer(
                            Self::simplified(this),
                            if Type::maybe(&raw const output_type, Type::minus_zero()) {
                                UseInfo::minus_zero_check(&raw const use_info)
                            } else {
                                CheckForMinusZeroMode::DontCheckForMinusZero
                            },
                            UseInfo::feedback(&raw const use_info),
                        );
                        node = Self::insert_conversion(this, node, op, use_node);
                        op = MachineOperatorBuilder::truncate_int64_to_int32(Self::machine(this));
                    }
                } else {
                    op = MachineOperatorBuilder::truncate_float64_to_word32(Self::machine(this));
                }
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word32);
            }
        } else if is_any_tagged(output_rep) {
            if matches!(output_rep, MachineRepresentation::TaggedSigned)
                && Type::is(&raw const output_type, Type::signed_small())
            {
                op = SimplifiedOperatorBuilder::change_tagged_signed_to_int32(Self::simplified(this));
            } else if Type::is(&raw const output_type, Type::signed32()) {
                op = SimplifiedOperatorBuilder::change_tagged_to_int32(Self::simplified(this));
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall) {
                op = SimplifiedOperatorBuilder::checked_tagged_signed_to_int32(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                );
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Signed32) {
                op = SimplifiedOperatorBuilder::checked_tagged_to_int32(
                    Self::simplified(this),
                    if Type::maybe(&raw const output_type, Type::minus_zero()) {
                        UseInfo::minus_zero_check(&raw const use_info)
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                    UseInfo::feedback(&raw const use_info),
                );
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::ArrayIndex) {
                op = SimplifiedOperatorBuilder::checked_tagged_to_array_index(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                );
            } else if Type::is(&raw const output_type, Type::unsigned32()) {
                op = SimplifiedOperatorBuilder::change_tagged_to_uint32(Self::simplified(this));
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger) {
                op = SimplifiedOperatorBuilder::checked_truncate_tagged_to_word32(
                    Self::simplified(this),
                    CheckTaggedInputMode::AdditiveSafeInteger,
                    UseInfo::feedback(&raw const use_info),
                );
            } else if UseInfo::truncation(&raw const use_info).is_used_as_word32() {
                if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger) {
                    if Type::is(&raw const output_type, (*(*this).cache).additive_safe_integer_feedback) {
                        op = SimplifiedOperatorBuilder::truncate_number_or_oddball_to_word32(Self::simplified(this));
                    } else {
                        op = SimplifiedOperatorBuilder::checked_truncate_tagged_to_word32(
                            Self::simplified(this),
                            CheckTaggedInputMode::AdditiveSafeInteger,
                            UseInfo::feedback(&raw const use_info),
                        );
                    }
                } else if Type::is(&raw const output_type, Type::number_or_oddball()) {
                    op = SimplifiedOperatorBuilder::truncate_number_or_oddball_to_word32(Self::simplified(this));
                } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Number) {
                    op = SimplifiedOperatorBuilder::checked_truncate_tagged_to_word32(
                        Self::simplified(this),
                        CheckTaggedInputMode::Number,
                        UseInfo::feedback(&raw const use_info),
                    );
                } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::NumberOrOddball) {
                    op = SimplifiedOperatorBuilder::checked_truncate_tagged_to_word32(
                        Self::simplified(this),
                        CheckTaggedInputMode::NumberOrOddball,
                        UseInfo::feedback(&raw const use_info),
                    );
                } else if Type::is(
                    &raw const output_type,
                    Type::union_(
                        Type::signed_small(),
                        Type::hole(),
                        MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                    ),
                ) {
                    op = SimplifiedOperatorBuilder::truncate_smi_or_hole_to_word32(Self::simplified(this));
                } else if Type::is(&raw const output_type, Type::number_or_oddball_or_hole()) {
                    op =
                        SimplifiedOperatorBuilder::truncate_number_or_oddball_or_hole_to_word32(Self::simplified(this));
                } else {
                    return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word32);
                }
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word32);
            }
        } else if matches!(output_rep, MachineRepresentation::Word32) {
            // Only the checked case should get here, the non-checked case is
            // handled in get_representation_for.
            if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall)
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Signed32)
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::ArrayIndex)
            {
                let identify_zeros = UseInfo::truncation(&raw const use_info).identifies_zero_and_minus_zero();
                if Type::is(&raw const output_type, Type::signed32())
                    || (identify_zeros && Type::is(&raw const output_type, Type::signed32_or_minus_zero()))
                {
                    return node;
                } else if Type::is(&raw const output_type, Type::unsigned32())
                    || (identify_zeros && Type::is(&raw const output_type, Type::unsigned32_or_minus_zero()))
                {
                    op = SimplifiedOperatorBuilder::checked_uint32_to_int32(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    );
                } else {
                    return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word32);
                }
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger)
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Number)
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::NumberOrOddball)
            {
                return node;
            }
        } else if matches!(output_rep, MachineRepresentation::Word8 | MachineRepresentation::Word16) {
            rt::dcheck!(matches!(UseInfo::representation(&raw const use_info), MachineRepresentation::Word32));
            rt::dcheck!(
                matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall)
                    || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Signed32)
                    || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger)
            );
            return node;
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if Type::is(&raw const output_type, Type::signed32())
                || (Type::is(&raw const output_type, Type::unsigned32())
                    && matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::None))
                || (Type::is(&raw const output_type, (*(*this).cache).safe_integer)
                    && UseInfo::truncation(&raw const use_info).is_used_as_word32())
            {
                op = MachineOperatorBuilder::truncate_int64_to_int32(Self::machine(this));
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::SignedSmall)
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Signed32)
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::ArrayIndex)
            {
                if Type::is(&raw const output_type, (*(*this).cache).positive_safe_integer) {
                    op = SimplifiedOperatorBuilder::checked_uint64_to_int32(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    );
                } else if Type::is(&raw const output_type, (*(*this).cache).safe_integer) {
                    op = SimplifiedOperatorBuilder::checked_int64_to_int32(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    );
                } else {
                    return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word32);
                }
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word32);
            }
        }
        if op.is_null() {
            return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word32);
        }
        Self::insert_conversion(this, node, op, use_node)
    }

    pub unsafe fn insert_conversion(
        this: *mut Self,
        node: *mut Node,
        op: *const Operator,
        use_node: *mut Node,
    ) -> *mut Node {
        if Operator::control_input_count(op) > 0 {
            // If the operator can deoptimize (which means it has control
            // input), we need to connect it to the effect and control chains.
            let effect = NodeProperties::get_effect_input(use_node, 0);
            let control = NodeProperties::get_control_input(use_node, 0);
            let conversion = TFGraph::new_node_with_3_nodes(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                op,
                node,
                effect,
                control,
            );
            NodeProperties::replace_effect_input(use_node, conversion, 0);
            return conversion;
        }
        TFGraph::new_node_with_node(MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph), op, node)
    }

    pub unsafe fn get_bit_representation_for(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcodeValue::HeapConstant => {
                let m = HeapObjectMatcher::new(node);
                if HeapObjectMatcher::is(
                    &raw const m,
                    &Handle::<HeapObject>::from_handle(FactoryBase::<Factory>::false_value(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    )),
                ) {
                    return Self::insert_type_override_for_verifier(
                        this,
                        &Type::constant_js_heap_broker_object_ref(
                            (*this).broker,
                            JSHeapBroker::false_value((*this).broker).base,
                            MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                        ),
                        MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0),
                    );
                } else if HeapObjectMatcher::is(
                    &raw const m,
                    &Handle::<HeapObject>::from_handle(FactoryBase::<Factory>::true_value(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    )),
                ) {
                    return Self::insert_type_override_for_verifier(
                        this,
                        &Type::constant_js_heap_broker_object_ref(
                            (*this).broker,
                            JSHeapBroker::true_value((*this).broker).base,
                            MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                        ),
                        MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 1),
                    );
                }
            }
            _ => {}
        }
        // Select the correct X -> Bit operator.
        let op: *const Operator = if Type::is(&raw const output_type, Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::dead_value(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    MachineRepresentation::Bit,
                    1,
                ),
                node,
            );
        } else if matches!(output_rep, MachineRepresentation::Tagged | MachineRepresentation::TaggedPointer) {
            if Type::is(&raw const output_type, Type::boolean_or_null_or_undefined()) {
                // true is the only trueish Oddball.
                SimplifiedOperatorBuilder::change_tagged_to_bit(Self::simplified(this))
            } else if matches!(output_rep, MachineRepresentation::Tagged)
                && Type::maybe(&raw const output_type, Type::signed_small())
            {
                SimplifiedOperatorBuilder::truncate_tagged_to_bit(Self::simplified(this))
            } else {
                // The {output_type} either doesn't include the Smi range,
                // or the {output_rep} is known to be tagged_pointer.
                SimplifiedOperatorBuilder::truncate_tagged_pointer_to_bit(Self::simplified(this))
            }
        } else if matches!(output_rep, MachineRepresentation::TaggedSigned) {
            node = TFGraph::new_node_with_2_nodes(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::word32_equal(Self::machine(this)),
                node,
                MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            );
            return TFGraph::new_node_with_2_nodes(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::word32_equal(Self::machine(this)),
                node,
                MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            );
        } else if is_word(output_rep) {
            node = TFGraph::new_node_with_2_nodes(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::word32_equal(Self::machine(this)),
                node,
                MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            );
            return TFGraph::new_node_with_2_nodes(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::word32_equal(Self::machine(this)),
                node,
                MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            );
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            node = TFGraph::new_node_with_2_nodes(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::word64_equal(Self::machine(this)),
                node,
                MachineGraph::int64_constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            );
            return TFGraph::new_node_with_2_nodes(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::word32_equal(Self::machine(this)),
                node,
                MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            );
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            node = TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::float32_abs(Self::machine(this)),
                node,
            );
            return TFGraph::new_node_with_2_nodes(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::float32_less_than(Self::machine(this)),
                MachineGraph::float32_constant(Self::jsgraph(this) as *mut MachineGraph, 0.0f64 as f32),
                node,
            );
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            node = TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::float64_abs(Self::machine(this)),
                node,
            );
            return TFGraph::new_node_with_2_nodes(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::float64_less_than(Self::machine(this)),
                MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, 0.0),
                node,
            );
        } else {
            return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Bit);
        };
        TFGraph::new_node_with_node(MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph), op, node)
    }

    pub unsafe fn get_word64_representation_for(
        this: *mut Self,
        mut node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_node: *mut Node,
        use_info: UseInfo,
    ) -> *mut Node {
        // Eagerly fold representation changes for constants.
        match Node::opcode(node) {
            IrOpcodeValue::Int32Constant
            | IrOpcodeValue::Int64Constant
            | IrOpcodeValue::Float32Constant
            | IrOpcodeValue::Float64Constant => {
                unreachable!();
            }
            IrOpcodeValue::NumberConstant => 'switch: {
                if !type_check_is_bigint(UseInfo::type_check(&raw const use_info)) {
                    let fv = *op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(node));
                    if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Unsigned64) {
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
                                    && matches!(
                                        UseInfo::minus_zero_check(&raw const use_info),
                                        CheckForMinusZeroMode::CheckForMinusZero
                                    )
                                {
                                    break 'switch;
                                }
                                return Self::insert_type_override_for_verifier(
                                    this,
                                    &NodeProperties::get_type(node),
                                    MachineGraph::uint64_constant(Self::jsgraph(this) as *mut MachineGraph, uv),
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
                            if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger) {
                                if iv < MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK
                                    || MAX_ADDITIVE_SAFE_INTEGER_FEEDBACK < iv
                                    || (iv == 0 && signbit_f64(fv))
                                {
                                    let unreachable = Self::insert_unconditional_deopt(
                                        this,
                                        use_node,
                                        DeoptimizeReason::NotAdditiveSafeInteger,
                                        UseInfo::feedback(&raw const use_info),
                                    );
                                    return TFGraph::new_node_with_node(
                                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                                        CommonOperatorBuilder::dead_value(
                                            MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                                            MachineRepresentation::Word64,
                                            1,
                                        ),
                                        unreachable,
                                    );
                                }
                            }
                            return Self::insert_type_override_for_verifier(
                                this,
                                &NodeProperties::get_type(node),
                                MachineGraph::int64_constant(Self::jsgraph(this) as *mut MachineGraph, iv),
                            );
                        }
                    }
                }
            }
            IrOpcodeValue::HeapConstant => {
                let m = HeapObjectMatcher::new(node);
                if ValueMatcher::has_resolved_value(&raw const m.base)
                    && ObjectRef::is_bigint(&HeapObjectMatcher::ref_(&raw const m, (*this).broker).base)
                    && (is64() && UseInfo::truncation(&raw const use_info).is_used_as_word64())
                {
                    let bigint = ObjectRef::as_bigint(&HeapObjectMatcher::ref_(&raw const m, (*this).broker).base);
                    return Self::insert_type_override_for_verifier(
                        this,
                        &NodeProperties::get_type(node),
                        MachineGraph::int64_constant(
                            Self::jsgraph(this) as *mut MachineGraph,
                            BigIntRef::as_uint64(&raw const bigint) as isize,
                        ),
                    );
                }
            }
            _ => {}
        }
        if type_check_is_bigint(UseInfo::type_check(&raw const use_info)) {
            // BigInts are only represented as tagged pointer and word64.
            if !can_be_tagged_pointer(output_rep) && !matches!(output_rep, MachineRepresentation::Word64) {
                rt::dcheck!(!Type::equals(&raw const output_type, Type::bigint()));
                let unreachable = Self::insert_unconditional_deopt(
                    this,
                    use_node,
                    DeoptimizeReason::NotABigInt,
                    UseInfo::feedback(&raw const use_info),
                );
                return TFGraph::new_node_with_node(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    CommonOperatorBuilder::dead_value(
                        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                        MachineRepresentation::Word64,
                        1,
                    ),
                    unreachable,
                );
            }
        }
        // Select the correct X -> Word64 operator.
        let op: *const Operator = if Type::is(&raw const output_type, Type::none()) {
            // This is an impossible value; it should not be used at runtime.
            return TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::dead_value(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    MachineRepresentation::Word64,
                    1,
                ),
                node,
            );
        } else if matches!(output_rep, MachineRepresentation::Bit) {
            check!(Type::is(&raw const output_type, Type::boolean()), c"output_type.Is(Type::Boolean())");
            let _cmp = cmp_ne_impl_type_check_kind(UseInfo::type_check(&raw const use_info), TypeCheckKind::None);
            rt::check!(_cmp, v8_fatal, c"use_info.type_check() != TypeCheckKind::kNone");
            let _cmp =
                cmp_ne_impl_type_check_kind(UseInfo::type_check(&raw const use_info), TypeCheckKind::NumberOrOddball);
            rt::check!(_cmp, v8_fatal, c"use_info.type_check() != TypeCheckKind::kNumberOrOddball");
            let _cmp = cmp_ne_impl_type_check_kind(UseInfo::type_check(&raw const use_info), TypeCheckKind::BigInt);
            rt::check!(_cmp, v8_fatal, c"use_info.type_check() != TypeCheckKind::kBigInt");
            let _cmp = cmp_ne_impl_type_check_kind(UseInfo::type_check(&raw const use_info), TypeCheckKind::BigInt64);
            rt::check!(_cmp, v8_fatal, c"use_info.type_check() != TypeCheckKind::kBigInt64");
            let unreachable =
                Self::insert_unconditional_deopt(this, use_node, DeoptimizeReason::NotASmi, &FeedbackSource::new());
            return TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::dead_value(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    MachineRepresentation::Word64,
                    1,
                ),
                unreachable,
            );
        } else if is_word(output_rep) {
            if Type::is(&raw const output_type, Type::unsigned32_or_minus_zero()) {
                // uint32 -> uint64
                check_implies!(
                    Type::maybe(&raw const output_type, Type::minus_zero()),
                    UseInfo::truncation(&raw const use_info).identifies_zero_and_minus_zero(),
                    c"output_type.Maybe(Type::MinusZero()) implies use_info.truncation().IdentifiesZeroAndMinusZero()"
                );
                MachineOperatorBuilder::change_uint32_to_uint64(Self::machine(this))
            } else if Type::is(&raw const output_type, Type::signed32_or_minus_zero()) {
                check_implies!(
                    Type::maybe(&raw const output_type, Type::minus_zero()),
                    UseInfo::truncation(&raw const use_info).identifies_zero_and_minus_zero(),
                    c"output_type.Maybe(Type::MinusZero()) implies use_info.truncation().IdentifiesZeroAndMinusZero()"
                );
                if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Unsigned64) {
                    SimplifiedOperatorBuilder::checked_int32_to_uint64(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else {
                    MachineOperatorBuilder::change_int32_to_int64(Self::machine(this))
                }
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger) {
                // If it is a word representation, but not word32 type, then it is not an
                // integer.
                let unreachable = Self::insert_unconditional_deopt(
                    this,
                    use_node,
                    DeoptimizeReason::NotAdditiveSafeInteger,
                    UseInfo::feedback(&raw const use_info),
                );
                return TFGraph::new_node_with_node(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    CommonOperatorBuilder::dead_value(
                        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                        output_rep,
                        1,
                    ),
                    unreachable,
                );
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else if matches!(output_rep, MachineRepresentation::Float32) {
            node = Self::insert_change_float32_to_float64(this, node);
            if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger) {
                if Type::is(&raw const output_type, (*(*this).cache).additive_safe_integer_feedback) {
                    MachineOperatorBuilder::change_float64_to_int64(Self::machine(this))
                } else {
                    SimplifiedOperatorBuilder::checked_float64_to_additive_safe_integer(
                        Self::simplified(this),
                        if Type::maybe(&raw const output_type, Type::minus_zero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Signed64)
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::ArrayIndex)
            {
                if Type::is(&raw const output_type, (*(*this).cache).double_representable_int64) {
                    MachineOperatorBuilder::change_float64_to_int64(Self::machine(this))
                } else if Type::is(&raw const output_type, (*(*this).cache).double_representable_int64_or_minus_zero)
                    && UseInfo::truncation(&raw const use_info).identifies_zero_and_minus_zero()
                {
                    MachineOperatorBuilder::truncate_float64_to_int64(
                        Self::machine(this),
                        TruncateKind::ArchitectureDefault,
                    )
                } else {
                    SimplifiedOperatorBuilder::checked_float64_to_int64(
                        Self::simplified(this),
                        if Type::maybe(&raw const output_type, Type::minus_zero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Unsigned64) {
                if Type::is(&raw const output_type, (*(*this).cache).double_representable_uint64) {
                    MachineOperatorBuilder::change_float64_to_uint64(Self::machine(this))
                } else {
                    SimplifiedOperatorBuilder::checked_float64_to_uint64(
                        Self::simplified(this),
                        if Type::maybe(&raw const output_type, Type::minus_zero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if Type::is(&raw const output_type, (*(*this).cache).double_representable_int64) {
                MachineOperatorBuilder::change_float64_to_int64(Self::machine(this))
            } else if Type::is(&raw const output_type, (*(*this).cache).double_representable_int64_or_minus_zero)
                && UseInfo::truncation(&raw const use_info).identifies_zero_and_minus_zero()
            {
                MachineOperatorBuilder::truncate_float64_to_int64(
                    Self::machine(this),
                    TruncateKind::ArchitectureDefault,
                )
            } else if Type::is(&raw const output_type, (*(*this).cache).double_representable_uint64) {
                MachineOperatorBuilder::change_float64_to_uint64(Self::machine(this))
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else if matches!(output_rep, MachineRepresentation::Float64) {
            if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger) {
                if Type::is(&raw const output_type, (*(*this).cache).additive_safe_integer_feedback) {
                    MachineOperatorBuilder::change_float64_to_int64(Self::machine(this))
                } else {
                    SimplifiedOperatorBuilder::checked_float64_to_additive_safe_integer(
                        Self::simplified(this),
                        if Type::maybe(&raw const output_type, Type::minus_zero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Signed64)
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::ArrayIndex)
            {
                if Type::is(&raw const output_type, (*(*this).cache).double_representable_int64) {
                    MachineOperatorBuilder::change_float64_to_int64(Self::machine(this))
                } else if Type::is(&raw const output_type, (*(*this).cache).double_representable_int64_or_minus_zero)
                    && UseInfo::truncation(&raw const use_info).identifies_zero_and_minus_zero()
                {
                    MachineOperatorBuilder::truncate_float64_to_int64(
                        Self::machine(this),
                        TruncateKind::ArchitectureDefault,
                    )
                } else {
                    SimplifiedOperatorBuilder::checked_float64_to_int64(
                        Self::simplified(this),
                        if Type::maybe(&raw const output_type, Type::minus_zero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Unsigned64) {
                if Type::is(&raw const output_type, (*(*this).cache).double_representable_uint64) {
                    MachineOperatorBuilder::change_float64_to_uint64(Self::machine(this))
                } else {
                    SimplifiedOperatorBuilder::checked_float64_to_uint64(
                        Self::simplified(this),
                        if Type::maybe(&raw const output_type, Type::minus_zero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if Type::is(&raw const output_type, (*(*this).cache).double_representable_int64) {
                MachineOperatorBuilder::change_float64_to_int64(Self::machine(this))
            } else if Type::is(&raw const output_type, (*(*this).cache).double_representable_int64_or_minus_zero)
                && UseInfo::truncation(&raw const use_info).identifies_zero_and_minus_zero()
            {
                MachineOperatorBuilder::truncate_float64_to_int64(
                    Self::machine(this),
                    TruncateKind::ArchitectureDefault,
                )
            } else if Type::is(&raw const output_type, (*(*this).cache).double_representable_uint64) {
                MachineOperatorBuilder::change_float64_to_uint64(Self::machine(this))
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else if matches!(output_rep, MachineRepresentation::TaggedSigned) {
            if Type::is(&raw const output_type, Type::signed_small()) {
                if output_type.is_range() && RangeType::min(Type::as_range(&raw const output_type)) >= 0.0 {
                    node = Self::insert_change_tagged_signed_to_int32(this, node);
                    MachineOperatorBuilder::change_uint32_to_uint64(Self::machine(this))
                } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Unsigned64) {
                    node = Self::insert_change_tagged_signed_to_int32(this, node);
                    SimplifiedOperatorBuilder::checked_int32_to_uint64(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else {
                    SimplifiedOperatorBuilder::change_tagged_signed_to_int64(Self::simplified(this))
                }
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else if is_any_tagged(output_rep)
            && ((is64()
                && UseInfo::truncation(&raw const use_info).is_used_as_word64()
                && (matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::BigInt)
                    || Type::is(&raw const output_type, Type::bigint())))
                || matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::BigInt64))
        {
            node = Self::get_tagged_pointer_representation_for(this, node, output_rep, output_type, use_node, use_info);
            SimplifiedOperatorBuilder::truncate_bigint_to_word64(Self::simplified(this))
        } else if can_be_tagged_pointer(output_rep) {
            if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger) {
                if Type::is(&raw const output_type, (*(*this).cache).additive_safe_integer_feedback) {
                    SimplifiedOperatorBuilder::change_tagged_to_int64(Self::simplified(this))
                } else {
                    SimplifiedOperatorBuilder::checked_tagged_to_additive_safe_integer(
                        Self::simplified(this),
                        if Type::maybe(&raw const output_type, Type::minus_zero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Signed64) {
                if Type::is(&raw const output_type, (*(*this).cache).double_representable_int64) {
                    SimplifiedOperatorBuilder::change_tagged_to_int64(Self::simplified(this))
                } else if Type::is(&raw const output_type, (*(*this).cache).double_representable_int64_or_minus_zero)
                    && UseInfo::truncation(&raw const use_info).identifies_zero_and_minus_zero()
                {
                    node = Self::insert_change_tagged_to_float64(this, node);
                    MachineOperatorBuilder::truncate_float64_to_int64(
                        Self::machine(this),
                        TruncateKind::ArchitectureDefault,
                    )
                } else {
                    SimplifiedOperatorBuilder::checked_tagged_to_int64(
                        Self::simplified(this),
                        if Type::maybe(&raw const output_type, Type::minus_zero()) {
                            UseInfo::minus_zero_check(&raw const use_info)
                        } else {
                            CheckForMinusZeroMode::DontCheckForMinusZero
                        },
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Unsigned64) {
                SimplifiedOperatorBuilder::checked_tagged_to_uint64(
                    Self::simplified(this),
                    if Type::maybe(&raw const output_type, Type::minus_zero()) {
                        UseInfo::minus_zero_check(&raw const use_info)
                    } else {
                        CheckForMinusZeroMode::DontCheckForMinusZero
                    },
                    UseInfo::feedback(&raw const use_info),
                )
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::ArrayIndex) {
                SimplifiedOperatorBuilder::checked_tagged_to_array_index(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                )
            } else if Type::is(&raw const output_type, (*(*this).cache).double_representable_int64) {
                SimplifiedOperatorBuilder::change_tagged_to_int64(Self::simplified(this))
            } else if Type::is(&raw const output_type, (*(*this).cache).double_representable_int64_or_minus_zero)
                && UseInfo::truncation(&raw const use_info).identifies_zero_and_minus_zero()
            {
                node = Self::insert_change_tagged_to_float64(this, node);
                MachineOperatorBuilder::truncate_float64_to_int64(
                    Self::machine(this),
                    TruncateKind::ArchitectureDefault,
                )
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else if matches!(output_rep, MachineRepresentation::Word64) {
            if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::AdditiveSafeInteger) {
                if Type::is(&raw const output_type, (*(*this).cache).additive_safe_integer_feedback) {
                    return node;
                } else {
                    SimplifiedOperatorBuilder::checked_int64_to_additive_safe_integer(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                }
            } else if matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::Unsigned64) {
                SimplifiedOperatorBuilder::checked_int64_to_uint64(
                    Self::simplified(this),
                    UseInfo::feedback(&raw const use_info),
                )
            } else if type_check_is_bigint(UseInfo::type_check(&raw const use_info)) {
                if Type::is(&raw const output_type, Type::unsigned_bigint64())
                    && matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::BigInt64)
                {
                    SimplifiedOperatorBuilder::checked_uint64_to_int64(
                        Self::simplified(this),
                        UseInfo::feedback(&raw const use_info),
                    )
                } else if (Type::is(&raw const output_type, Type::bigint())
                    && matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::BigInt))
                    || (Type::is(&raw const output_type, Type::signed_bigint64())
                        && matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::BigInt64))
                {
                    return node;
                } else {
                    rt::dcheck!(
                        output_type.ne(Type::bigint())
                            || !matches!(UseInfo::type_check(&raw const use_info), TypeCheckKind::BigInt64)
                    );
                    let unreachable = Self::insert_unconditional_deopt(
                        this,
                        use_node,
                        DeoptimizeReason::NotABigInt,
                        UseInfo::feedback(&raw const use_info),
                    );
                    return TFGraph::new_node_with_node(
                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                        CommonOperatorBuilder::dead_value(
                            MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                            MachineRepresentation::Word64,
                            1,
                        ),
                        unreachable,
                    );
                }
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else if matches!(output_rep, MachineRepresentation::SandboxedPointer) {
            if Type::is(&raw const output_type, Type::sandboxed_pointer()) {
                return node;
            } else {
                return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word64);
            }
        } else {
            return Self::type_error(this, node, output_rep, output_type, MachineRepresentation::Word64);
        };
        Self::insert_conversion(this, node, op, use_node)
    }

    pub unsafe fn int32_operator_for(this: *mut Self, opcode: IrOpcodeValue) -> *const Operator {
        match opcode {
            // Fall through.
            IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeSmallIntegerAdd
            | IrOpcodeValue::NumberAdd => MachineOperatorBuilder::int32_add(Self::machine(this)),
            // Fall through.
            IrOpcodeValue::SpeculativeNumberSubtract
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeSmallIntegerSubtract
            | IrOpcodeValue::NumberSubtract => MachineOperatorBuilder::int32_sub(Self::machine(this)),
            IrOpcodeValue::SpeculativeNumberMultiply | IrOpcodeValue::NumberMultiply => {
                MachineOperatorBuilder::int32_mul(Self::machine(this))
            }
            IrOpcodeValue::SpeculativeNumberDivide | IrOpcodeValue::NumberDivide => {
                MachineOperatorBuilder::int32_div(Self::machine(this))
            }
            IrOpcodeValue::SpeculativeNumberModulus | IrOpcodeValue::NumberModulus => {
                MachineOperatorBuilder::int32_mod(Self::machine(this))
            }
            // Fall through.
            IrOpcodeValue::SpeculativeNumberBitwiseOr | IrOpcodeValue::NumberBitwiseOr => {
                MachineOperatorBuilder::word32_or(Self::machine(this))
            }
            // Fall through.
            IrOpcodeValue::SpeculativeNumberBitwiseXor | IrOpcodeValue::NumberBitwiseXor => {
                MachineOperatorBuilder::word32_xor(Self::machine(this))
            }
            // Fall through.
            IrOpcodeValue::SpeculativeNumberBitwiseAnd | IrOpcodeValue::NumberBitwiseAnd => {
                MachineOperatorBuilder::word32_and(Self::machine(this))
            }
            IrOpcodeValue::NumberEqual | IrOpcodeValue::SpeculativeNumberEqual => {
                MachineOperatorBuilder::word32_equal(Self::machine(this))
            }
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::SpeculativeNumberLessThan => {
                MachineOperatorBuilder::int32_less_than(Self::machine(this))
            }
            IrOpcodeValue::NumberLessThanOrEqual | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                MachineOperatorBuilder::int32_less_than_or_equal(Self::machine(this))
            }
            _ => unreachable!(),
        }
    }

    pub unsafe fn int32_overflow_operator_for(this: *mut Self, opcode: IrOpcodeValue) -> *const Operator {
        match opcode {
            IrOpcodeValue::SpeculativeSmallIntegerAdd => {
                SimplifiedOperatorBuilder::checked_int32_add(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeSmallIntegerSubtract => {
                SimplifiedOperatorBuilder::checked_int32_sub(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeNumberDivide => {
                SimplifiedOperatorBuilder::checked_int32_div(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeNumberModulus => {
                SimplifiedOperatorBuilder::checked_int32_mod(Self::simplified(this))
            }
            _ => unreachable!(),
        }
    }

    pub unsafe fn additive_safe_integer_overflow_operator_for(
        this: *mut Self,
        opcode: IrOpcodeValue,
    ) -> *const Operator {
        match opcode {
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd => {
                SimplifiedOperatorBuilder::checked_additive_safe_integer_add(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract => {
                SimplifiedOperatorBuilder::checked_additive_safe_integer_sub(Self::simplified(this))
            }
            _ => unreachable!(),
        }
    }

    pub unsafe fn int64_operator_for(this: *mut Self, opcode: IrOpcodeValue) -> *const Operator {
        match opcode {
            // Fall through.
            IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeSmallIntegerAdd
            | IrOpcodeValue::NumberAdd
            | IrOpcodeValue::SpeculativeBigIntAdd => MachineOperatorBuilder::int64_add(Self::machine(this)),
            // Fall through.
            IrOpcodeValue::SpeculativeNumberSubtract
            | IrOpcodeValue::SpeculativeSmallIntegerSubtract
            | IrOpcodeValue::NumberSubtract
            | IrOpcodeValue::SpeculativeBigIntSubtract => MachineOperatorBuilder::int64_sub(Self::machine(this)),
            IrOpcodeValue::SpeculativeBigIntMultiply => MachineOperatorBuilder::int64_mul(Self::machine(this)),
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd => MachineOperatorBuilder::word64_and(Self::machine(this)),
            IrOpcodeValue::SpeculativeBigIntBitwiseOr => MachineOperatorBuilder::word64_or(Self::machine(this)),
            IrOpcodeValue::SpeculativeBigIntBitwiseXor => MachineOperatorBuilder::word64_xor(Self::machine(this)),
            IrOpcodeValue::SpeculativeBigIntEqual => MachineOperatorBuilder::word64_equal(Self::machine(this)),
            IrOpcodeValue::SpeculativeBigIntLessThan => MachineOperatorBuilder::int64_less_than(Self::machine(this)),
            IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => {
                MachineOperatorBuilder::int64_less_than_or_equal(Self::machine(this))
            }
            _ => unreachable!(),
        }
    }

    pub unsafe fn int64_overflow_operator_for(this: *mut Self, opcode: IrOpcodeValue) -> *const Operator {
        match opcode {
            IrOpcodeValue::SpeculativeBigIntAdd => SimplifiedOperatorBuilder::checked_int64_add(Self::simplified(this)),
            IrOpcodeValue::SpeculativeBigIntSubtract => {
                SimplifiedOperatorBuilder::checked_int64_sub(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeBigIntMultiply => {
                SimplifiedOperatorBuilder::checked_int64_mul(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeBigIntDivide => {
                SimplifiedOperatorBuilder::checked_int64_div(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeBigIntModulus => {
                SimplifiedOperatorBuilder::checked_int64_mod(Self::simplified(this))
            }
            _ => unreachable!(),
        }
    }

    pub unsafe fn bigint_operator_for(this: *mut Self, opcode: IrOpcodeValue) -> *const Operator {
        match opcode {
            IrOpcodeValue::SpeculativeBigIntAdd => SimplifiedOperatorBuilder::bigint_add(Self::simplified(this)),
            IrOpcodeValue::SpeculativeBigIntSubtract => {
                SimplifiedOperatorBuilder::bigint_subtract(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeBigIntMultiply => {
                SimplifiedOperatorBuilder::bigint_multiply(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeBigIntDivide => SimplifiedOperatorBuilder::bigint_divide(Self::simplified(this)),
            IrOpcodeValue::SpeculativeBigIntModulus => {
                SimplifiedOperatorBuilder::bigint_modulus(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd => {
                SimplifiedOperatorBuilder::bigint_bitwise_and(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseOr => {
                SimplifiedOperatorBuilder::bigint_bitwise_or(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseXor => {
                SimplifiedOperatorBuilder::bigint_bitwise_xor(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeBigIntShiftLeft => {
                SimplifiedOperatorBuilder::bigint_shift_left(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeBigIntShiftRight => {
                SimplifiedOperatorBuilder::bigint_shift_right(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeBigIntEqual => SimplifiedOperatorBuilder::bigint_equal(Self::simplified(this)),
            IrOpcodeValue::SpeculativeBigIntLessThan => {
                SimplifiedOperatorBuilder::bigint_less_than(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => {
                SimplifiedOperatorBuilder::bigint_less_than_or_equal(Self::simplified(this))
            }
            _ => unreachable!(),
        }
    }

    pub unsafe fn tagged_signed_operator_for(this: *mut Self, opcode: IrOpcodeValue) -> *const Operator {
        match opcode {
            IrOpcodeValue::SpeculativeNumberLessThan => MachineOperatorBuilder::int32_less_than(Self::machine(this)),
            IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                MachineOperatorBuilder::int32_less_than_or_equal(Self::machine(this))
            }
            IrOpcodeValue::SpeculativeNumberEqual => MachineOperatorBuilder::word32_equal(Self::machine(this)),
            _ => unreachable!(),
        }
    }

    pub unsafe fn uint32_operator_for(this: *mut Self, opcode: IrOpcodeValue) -> *const Operator {
        match opcode {
            IrOpcodeValue::NumberAdd => MachineOperatorBuilder::int32_add(Self::machine(this)),
            IrOpcodeValue::NumberSubtract => MachineOperatorBuilder::int32_sub(Self::machine(this)),
            IrOpcodeValue::SpeculativeNumberMultiply | IrOpcodeValue::NumberMultiply => {
                MachineOperatorBuilder::int32_mul(Self::machine(this))
            }
            IrOpcodeValue::SpeculativeNumberDivide | IrOpcodeValue::NumberDivide => {
                MachineOperatorBuilder::uint32_div(Self::machine(this))
            }
            IrOpcodeValue::SpeculativeNumberModulus | IrOpcodeValue::NumberModulus => {
                MachineOperatorBuilder::uint32_mod(Self::machine(this))
            }
            IrOpcodeValue::NumberEqual | IrOpcodeValue::SpeculativeNumberEqual => {
                MachineOperatorBuilder::word32_equal(Self::machine(this))
            }
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::SpeculativeNumberLessThan => {
                MachineOperatorBuilder::uint32_less_than(Self::machine(this))
            }
            IrOpcodeValue::NumberLessThanOrEqual | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                MachineOperatorBuilder::uint32_less_than_or_equal(Self::machine(this))
            }
            IrOpcodeValue::NumberClz32 => MachineOperatorBuilder::word32_clz(Self::machine(this)),
            IrOpcodeValue::NumberImul => MachineOperatorBuilder::int32_mul(Self::machine(this)),
            _ => unreachable!(),
        }
    }

    pub unsafe fn uint32_overflow_operator_for(this: *mut Self, opcode: IrOpcodeValue) -> *const Operator {
        match opcode {
            IrOpcodeValue::SpeculativeNumberDivide => {
                SimplifiedOperatorBuilder::checked_uint32_div(Self::simplified(this))
            }
            IrOpcodeValue::SpeculativeNumberModulus => {
                SimplifiedOperatorBuilder::checked_uint32_mod(Self::simplified(this))
            }
            _ => unreachable!(),
        }
    }

    pub unsafe fn float64_operator_for(this: *mut Self, opcode: IrOpcodeValue) -> *const Operator {
        match opcode {
            IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeSmallIntegerAdd
            | IrOpcodeValue::NumberAdd => MachineOperatorBuilder::float64_add(Self::machine(this)),
            IrOpcodeValue::SpeculativeNumberSubtract
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeSmallIntegerSubtract
            | IrOpcodeValue::NumberSubtract => MachineOperatorBuilder::float64_sub(Self::machine(this)),
            IrOpcodeValue::SpeculativeNumberMultiply | IrOpcodeValue::NumberMultiply => {
                MachineOperatorBuilder::float64_mul(Self::machine(this))
            }
            IrOpcodeValue::SpeculativeNumberDivide | IrOpcodeValue::NumberDivide => {
                MachineOperatorBuilder::float64_div(Self::machine(this))
            }
            IrOpcodeValue::SpeculativeNumberModulus | IrOpcodeValue::NumberModulus => {
                MachineOperatorBuilder::float64_mod(Self::machine(this))
            }
            IrOpcodeValue::NumberEqual | IrOpcodeValue::SpeculativeNumberEqual => {
                MachineOperatorBuilder::float64_equal(Self::machine(this))
            }
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::SpeculativeNumberLessThan => {
                MachineOperatorBuilder::float64_less_than(Self::machine(this))
            }
            IrOpcodeValue::NumberLessThanOrEqual | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                MachineOperatorBuilder::float64_less_than_or_equal(Self::machine(this))
            }
            IrOpcodeValue::NumberAbs => MachineOperatorBuilder::float64_abs(Self::machine(this)),
            IrOpcodeValue::NumberAcos => MachineOperatorBuilder::float64_acos(Self::machine(this)),
            IrOpcodeValue::NumberAcosh => MachineOperatorBuilder::float64_acosh(Self::machine(this)),
            IrOpcodeValue::NumberAsin => MachineOperatorBuilder::float64_asin(Self::machine(this)),
            IrOpcodeValue::NumberAsinh => MachineOperatorBuilder::float64_asinh(Self::machine(this)),
            IrOpcodeValue::NumberAtan => MachineOperatorBuilder::float64_atan(Self::machine(this)),
            IrOpcodeValue::NumberAtanh => MachineOperatorBuilder::float64_atanh(Self::machine(this)),
            IrOpcodeValue::NumberAtan2 => MachineOperatorBuilder::float64_atan2(Self::machine(this)),
            IrOpcodeValue::NumberCbrt => MachineOperatorBuilder::float64_cbrt(Self::machine(this)),
            IrOpcodeValue::NumberCeil => MachineOperatorBuilder::float64_round_up(Self::machine(this)).placeholder(),
            IrOpcodeValue::NumberCos => MachineOperatorBuilder::float64_cos(Self::machine(this)),
            IrOpcodeValue::NumberCosh => MachineOperatorBuilder::float64_cosh(Self::machine(this)),
            IrOpcodeValue::NumberExp => MachineOperatorBuilder::float64_exp(Self::machine(this)),
            IrOpcodeValue::NumberExpm1 => MachineOperatorBuilder::float64_expm1(Self::machine(this)),
            IrOpcodeValue::NumberFloor => MachineOperatorBuilder::float64_round_down(Self::machine(this)).placeholder(),
            IrOpcodeValue::NumberFround => MachineOperatorBuilder::truncate_float64_to_float32(Self::machine(this)),
            IrOpcodeValue::NumberLog => MachineOperatorBuilder::float64_log(Self::machine(this)),
            IrOpcodeValue::NumberLog1p => MachineOperatorBuilder::float64_log1p(Self::machine(this)),
            IrOpcodeValue::NumberLog2 => MachineOperatorBuilder::float64_log2(Self::machine(this)),
            IrOpcodeValue::NumberLog10 => MachineOperatorBuilder::float64_log10(Self::machine(this)),
            IrOpcodeValue::NumberMax => MachineOperatorBuilder::float64_max(Self::machine(this)),
            IrOpcodeValue::NumberMin => MachineOperatorBuilder::float64_min(Self::machine(this)),
            IrOpcodeValue::SpeculativeNumberPow | IrOpcodeValue::NumberPow => {
                MachineOperatorBuilder::float64_pow(Self::machine(this))
            }
            IrOpcodeValue::NumberSin => MachineOperatorBuilder::float64_sin(Self::machine(this)),
            IrOpcodeValue::NumberSinh => MachineOperatorBuilder::float64_sinh(Self::machine(this)),
            IrOpcodeValue::NumberSqrt => MachineOperatorBuilder::float64_sqrt(Self::machine(this)),
            IrOpcodeValue::NumberTan => MachineOperatorBuilder::float64_tan(Self::machine(this)),
            IrOpcodeValue::NumberTanh => MachineOperatorBuilder::float64_tanh(Self::machine(this)),
            IrOpcodeValue::NumberTrunc => {
                MachineOperatorBuilder::float64_round_truncate(Self::machine(this)).placeholder()
            }
            IrOpcodeValue::NumberSilenceNaN => MachineOperatorBuilder::float64_silence_nan(Self::machine(this)),
            _ => unreachable!(),
        }
    }

    pub unsafe fn type_error(
        this: *mut Self,
        node: *mut Node,
        output_rep: MachineRepresentation,
        output_type: Type,
        use_: MachineRepresentation,
    ) -> *mut Node {
        (*this).type_error = true;
        if !(*this).testing_type_errors {
            rt::object!(out_str = ostringstream::construct());
            print_str(print_machine_representation(out_str as *mut ostream, output_rep), c" (".as_ptr());
            Type::print_to(&raw const output_type, out_str as *mut ostream);
            print_str(out_str as *mut ostream, c")".as_ptr());
            rt::object!(use_str = ostringstream::construct());
            print_machine_representation(use_str as *mut ostream, use_);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                v8_fatal(
                    c"RepresentationChangerError: node #%d:%s of %s cannot be changed to %s".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        string::c_str_i8({
                            ostringstream::str(t.p(), out_str);
                            t.live()
                        }),
                        string::c_str_i8({
                            ostringstream::str(t_2.p(), use_str);
                            t_2.live()
                        })
                    ),
                )
            }
        }
        node
    }

    pub unsafe fn insert_change_bit_to_tagged(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::new_node_with_node(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            SimplifiedOperatorBuilder::change_bit_to_tagged(Self::simplified(this)),
            node,
        )
    }

    pub unsafe fn insert_change_float32_to_float64(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::new_node_with_node(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            MachineOperatorBuilder::change_float32_to_float64(Self::machine(this)),
            node,
        )
    }

    pub unsafe fn insert_change_float64_to_uint32(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::new_node_with_node(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            MachineOperatorBuilder::change_float64_to_uint32(Self::machine(this)),
            node,
        )
    }

    pub unsafe fn insert_change_float64_to_int32(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::new_node_with_node(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            MachineOperatorBuilder::change_float64_to_int32(Self::machine(this)),
            node,
        )
    }

    pub unsafe fn insert_change_int32_to_float64(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::new_node_with_node(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            MachineOperatorBuilder::change_int32_to_float64(Self::machine(this)),
            node,
        )
    }

    pub unsafe fn insert_change_tagged_signed_to_int32(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::new_node_with_node(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            SimplifiedOperatorBuilder::change_tagged_signed_to_int32(Self::simplified(this)),
            node,
        )
    }

    pub unsafe fn insert_change_tagged_to_float64(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::new_node_with_node(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            SimplifiedOperatorBuilder::change_tagged_to_float64(Self::simplified(this)),
            node,
        )
    }

    pub unsafe fn insert_change_uint32_to_float64(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::new_node_with_node(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            MachineOperatorBuilder::change_uint32_to_float64(Self::machine(this)),
            node,
        )
    }

    pub unsafe fn insert_truncate_int64_to_int32(this: *mut Self, node: *mut Node) -> *mut Node {
        TFGraph::new_node_with_node(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            MachineOperatorBuilder::truncate_int64_to_int32(Self::machine(this)),
            node,
        )
    }

    pub unsafe fn insert_checked_float64_to_int32(
        this: *mut Self,
        node: *mut Node,
        check: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
        use_node: *mut Node,
    ) -> *mut Node {
        Self::insert_conversion(
            this,
            node,
            SimplifiedOperatorBuilder::checked_float64_to_int32(Self::simplified(this), check, feedback),
            use_node,
        )
    }

    pub unsafe fn ieee754_fp16_raw_bits_to_fp32_raw_bits_code(this: *mut Self) -> *mut Node {
        if !(*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_code.is_set() {
            SetOncePointer::set(
                &raw mut (*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_code,
                MachineGraph::external_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    ExternalReference::ieee754_fp16_raw_bits_to_fp32_raw_bits(),
                ),
            );
        }
        (*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_code.get()
    }

    pub unsafe fn ieee754_fp64_to_fp16_raw_bits_code(this: *mut Self) -> *mut Node {
        if !(*this).ieee754_fp64_to_fp16_raw_bits_code.is_set() {
            SetOncePointer::set(
                &raw mut (*this).ieee754_fp64_to_fp16_raw_bits_code,
                MachineGraph::external_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    ExternalReference::ieee754_fp64_to_fp16_raw_bits(),
                ),
            );
        }
        (*this).ieee754_fp64_to_fp16_raw_bits_code.get()
    }

    pub unsafe fn ieee754_fp16_raw_bits_to_fp32_raw_bits_operator(this: *mut Self) -> *const Operator {
        if !(*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_operator.is_set() {
            let graph_zone = MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph);
            let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(graph_zone, 1, 1);
            SignatureBuilder::add_return(&raw mut builder, MachineType::Uint32());
            SignatureBuilder::add_param(&raw mut builder, MachineType::Uint32());
            let desc = Linkage::get_simplified_c_descriptor(
                graph_zone,
                SignatureBuilder::get(&raw const builder),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
            );
            SetOncePointer::set(
                &raw mut (*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_operator,
                CommonOperatorBuilder::call(MachineGraph::common(Self::jsgraph(this) as *const MachineGraph), desc),
            );
        }
        (*this).ieee754_fp16_raw_bits_to_fp32_raw_bits_operator.get()
    }

    pub unsafe fn ieee754_fp64_to_fp16_raw_bits_operator(this: *mut Self) -> *const Operator {
        if !(*this).ieee754_fp64_to_fp16_raw_bits_operator.is_set() {
            let graph_zone = MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph);
            let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(graph_zone, 1, 1);
            SignatureBuilder::add_return(&raw mut builder, MachineType::Uint32());
            SignatureBuilder::add_param(&raw mut builder, MachineType::Float64());
            let desc = Linkage::get_simplified_c_descriptor(
                graph_zone,
                SignatureBuilder::get(&raw const builder),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
            );
            SetOncePointer::set(
                &raw mut (*this).ieee754_fp64_to_fp16_raw_bits_operator,
                CommonOperatorBuilder::call(MachineGraph::common(Self::jsgraph(this) as *const MachineGraph), desc),
            );
        }
        (*this).ieee754_fp64_to_fp16_raw_bits_operator.get()
    }

    pub unsafe fn insert_change_float16_raw_bits_to_float64_fallback(this: *mut Self, node: *mut Node) -> *mut Node {
        // Replace the op directly if the underlying architecture has support.
        rt::dcheck!(!MachineOperatorBuilder::change_float16_raw_bits_to_float64(Self::machine(this)).is_supported());
        rt::dcheck!(0 == Operator::control_input_count(Self::ieee754_fp16_raw_bits_to_fp32_raw_bits_operator(this)));
        // On architectures that don't have fp16 support, Float16Array elements are
        // loaded as raw bits in a word16, converted to float32 in software, then
        // converted to float64.
        let float32_raw_bits = TFGraph::new_node_with_2_nodes(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            Self::ieee754_fp16_raw_bits_to_fp32_raw_bits_operator(this),
            Self::ieee754_fp16_raw_bits_to_fp32_raw_bits_code(this),
            node,
        );
        Self::insert_change_float32_to_float64(
            this,
            TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                MachineOperatorBuilder::bitcast_int32_to_float32(Self::machine(this)),
                float32_raw_bits,
            ),
        )
    }

    pub unsafe fn insert_truncate_float64_to_float16_raw_bits_fallback(this: *mut Self, node: *mut Node) -> *mut Node {
        // Use the op directly if the underlying architecture has support.
        rt::dcheck!(!MachineOperatorBuilder::truncate_float64_to_float16_raw_bits(Self::machine(this)).is_supported());
        rt::dcheck!(0 == Operator::control_input_count(Self::ieee754_fp64_to_fp16_raw_bits_operator(this)));
        // On architectures that don't have fp16 support, the input to be stored in
        // Float16Array elements are converted from float64 to float16 in software.
        TFGraph::new_node_with_2_nodes(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            Self::ieee754_fp64_to_fp16_raw_bits_operator(this),
            Self::ieee754_fp64_to_fp16_raw_bits_code(this),
            node,
        )
    }

    pub unsafe fn insert_type_override_for_verifier(
        this: *mut Self,
        type_: *const Type,
        mut node: *mut Node,
    ) -> *mut Node {
        if Self::verification_enabled(this) {
            rt::dcheck!(!(*type_).is_invalid());
            node = TFGraph::new_node_with_node(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::sl_verifier_hint(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    ptr::null(),
                    &optional::from_value_2(*type_),
                ),
                node,
            );
            SimplifiedLoweringVerifier::record_hint((*this).verifier, node);
        }
        node
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSHeapBroker::isolate((*this).broker) }
}
