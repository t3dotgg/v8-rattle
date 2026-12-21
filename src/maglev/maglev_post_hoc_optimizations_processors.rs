// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-post-hoc-optimizations-processors.h

use std::marker::PhantomData;
use crate::imports::cout;
use crate::lib::array::{array, array_0_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{eq, ne};
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::ostream::{ostream, print_str, shl, shl_3, shl_stdout_stream};
use crate::lib::ranges::eq_iterator;
use crate::lib::tuple::{apply, apply_4, apply_move, apply_move_check_type, tuple_1_4};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::enum_set::UseRepresentationSet;
use crate::src::base::small_vector::SmallVector;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{HeapObjectRef, InternalizedStringRef};
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::copies::lib::tuple::{
    TupleBool, TupleCheckType, TupleDeoptimizeReason, TupleFloat64RoundKind, TupleIeee754Function,
    TupleIeee754Function_2, TupleLiteralFlag, TupleNameRef, TupleNumberConversionMode, TupleObjectConversion,
    TupleOperation, TupleStringEqualInputMode, apply_tuple,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_cse::{
    canonicalize_commutative, hash_node, hash_node_assert_int32, hash_node_assert_peeled,
    hash_node_bigint_binary_operation, hash_node_bigint_compare, hash_node_check_detectable_callable,
    hash_node_check_dynamic_value, hash_node_check_float64_same_value, hash_node_check_instance_type,
    hash_node_check_int32_condition, hash_node_check_js_data_view_bounds,
    hash_node_check_js_receiver_or_null_or_undefined, hash_node_check_number, hash_node_check_string,
    hash_node_check_string_or_oddball, hash_node_check_string_or_string_wrapper, hash_node_check_symbol,
    hash_node_check_value, hash_node_check_value_equals_int32, hash_node_check_value_equals_string,
    hash_node_checked_internalized_string, hash_node_checked_number_or_oddball_to_float64,
    hash_node_checked_number_or_oddball_to_holey_float64, hash_node_checked_object_to_index, hash_node_float64_compare,
    hash_node_float64_ieee754_binary, hash_node_float64_ieee754_unary, hash_node_float64_round,
    hash_node_float64_to_boolean, hash_node_float64_to_silenced_float64, hash_node_float64_to_tagged,
    hash_node_holey_float64_to_tagged, hash_node_int32_compare, hash_node_int32_to_boolean, hash_node_int32_to_number,
    hash_node_int_ptr_to_boolean, hash_node_string_equal, hash_node_test_type_of, hash_node_test_undetectable,
    hash_node_throw_reference_error_if_tdz_hole, hash_node_to_boolean, hash_node_to_boolean_logical_not,
    hash_node_truncate_checked_number_or_oddball_to_int32, hash_node_truncate_unsafe_number_or_oddball_to_int32,
    hash_node_unsafe_number_or_oddball_to_float64, hash_node_unsafe_number_or_oddball_to_holey_float64,
};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNode, PrintNodeLabel, print_print_node_label};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, ProcessAssumeType, ProcessCheckedSmiSizedInt32, ProcessResult, ProcessingState,
};
use crate::src::maglev::maglev_ir::{
    AllocationBlock, AssertCondition, AssertEscapeAnalysisElided, AssertInt32, AssertPeeled, AssertRangeFloat64,
    AssertRangeInt32, AssumeType, BigIntBinaryOperation, BigIntCompare, BigIntNegate, BuiltinStringFromCharCode,
    ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64, ChangeIntPtrToFloat64,
    ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckConstructResult, CheckDerivedConstructResult,
    CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi, CheckFloat64SameValue, CheckHeapObject,
    CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined, CheckInstanceType, CheckInt32Condition,
    CheckInt32IsSmi, CheckIntPtrIsSmi, CheckJSDataViewBounds, CheckJSReceiverOrNullOrUndefined, CheckNotHole,
    CheckNotUndefined, CheckNumber, CheckSmi, CheckString, CheckStringOrOddball, CheckStringOrStringWrapper,
    CheckSymbol, CheckType, CheckTypedArrayBounds, CheckUint32IsSmi, CheckValue, CheckValueEqualsInt32,
    CheckValueEqualsString, CheckedFloat64ToInt32, CheckedFloat64ToSmiSizedInt32, CheckedFloat64ToUint32,
    CheckedHoleyFloat64ToFloat64, CheckedHoleyFloat64ToInt32, CheckedHoleyFloat64ToSmiSizedInt32,
    CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32, CheckedIntPtrToInt32, CheckedIntPtrToUint32,
    CheckedInternalizedString, CheckedNumberOrOddballToFloat64, CheckedNumberOrOddballToHoleyFloat64,
    CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64, CheckedNumberToInt32, CheckedObjectToIndex,
    CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32, CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64,
    CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32, CheckedSmiUntag, CheckedUint32ToInt32, ConsStringMap,
    ConstantGapMove, ConvertHoleToUndefined, Dead, DeoptFrame, EagerDeoptInfo, Field, Float64Abs, Float64Add,
    Float64Compare, Float64Constant, Float64CountLeadingZeros, Float64Divide, Float64Exponentiate,
    Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min, Float64Modulus, Float64Multiply, Float64Negate,
    Float64Round, Float64RoundToFloat32, Float64SameValue, Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract,
    Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString, Float64ToTagged, Float64ToUint8Clamped,
    ForEachSlotIterationMode, GapMove, HeapConstant, HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, InitialValue,
    InlinedAllocation, Input, Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot,
    Int32BitwiseOr, Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement,
    Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow,
    Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow,
    Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract,
    Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString, Int32ToUint8Clamped, IntPtrToBoolean,
    IntPtrToNumber, IsArrayLength, JumpLoop, LazyDeoptInfo, LoadTaggedField, LogicalNot, NewConsString, Node, NodeBase,
    NumberToString, Opcode, Phi, SmiConstant, SmiToString, StringConcat, StringEqual, TaggedCountLeadingZeros,
    TaggedEqual, TaggedNotEqual, TestTypeOf, TestUndetectable, ThrowIfNotCallable, ThrowIfNotSuperConstructor,
    ThrowReferenceErrorIfTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToBoolean,
    ToBooleanLogicalNot, Trap, TruncateCheckedNumberAsSafeIntToInt32, TruncateCheckedNumberOrOddballToInt32,
    TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32, TruncateHoleyFloat64AsSafeIntToInt32,
    TruncateHoleyFloat64ToInt32, TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32,
    TurbofanStaticAssert, Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnsafeFloat64ToInt32,
    UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper, UseRepresentation,
    ValueNode, ValueRepresentation, VirtualObjectList, is_constant_node, is_dead, is_dead_2, is_dead_3,
    is_truncating_to_int32,
};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_known_node_aspects::{
    ADD_EXPRESSION_OP_ASSERT_ESCAPE_ANALYSIS_ELIDED, ADD_EXPRESSION_OP_ASSERT_INT32, ADD_EXPRESSION_OP_ASSERT_PEELED,
    ADD_EXPRESSION_OP_ASSERT_RANGE_FLOAT64, ADD_EXPRESSION_OP_ASSERT_RANGE_INT32,
    ADD_EXPRESSION_OP_BIGINT_BINARY_OPERATION, ADD_EXPRESSION_OP_BIGINT_COMPARE, ADD_EXPRESSION_OP_BIGINT_NEGATE,
    ADD_EXPRESSION_OP_BUILTIN_STRING_FROM_CHAR_CODE, ADD_EXPRESSION_OP_CHANGE_FLOAT64_TO_HOLEY_FLOAT64,
    ADD_EXPRESSION_OP_CHANGE_INT32_TO_FLOAT64, ADD_EXPRESSION_OP_CHANGE_INT32_TO_HOLEY_FLOAT64,
    ADD_EXPRESSION_OP_CHANGE_INT_PTR_TO_FLOAT64, ADD_EXPRESSION_OP_CHANGE_UINT32_TO_FLOAT64,
    ADD_EXPRESSION_OP_CHANGE_UINT32_TO_HOLEY_FLOAT64, ADD_EXPRESSION_OP_CHECKED_FLOAT64_TO_INT32,
    ADD_EXPRESSION_OP_CHECKED_FLOAT64_TO_SMI_SIZED_INT32, ADD_EXPRESSION_OP_CHECKED_FLOAT64_TO_UINT32,
    ADD_EXPRESSION_OP_CHECKED_HOLEY_FLOAT64_TO_FLOAT64, ADD_EXPRESSION_OP_CHECKED_HOLEY_FLOAT64_TO_INT32,
    ADD_EXPRESSION_OP_CHECKED_HOLEY_FLOAT64_TO_SMI_SIZED_INT32, ADD_EXPRESSION_OP_CHECKED_HOLEY_FLOAT64_TO_UINT32,
    ADD_EXPRESSION_OP_CHECKED_INT32_TO_UINT32, ADD_EXPRESSION_OP_CHECKED_INTERNALIZED_STRING,
    ADD_EXPRESSION_OP_CHECKED_INT_PTR_TO_INT32, ADD_EXPRESSION_OP_CHECKED_INT_PTR_TO_UINT32,
    ADD_EXPRESSION_OP_CHECKED_NUMBER_OR_ODDBALL_TO_FLOAT64,
    ADD_EXPRESSION_OP_CHECKED_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64,
    ADD_EXPRESSION_OP_CHECKED_NUMBER_OR_ODDBALL_TO_UINT8_CLAMPED, ADD_EXPRESSION_OP_CHECKED_NUMBER_TO_FLOAT64,
    ADD_EXPRESSION_OP_CHECKED_NUMBER_TO_INT32, ADD_EXPRESSION_OP_CHECKED_OBJECT_TO_INDEX,
    ADD_EXPRESSION_OP_CHECKED_SMI_DECREMENT, ADD_EXPRESSION_OP_CHECKED_SMI_INCREMENT,
    ADD_EXPRESSION_OP_CHECKED_SMI_SIZED_INT32, ADD_EXPRESSION_OP_CHECKED_SMI_TAG_FLOAT64,
    ADD_EXPRESSION_OP_CHECKED_SMI_TAG_HOLEY_FLOAT64, ADD_EXPRESSION_OP_CHECKED_SMI_TAG_INT32,
    ADD_EXPRESSION_OP_CHECKED_SMI_TAG_INT_PTR, ADD_EXPRESSION_OP_CHECKED_SMI_TAG_UINT32,
    ADD_EXPRESSION_OP_CHECKED_SMI_UNTAG, ADD_EXPRESSION_OP_CHECKED_UINT32_TO_INT32,
    ADD_EXPRESSION_OP_CHECK_CONSTRUCT_RESULT, ADD_EXPRESSION_OP_CHECK_DERIVED_CONSTRUCT_RESULT,
    ADD_EXPRESSION_OP_CHECK_DETECTABLE_CALLABLE, ADD_EXPRESSION_OP_CHECK_DYNAMIC_VALUE,
    ADD_EXPRESSION_OP_CHECK_FLOAT64_IS_SMI, ADD_EXPRESSION_OP_CHECK_FLOAT64_SAME_VALUE,
    ADD_EXPRESSION_OP_CHECK_HEAP_OBJECT, ADD_EXPRESSION_OP_CHECK_HOLEY_FLOAT64_IS_SMI,
    ADD_EXPRESSION_OP_CHECK_HOLEY_FLOAT64_NOT_HOLE_OR_UNDEFINED, ADD_EXPRESSION_OP_CHECK_INSTANCE_TYPE,
    ADD_EXPRESSION_OP_CHECK_INT32_CONDITION, ADD_EXPRESSION_OP_CHECK_INT32_IS_SMI,
    ADD_EXPRESSION_OP_CHECK_INT_PTR_IS_SMI, ADD_EXPRESSION_OP_CHECK_JS_DATA_VIEW_BOUNDS,
    ADD_EXPRESSION_OP_CHECK_JS_RECEIVER_OR_NULL_OR_UNDEFINED, ADD_EXPRESSION_OP_CHECK_NOT_HOLE,
    ADD_EXPRESSION_OP_CHECK_NOT_UNDEFINED, ADD_EXPRESSION_OP_CHECK_NUMBER, ADD_EXPRESSION_OP_CHECK_SMI,
    ADD_EXPRESSION_OP_CHECK_STRING, ADD_EXPRESSION_OP_CHECK_STRING_OR_ODDBALL,
    ADD_EXPRESSION_OP_CHECK_STRING_OR_STRING_WRAPPER, ADD_EXPRESSION_OP_CHECK_SYMBOL,
    ADD_EXPRESSION_OP_CHECK_TYPED_ARRAY_BOUNDS, ADD_EXPRESSION_OP_CHECK_UINT32_IS_SMI, ADD_EXPRESSION_OP_CHECK_VALUE,
    ADD_EXPRESSION_OP_CHECK_VALUE_EQUALS_INT32, ADD_EXPRESSION_OP_CHECK_VALUE_EQUALS_STRING,
    ADD_EXPRESSION_OP_CONSTANT_GAP_MOVE, ADD_EXPRESSION_OP_CONS_STRING_MAP,
    ADD_EXPRESSION_OP_CONVERT_HOLE_TO_UNDEFINED, ADD_EXPRESSION_OP_DEAD, ADD_EXPRESSION_OP_FLOAT64_ABS,
    ADD_EXPRESSION_OP_FLOAT64_ADD, ADD_EXPRESSION_OP_FLOAT64_COMPARE, ADD_EXPRESSION_OP_FLOAT64_COUNT_LEADING_ZEROS,
    ADD_EXPRESSION_OP_FLOAT64_DIVIDE, ADD_EXPRESSION_OP_FLOAT64_EXPONENTIATE, ADD_EXPRESSION_OP_FLOAT64_IEEE754_BINARY,
    ADD_EXPRESSION_OP_FLOAT64_IEEE754_UNARY, ADD_EXPRESSION_OP_FLOAT64_MAX, ADD_EXPRESSION_OP_FLOAT64_MIN,
    ADD_EXPRESSION_OP_FLOAT64_MODULUS, ADD_EXPRESSION_OP_FLOAT64_MULTIPLY, ADD_EXPRESSION_OP_FLOAT64_NEGATE,
    ADD_EXPRESSION_OP_FLOAT64_ROUND, ADD_EXPRESSION_OP_FLOAT64_ROUND_TO_FLOAT32, ADD_EXPRESSION_OP_FLOAT64_SAME_VALUE,
    ADD_EXPRESSION_OP_FLOAT64_SPECULATE_SAFE_ADD, ADD_EXPRESSION_OP_FLOAT64_SQRT, ADD_EXPRESSION_OP_FLOAT64_SUBTRACT,
    ADD_EXPRESSION_OP_FLOAT64_TO_BOOLEAN, ADD_EXPRESSION_OP_FLOAT64_TO_SILENCED_FLOAT64,
    ADD_EXPRESSION_OP_FLOAT64_TO_STRING, ADD_EXPRESSION_OP_FLOAT64_TO_TAGGED,
    ADD_EXPRESSION_OP_FLOAT64_TO_UINT8_CLAMPED, ADD_EXPRESSION_OP_GAP_MOVE,
    ADD_EXPRESSION_OP_HOLEY_FLOAT64_IS_UNDEFINED_OR_HOLE, ADD_EXPRESSION_OP_HOLEY_FLOAT64_TO_TAGGED,
    ADD_EXPRESSION_OP_INT32_ABS_WITH_OVERFLOW, ADD_EXPRESSION_OP_INT32_ADD, ADD_EXPRESSION_OP_INT32_ADD_WITH_OVERFLOW,
    ADD_EXPRESSION_OP_INT32_BITWISE_AND, ADD_EXPRESSION_OP_INT32_BITWISE_NOT, ADD_EXPRESSION_OP_INT32_BITWISE_OR,
    ADD_EXPRESSION_OP_INT32_BITWISE_XOR, ADD_EXPRESSION_OP_INT32_COMPARE, ADD_EXPRESSION_OP_INT32_COUNT_LEADING_ZEROS,
    ADD_EXPRESSION_OP_INT32_DECREMENT, ADD_EXPRESSION_OP_INT32_DECREMENT_WITH_OVERFLOW, ADD_EXPRESSION_OP_INT32_DIVIDE,
    ADD_EXPRESSION_OP_INT32_DIVIDE_WITH_OVERFLOW, ADD_EXPRESSION_OP_INT32_INCREMENT,
    ADD_EXPRESSION_OP_INT32_INCREMENT_WITH_OVERFLOW, ADD_EXPRESSION_OP_INT32_MODULUS_WITH_OVERFLOW,
    ADD_EXPRESSION_OP_INT32_MULTIPLY, ADD_EXPRESSION_OP_INT32_MULTIPLY_OVERFLOWN_BITS,
    ADD_EXPRESSION_OP_INT32_MULTIPLY_WITH_OVERFLOW, ADD_EXPRESSION_OP_INT32_NEGATE_WITH_OVERFLOW,
    ADD_EXPRESSION_OP_INT32_SHIFT_LEFT, ADD_EXPRESSION_OP_INT32_SHIFT_RIGHT,
    ADD_EXPRESSION_OP_INT32_SHIFT_RIGHT_LOGICAL, ADD_EXPRESSION_OP_INT32_SUBTRACT,
    ADD_EXPRESSION_OP_INT32_SUBTRACT_WITH_OVERFLOW, ADD_EXPRESSION_OP_INT32_TO_BOOLEAN,
    ADD_EXPRESSION_OP_INT32_TO_NUMBER, ADD_EXPRESSION_OP_INT32_TO_STRING, ADD_EXPRESSION_OP_INT32_TO_UINT8_CLAMPED,
    ADD_EXPRESSION_OP_INT_PTR_TO_BOOLEAN, ADD_EXPRESSION_OP_INT_PTR_TO_NUMBER, ADD_EXPRESSION_OP_LOGICAL_NOT,
    ADD_EXPRESSION_OP_NEW_CONS_STRING, ADD_EXPRESSION_OP_NUMBER_TO_STRING, ADD_EXPRESSION_OP_SMI_TO_STRING,
    ADD_EXPRESSION_OP_STRING_CONCAT, ADD_EXPRESSION_OP_STRING_EQUAL, ADD_EXPRESSION_OP_TAGGED_COUNT_LEADING_ZEROS,
    ADD_EXPRESSION_OP_TAGGED_EQUAL, ADD_EXPRESSION_OP_TAGGED_NOT_EQUAL, ADD_EXPRESSION_OP_TEST_TYPE_OF,
    ADD_EXPRESSION_OP_TEST_UNDETECTABLE, ADD_EXPRESSION_OP_THROW_IF_NOT_CALLABLE,
    ADD_EXPRESSION_OP_THROW_IF_NOT_SUPER_CONSTRUCTOR, ADD_EXPRESSION_OP_THROW_REFERENCE_ERROR_IF_TDZ_HOLE,
    ADD_EXPRESSION_OP_THROW_SUPER_ALREADY_CALLED_IF_NOT_TDZ_HOLE, ADD_EXPRESSION_OP_THROW_SUPER_NOT_CALLED_IF_TDZ_HOLE,
    ADD_EXPRESSION_OP_TO_BOOLEAN, ADD_EXPRESSION_OP_TO_BOOLEAN_LOGICAL_NOT, ADD_EXPRESSION_OP_TRAP,
    ADD_EXPRESSION_OP_TRUNCATE_CHECKED_NUMBER_AS_SAFE_INT_TO_INT32,
    ADD_EXPRESSION_OP_TRUNCATE_CHECKED_NUMBER_OR_ODDBALL_TO_INT32,
    ADD_EXPRESSION_OP_TRUNCATE_FLOAT64_AS_SAFE_INT_TO_INT32, ADD_EXPRESSION_OP_TRUNCATE_FLOAT64_TO_INT32,
    ADD_EXPRESSION_OP_TRUNCATE_HOLEY_FLOAT64_AS_SAFE_INT_TO_INT32, ADD_EXPRESSION_OP_TRUNCATE_HOLEY_FLOAT64_TO_INT32,
    ADD_EXPRESSION_OP_TRUNCATE_UNSAFE_NUMBER_AS_SAFE_INT_TO_INT32,
    ADD_EXPRESSION_OP_TRUNCATE_UNSAFE_NUMBER_OR_ODDBALL_TO_INT32, ADD_EXPRESSION_OP_TURBOFAN_STATIC_ASSERT,
    ADD_EXPRESSION_OP_UINT32_TO_NUMBER, ADD_EXPRESSION_OP_UINT32_TO_UINT8_CLAMPED,
    ADD_EXPRESSION_OP_UNSAFE_FLOAT64_TO_INT32, ADD_EXPRESSION_OP_UNSAFE_HOLEY_FLOAT64_TO_INT32,
    ADD_EXPRESSION_OP_UNSAFE_INT32_TO_UINT32, ADD_EXPRESSION_OP_UNSAFE_NUMBER_OR_ODDBALL_TO_FLOAT64,
    ADD_EXPRESSION_OP_UNSAFE_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64, ADD_EXPRESSION_OP_UNSAFE_NUMBER_TO_FLOAT64,
    ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_FLOAT64, ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_HOLEY_FLOAT64,
    ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT32, ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT_PTR,
    ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_UINT32, ADD_EXPRESSION_OP_UNSAFE_SMI_UNTAG,
    ADD_EXPRESSION_OP_UNWRAP_STRING_WRAPPER, KnownNodeAspects,
};
use crate::src::maglev::maglev_node_type::node_type;
use crate::src::numbers::conversions::{fast_d2_i, is_int32_double};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::smi::Smi;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    SmallZoneVector, ZoneAbslFlatHashSetBasicBlock, ZoneAbslFlatHashSetPhi, ZoneAbslFlatHashSetValueNode,
    ZoneAbslFlatHashSetVirtualObject, ZoneMap, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBasicBlockBasicBlockFlatHashSetPolicy, RawHashSetDeoptFrame, RawHashSetPhiFlatHashSetPolicy,
    RawHashSetRegister, RawHashSetValueNodeValueNodeFlatHashSetPolicy, RawHashSetVirtualObject, ne_const_iterator,
};
use rt::{Place as _, Ptr, Text as _};

/// Recomputes the use hints for all Phi nodes in the graph. This is
/// necessary after inlining, as the original use hints may be out of date.
/// For example, a Phi node in the caller's graph might now be used by a node
/// from the inlined function, and this new use needs to be recorded.
///
/// This processor first clears all existing use hints on all Phi nodes. Then,
/// it iterates through all nodes in the graph and re-calculates the use hints
/// for any Phi nodes that are used as inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecomputePhiUseHintsProcessor {
    pub live_loop_phis: ZoneAbslFlatHashSetPhi,
}

impl RecomputePhiUseHintsProcessor {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { live_loop_phis: ZoneAbslFlatHashSetPhi::new_move(other.live_loop_phis.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.live_loop_phis.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) { self.live_loop_phis.construct(zone, 0); }

    #[inline]
    pub unsafe fn post_process_graph(&self, graph: Ptr<Graph>) {
        // Record NonTruncated for Phis referenced by deopt frames, walking the
        // graph's deduplicated top-frame sets instead of every node's frame. This
        // uses the non-const for_each_input, which also unwraps the frames and moves
        // their deopt uses onto the unwrapped nodes, which unwrap_deopt_frames relies
        // on. Relies on every live top frame being registered there (the loop
        // peeler registers its cloned frames).
        let record_deopt_use = |input: Ptr<ValueNode>| {
            let phi = input.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
            if phi.is_null() {
                return;
            }
            phi.record_use_repr_hint(
                UseRepresentationSet { bits: -128, _of: PhantomData },
                /* force_same_loop= */ false,
            );
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl_stdout_stream(
                    shl::<_, 13>(
                        shl_3::<_, Ptr<PrintNodeLabel>>(
                            shl::<_, 36>(
                                shl::<_, 17>(t, Ptr::new(rt::literal(b"[phi use hints] \0"))),
                                Ptr::new(rt::literal(b"updating deopt-frame use hints for \0")),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(phi.base.base.p())),
                        ),
                        Ptr::new(rt::literal(b": use_reprs=\0")),
                    ),
                    phi.use_repr_hints(),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
        };
        let range = graph.eager_deopt_top_frames();
        let begin = RawHashSetDeoptFrame::begin::<Ptr<DeoptFrame>>(&*range);
        let end = RawHashSetDeoptFrame::end::<Ptr<DeoptFrame>>(&*range);
        while ne_const_iterator(begin.p(), end.p()) {
            {
                let top_frame = *begin.deref();
                rt::local!(info = EagerDeoptInfo::construct(graph.zone(), top_frame, FeedbackSource::new()));
                info.for_each_input(record_deopt_use);
            }
            begin.inc();
        }
        let range_2 = graph.lazy_deopt_top_frames();
        let begin_2 = RawHashSetRegister::begin::<map_slot_type<Ptr<DeoptFrame>, pair<Register, i32>>>(&*range_2);
        let end_2 = RawHashSetRegister::end::<map_slot_type<Ptr<DeoptFrame>, pair<Register, i32>>>(&*range_2);
        while ne_const_iterator(begin_2.p(), end_2.p()) {
            {
                let pair { first: top_frame, second: result_location } = *begin_2.deref();
                rt::local!(
                    info = LazyDeoptInfo::construct(
                        graph.zone(),
                        top_frame,
                        result_location.first,
                        result_location.second,
                        FeedbackSource::new()
                    )
                );
                info.for_each_input(record_deopt_use);
            }
            begin_2.inc();
        }
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        if !block.has_phi() {
            return BlockProcessResult::Continue;
        }
        let phis = block.phis();
        let is_loop_header = block.is_loop();
        let it = phis.begin_mut();
        while !{
            let a = phis.end_mut();
            it.eq(a)
        } {
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl_stdout_stream(
                    shl::<_, 26>(
                        shl_stdout_stream(
                            shl::<_, 30>(
                                shl_3::<_, Ptr<PrintNodeLabel>>(
                                    shl::<_, 24>(
                                        shl::<_, 17>(t, Ptr::new(rt::literal(b"[phi use hints] \0"))),
                                        Ptr::new(rt::literal(b"cleaning use hints for \0")),
                                    ),
                                    Ptr::to(&mut PrintNodeLabel::new((*it.deref()).cast())),
                                ),
                                Ptr::new(rt::literal(b" previous values:  use_reprs=\0")),
                            ),
                            (*it.deref()).use_repr_hints(),
                        ),
                        Ptr::new(rt::literal(b" and same_loop_use_reprs=\0")),
                    ),
                    (*it.deref()).same_loop_use_repr_hints(),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            it.arrow().clear_use_hints();
            if is_loop_header {
                RawHashSetPhiFlatHashSetPolicy::insert_value(&self.live_loop_phis, it.deref());
            }
            it.inc();
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) -> ProcessResult {
        let loop_header = node.target();
        rt::dcheck!(loop_header.is_loop());
        if !loop_header.has_phi() {
            return ProcessResult::Continue;
        }
        let phis = loop_header.phis();
        let it = phis.begin_mut();
        while !{
            let a = phis.end_mut();
            it.eq(a)
        } {
            let range = it.arrow().inputs_mut();
            let begin = range.begin();
            let end = range.end();
            while !eq_iterator(begin, end) {
                'next: {
                    let input = begin.deref();
                    if input.node().is_null() {
                        break 'next;
                    }
                    let input_phi = input.node().try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
                    if !input_phi.is_null() {
                        input_phi.record_use_repr_hint((*it.deref()).use_repr_hints(), false);
                        if V8_FLAGS.trace_maglev_phi_untagging.to_value() {
                            rt::object!(t = StdoutStream::construct());
                            shl_stdout_stream(
                                shl::<_, 26>(
                                    shl_stdout_stream(
                                        shl::<_, 13>(
                                            shl_3::<_, Ptr<PrintNodeLabel>>(
                                                shl::<_, 24>(
                                                    shl::<_, 17>(t, Ptr::new(rt::literal(b"[phi use hints] \0"))),
                                                    Ptr::new(rt::literal(b"updating use hints for \0")),
                                                ),
                                                Ptr::to(&mut PrintNodeLabel::new(input_phi.base.base.p())),
                                            ),
                                            Ptr::new(rt::literal(b": use_reprs=\0")),
                                        ),
                                        input_phi.use_repr_hints(),
                                    ),
                                    Ptr::new(rt::literal(b" and same_loop_use_reprs=\0")),
                                ),
                                input_phi.same_loop_use_repr_hints(),
                            )
                            .cast::<ostream>()
                            .shl(Some(endl_plain));
                        }
                    }
                }
                begin.inc();
            }
            // DCHECK(live_loop_phis.contains(*it));
            RawHashSetPhiFlatHashSetPolicy::erase::<Ptr<Phi>, Ptr<Phi>>(&self.live_loop_phis, it.deref());
            it.inc();
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_phi(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_smi(&self, node: Ptr<CheckSmi>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assume_type(&self, node: Ptr<AssumeType>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_base(&self, node: Ptr<NodeBase>, state: Ptr<ProcessingState>) -> ProcessResult {
        // DCHECK(!node->Is<Phi>());
        let value_node = node.try_cast_mut_value_node();
        if !value_node.is_null() {
            if value_node.use_count() == 0 && !value_node.properties().is_required_when_unused() {
                return ProcessResult::Continue;
            }
        }
        let range = node.inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            'next: {
                let input = begin.deref();
                if input.node().is_null() {
                    break 'next;
                }
                let phi = input.node().try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
                if !phi.is_null() {
                    let mut use_repr = UseRepresentation::Tagged;
                    if node.is_conversion() {
                        use_repr =
                            self.use_representation_from_value((*node).cast_mut::<ValueNode>().value_representation());
                    } else if node.is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>() {
                        use_repr = self.use_representation_from_value(phi.cast::<ValueNode>().value_representation());
                    } else if is_truncating_to_int32(node.opcode()) {
                        use_repr = UseRepresentation::TruncatedInt32;
                    } else if node.is::<{ NodeBase::OPCODE_OF_NUMBER_TO_STRING as u16 }>() {
                        use_repr = UseRepresentation::TaggedForNumberToString;
                    } else if node.is::<{ NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_UINT8_CLAMPED as u16 }>()
                        || node.is::<{ NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64 as u16 }>()
                        || node.is::<{ NodeBase::OPCODE_OF_UNSAFE_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64 as u16 }>()
                    {
                        // These consume their input tagged, so is_conversion() is false and
                        // the use would otherwise default to kTagged, pinning the phi boxed.
                        // The two unboxers are how a holey-double element store consumes its
                        // value, so a phi feeding such a store can untag to holey_float64 and
                        // be stored raw instead of being boxed into a HeapNumber.
                        use_repr = UseRepresentation::HoleyFloat64;
                    }
                    phi.record_use_repr_hint(
                        UseRepresentationSet::from_initializer_list(initializer_list::of(&[use_repr])),
                        RawHashSetPhiFlatHashSetPolicy::contains::<Ptr<Phi>, Ptr<Phi>>(&self.live_loop_phis, phi.p()),
                    );
                    if V8_FLAGS.trace_maglev_phi_untagging.to_value() {
                        rt::object!(t = StdoutStream::construct());
                        shl_3::<_, Ptr<PrintNode>>(
                            shl::<_, 23>(
                                shl_stdout_stream(
                                    shl::<_, 26>(
                                        shl_stdout_stream(
                                            shl::<_, 13>(
                                                shl_3::<_, Ptr<PrintNodeLabel>>(
                                                    shl::<_, 24>(
                                                        shl::<_, 17>(t, Ptr::new(rt::literal(b"[phi use hints] \0"))),
                                                        Ptr::new(rt::literal(b"updating use hints for \0")),
                                                    ),
                                                    Ptr::to(&mut PrintNodeLabel::new(phi.base.base.p())),
                                                ),
                                                Ptr::new(rt::literal(b": use_reprs=\0")),
                                            ),
                                            phi.use_repr_hints(),
                                        ),
                                        Ptr::new(rt::literal(b" and same_loop_use_reprs=\0")),
                                    ),
                                    phi.same_loop_use_repr_hints(),
                                ),
                                Ptr::new(rt::literal(b" after visiting input \0")),
                            ),
                            Ptr::to(&mut PrintNode::new(node, false, false)),
                        )
                        .cast::<ostream>()
                        .shl(Some(endl_plain));
                    }
                }
            }
            begin.inc();
        }
        // Deopt-frame uses are recorded in PostProcessGraph.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn use_representation_from_value(&self, repr: ValueRepresentation) -> UseRepresentation {
        match repr {
            ValueRepresentation::Int32 => UseRepresentation::Int32,
            ValueRepresentation::Uint32 => UseRepresentation::Uint32,
            ValueRepresentation::Float64 => UseRepresentation::Float64,
            ValueRepresentation::HoleyFloat64 => UseRepresentation::HoleyFloat64,
            _ => UseRepresentation::Tagged,
        }
    }
}

impl rt::Destroy for RecomputePhiUseHintsProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecomputePhiUseHintsProcessor) { RecomputePhiUseHintsProcessor::destroy(&*this) }
}

rt::forward!(RecomputePhiUseHintsProcessor as ProcessAssumeType<JumpLoop>: process(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process);
rt::forward!(RecomputePhiUseHintsProcessor as ProcessAssumeType<Phi>: process(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_phi);
rt::forward!(RecomputePhiUseHintsProcessor as ProcessAssumeType<CheckSmi>: process(&self, node: Ptr<CheckSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_smi);
rt::forward!(RecomputePhiUseHintsProcessor as ProcessAssumeType<AssumeType>: process(&self, node: Ptr<AssumeType>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assume_type);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyUseMarkingProcessor {
    pub stores_to_allocations: vector<Ptr<Node>, allocator<Ptr<Node>>>,
    pub drop_uses_stack: SmallVector<Ptr<ValueNode>, 8>,
    pub run_maglev_escape_analysis: bool,
}

impl AnyUseMarkingProcessor {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().stores_to_allocations = vector::new_move(other.stores_to_allocations.p());
        self.drop_uses_stack.construct_move_small_vector_move::<{ INLINE_SIZE_8 }>(other.drop_uses_stack.p());
        self.m().run_maglev_escape_analysis = other.run_maglev_escape_analysis;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.drop_uses_stack.destroy();
        self.stores_to_allocations.destroy();
    }

    /// TODO(victorgomes): extract the escape analysis to a separate processor.
    #[inline]
    pub unsafe fn construct(&self, run_maglev_escape_analysis: bool) {
        self.m().stores_to_allocations = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new();
        self.drop_uses_stack.construct();
        self.m().run_maglev_escape_analysis = run_maglev_escape_analysis;
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        if !node.cast::<ValueNode>().is_used() {
            if !node.cast::<ValueNode>().unused_inputs_were_visited() {
                self.drop_input_uses_value_node(node.cast());
            }
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        if !node.cast::<ValueNode>().is_used() {
            if !node.cast::<ValueNode>().unused_inputs_were_visited() {
                self.drop_input_uses_value_node(node.cast());
            }
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_4<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        if node.cast::<NodeBase>().input_mut(0).node().is::<{ NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>() {
            self.stores_to_allocations.push_back_move(node.cast());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_initial_value(&self, node: Ptr<InitialValue>, state: Ptr<ProcessingState>) -> ProcessResult {
        if !node.cast::<ValueNode>().is_used() {
            if !node.cast::<ValueNode>().unused_inputs_were_visited() {
                self.drop_input_uses_value_node(node.cast());
            }
            node.mark_unused();
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_dead(&self, node: Ptr<Dead>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Remove
    }

    #[inline]
    pub unsafe fn post_process_graph(&self, graph: Ptr<Graph>) {
        if self.run_maglev_escape_analysis {
            self.run_escape_analysis(graph);
            self.drop_use_of_value_in_stores_to_captured_allocations();
            // DCHECK(drop_uses_stack.empty());
        }
    }

    #[inline]
    pub unsafe fn escape_allocation(
        &self,
        graph: Ptr<Graph>,
        alloc_: Ptr<InlinedAllocation>,
        deps: Ptr<SmallZoneVector<Ptr<InlinedAllocation>, 2>>,
    ) {
        if alloc_.has_been_analysed() && alloc_.has_escaped() {
            return;
        }
        alloc_.set_escaped();
        for dep in rt::values(deps.begin_mut(), deps.end_mut()) {
            self.escape_allocation(graph, dep, graph.allocations_escape_map().find_mut(dep.p()).second.p());
        }
    }

    #[inline]
    pub unsafe fn run_escape_analysis(&self, graph: Ptr<Graph>) {
        let range = graph.allocations_escape_map();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while ne(begin, end) {
            'next: {
                let it = begin.deref();
                let alloc_ = it.first;
                if alloc_.has_been_analysed() {
                    break 'next;
                }
                // Check if all its uses are non escaping.
                if alloc_.has_escaping_uses() {
                    // Escape this allocation and all its dependencies.
                    self.escape_allocation(graph, alloc_, it.second.p());
                } else {
                    // Try to capture the allocation. This can still change if a escaped
                    // allocation has this value as one of its dependencies.
                    alloc_.set_elided();
                }
            }
            begin.inc();
        }
        // Check that we've reached a fixpoint.
    }

    #[inline]
    pub unsafe fn drop_use_of_value_in_stores_to_captured_allocations(&self) {
        for node in rt::values(self.stores_to_allocations.begin_mut().__i, self.stores_to_allocations.end_mut().__i) {
            let alloc_ = (*node.input_mut(0).node()).cast_mut::<InlinedAllocation>();
            // Since we don't analyze if allocations will escape until a fixpoint,
            // this could drop an use of an allocation and turn it non-escaping.
            if alloc_.has_been_analysed() && alloc_.has_been_elided() {
                // Skip first input.
                let mut i: i32 = 1;
                while i < node.input_count() {
                    self.drop_input_uses(node.input_mut(i));
                    i += 1;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn remove_use_and_push_if_unused(&self, input: Input) {
        let input_node = input.node();
        if input_node.properties().is_required_when_unused()
            && !input_node.is::<{ NodeBase::OPCODE_OF_ARGUMENTS_ELEMENTS as u16 }>()
        {
            return;
        }
        input_node.remove_use();
        if !input_node.is_used() && !input_node.unused_inputs_were_visited() {
            input_node.mark_unused_inputs_visited();
            self.drop_uses_stack.push_back(input_node);
        }
    }

    #[inline]
    pub unsafe fn drain_drop_uses_stack(&self) {
        while !self.drop_uses_stack.empty() {
            let current = *self.drop_uses_stack.back_mut();
            self.drop_uses_stack.pop_back(1);
            rt::dcheck!(!NodeBase::properties(&*current).can_eager_deopt());
            rt::dcheck!(!NodeBase::properties(&*current).can_lazy_deopt());
            let range = current.inputs_mut();
            let begin = range.begin();
            let end = range.end();
            while !eq_iterator(begin, end) {
                let input = begin.deref();
                self.remove_use_and_push_if_unused(input);
                begin.inc();
            }
        }
    }

    #[inline]
    pub unsafe fn drop_input_uses(&self, input: Input) {
        // DCHECK(drop_uses_stack.empty());
        self.remove_use_and_push_if_unused(input);
        self.drain_drop_uses_stack();
    }

    #[inline]
    pub unsafe fn drop_input_uses_value_node(&self, node: Ptr<ValueNode>) {
        // DCHECK(drop_uses_stack.empty());
        rt::dcheck!(!node.unused_inputs_were_visited());
        self.drop_uses_stack.push_back(node);
        node.mark_unused_inputs_visited();
        self.drain_drop_uses_stack();
    }
}

impl rt::Destroy for AnyUseMarkingProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnyUseMarkingProcessor) { AnyUseMarkingProcessor::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadNodeSweepingProcessor {
    pub labeller: Ptr<MaglevGraphLabeller>,
}

impl DeadNodeSweepingProcessor {
    #[inline]
    pub unsafe fn new() -> Self { Self { labeller: Ptr::null() } }

    #[inline]
    pub unsafe fn pre_process_graph(&self, graph: Ptr<Graph>) {
        if graph.has_graph_labeller() {
            self.m().labeller = graph.graph_labeller();
        }
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<AllocationBlock>, state: Ptr<ProcessingState>) -> ProcessResult {
        // Note: this need to be done before ValueLocationConstraintProcessor, since
        // it access the allocation offsets.
        let mut size: i32 = 0;
        let range = node.allocation_list();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let alloc_ = *begin.deref();
            if !alloc_.has_been_analysed() || alloc_.has_escaped() {
                alloc_.set_offset(size);
                size = size.wrapping_add(alloc_.size() as i32);
            }
            begin.inc();
        }
        // ... and update its size.
        node.set_size(size);
        // If size is zero, then none of the inlined allocations have escaped, we
        // can remove the allocation block.
        if size == 0 {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_inlined_allocation(
        &self,
        node: Ptr<InlinedAllocation>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // Remove inlined allocation that became non-escaping.
        if node.has_been_analysed() && node.has_been_elided() {
            if V8_FLAGS.trace_maglev_escape_analysis.to_value() {
                print_print_node_label(
                    print_str(cout.p(), c"* Removing allocation node ".p()),
                    Ptr::to(&mut PrintNodeLabel::new(node.base.base.base.base.base.base.p())),
                )
                .shl(Some(endl_plain));
            }
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        if Self::is_sweepable_dead_node_2(node) {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_3<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        if Self::is_sweepable_dead_node_4(node) {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_2<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        if Self::is_sweepable_dead_node_3(node) {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_4<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        if V8_FLAGS.trace_maglev_escape_analysis.to_value() && Self::is_sweepable_dead_node(node) {
            let object = (*node.cast::<NodeBase>().input_mut(0).node()).cast_mut::<InlinedAllocation>();
            print_print_node_label(
                print_str(
                    print_print_node_label(
                        print_str(cout.p(), c"* Removing store node ".p()),
                        Ptr::to(&mut PrintNodeLabel::new(node.cast())),
                    ),
                    c" to allocation ".p(),
                ),
                Ptr::to(&mut PrintNodeLabel::new(object.base.base.base.base.base.base.p())),
            )
            .shl(Some(endl_plain));
        }
        if Self::is_sweepable_dead_node(node) {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn is_sweepable_dead_node_2<NodeT: Copy>(node: Ptr<NodeT>) -> bool {
        if is_dead_2(node) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn is_sweepable_dead_node_4<NodeT: Copy>(node: Ptr<NodeT>) -> bool {
        if is_dead(node) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn is_sweepable_dead_node_3<NodeT: Copy>(node: Ptr<NodeT>) -> bool {
        if is_dead_3(node) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn is_sweepable_dead_node<NodeT: Copy>(node: Ptr<NodeT>) -> bool {
        if is_dead_2(node) {
            return true;
        }
        let object = node
            .cast::<NodeBase>()
            .input_mut(0)
            .node()
            .try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>();
        if !object.is_null() {
            if !object.has_been_analysed() {
                return false;
            }
            if !object.has_escaped() {
                return true;
            }
        }
        false
    }
}

/// Tracks which exception handlers are reachable by collecting catch blocks
/// from throwing nodes. Unreachable exception handlers (and their successors)
/// are aborted and marked dead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReachableExceptionHandlerTracker {
    pub graph: Ptr<Graph>,
    pub reachable_exception_handlers: ZoneAbslFlatHashSetBasicBlock,
}

impl ReachableExceptionHandlerTracker {
    #[inline]
    pub unsafe fn destroy(&self) { self.reachable_exception_handlers.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>) {
        self.m().graph = graph;
        self.reachable_exception_handlers.construct(graph.zone(), 0);
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn mark_reachable(&self, block: Ptr<BasicBlock>) {
        RawHashSetBasicBlockBasicBlockFlatHashSetPolicy::insert_value(&self.reachable_exception_handlers, block.p());
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        // TODO(victorgomes): Support removing the unreachable blocks instead of
        // just skipping it.
        if block.is_unreachable() {
            return self.abort_block(block);
        }
        if block.is_exception_handler_block() {
            if !self.is_reachable(block) {
                return self.abort_block(block);
            }
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        if node.cast::<NodeBase>().exception_handler_info_mut().has_exception_handler()
            && !node.cast::<NodeBase>().exception_handler_info_mut().should_lazy_deopt()
        {
            self.mark_reachable(node.cast::<NodeBase>().exception_handler_info_mut().catch_block());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn abort_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        block.overwrite_control_with_abort(AbortReason::Unreachable);
        block.mark_dead();
        self.graph.set_may_have_unreachable_blocks(true);
        BlockProcessResult::Skip
    }

    #[inline]
    pub unsafe fn is_reachable(&self, block: Ptr<BasicBlock>) -> bool {
        RawHashSetBasicBlockBasicBlockFlatHashSetPolicy::contains::<Ptr<BasicBlock>, Ptr<BasicBlock>>(
            &self.reachable_exception_handlers,
            block.p(),
        )
    }
}

impl rt::Destroy for ReachableExceptionHandlerTracker {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReachableExceptionHandlerTracker) { ReachableExceptionHandlerTracker::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSubexpressionEliminationProcessor {
    pub kna_provider: Ptr<RecomputeKnownNodeAspectsProcessor>,
}

impl CommonSubexpressionEliminationProcessor {
    #[inline]
    pub unsafe fn new(kna_provider: Ptr<RecomputeKnownNodeAspectsProcessor>) -> Self { Self { kna_provider } }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        Self: TryCse<NodeT>,
    {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        <Self as TryCse<NodeT>>::try_cse(self, node)
    }

    #[inline]
    pub unsafe fn known_node_aspects(&self) -> Ptr<KnownNodeAspects> { self.kna_provider.known_node_aspects() }

    #[inline]
    pub unsafe fn try_cse_2<NodeT: Copy, const N: usize, const M: u16, const K: u16>(
        &self,
        node: Ptr<NodeT>,
    ) -> ProcessResult
    where
        KnownNodeAspects: FindExpression<array<Ptr<ValueNode>, N>, NodeT, M>,
    {
        let mut inputs = rt::room::<array<Ptr<ValueNode>, N>>();
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.cast::<NodeBase>().input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node::<_, _, _, M>(node, inputs.p());
        let equivalent = apply_4::<_, Ptr<TryCSEClosure<NodeT, array<Ptr<ValueNode>, N>>>, _, M>(
            Ptr::to(&mut TryCSEClosure::<NodeT, array<Ptr<ValueNode>, N>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            node.cast::<NodeBase>().options(),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, K>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_assert_int32(&self, node: Ptr<AssertInt32>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 2>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_assert_int32(node, inputs.p());
        let equivalent = apply_move::<_, _, Ptr<AssertInt32>, _, _, AssertCondition, _, _, _>(
            Ptr::to(&mut TryCSEClosure::<AssertInt32, array<Ptr<ValueNode>, 2>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_ASSERT_INT32 as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_assert_peeled(&self, node: Ptr<AssertPeeled>) -> ProcessResult {
        rt::local!(inputs, array_0_2<Ptr<ValueNode>>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin().__i, inputs.end().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_assert_peeled(node, inputs);
        let equivalent = apply::<_, TupleBool, _, Ptr<AssertPeeled>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<AssertPeeled, array_0_2<Ptr<ValueNode>>> {
                this_: self.p(),
                hash: hash.p(),
                inputs,
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_ASSERT_PEELED as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_bigint_binary_operation(&self, node: Ptr<BigIntBinaryOperation>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 2>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_bigint_binary_operation(node, inputs.p());
        let equivalent = apply::<_, TupleOperation, _, Ptr<BigIntBinaryOperation>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<BigIntBinaryOperation, array<Ptr<ValueNode>, 2>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_BIGINT_BINARY_OPERATION as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_bigint_compare(&self, node: Ptr<BigIntCompare>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 2>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_bigint_compare(node, inputs.p());
        let equivalent = apply::<_, TupleOperation, _, Ptr<BigIntCompare>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<BigIntCompare, array<Ptr<ValueNode>, 2>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_BIGINT_COMPARE as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse<NodeT: Copy, const N: usize, const M: u16, const K: u16, const L: u16>(
        &self,
        node: Ptr<NodeT>,
    ) -> ProcessResult
    where
        KnownNodeAspects: FindExpression<array<Ptr<ValueNode>, N>, NodeT, K>,
    {
        let mut inputs = rt::room::<array<Ptr<ValueNode>, N>>();
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.cast::<NodeBase>().input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node::<_, _, _, M>(node, inputs.p());
        let equivalent = apply_4::<_, Ptr<TryCSEClosure<NodeT, array<Ptr<ValueNode>, N>>>, _, K>(
            Ptr::to(&mut TryCSEClosure::<NodeT, array<Ptr<ValueNode>, N>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            node.cast::<NodeBase>().options(),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            node.cast::<NodeBase>().overwrite_with_identity_to(equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, L>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_detectable_callable(&self, node: Ptr<CheckDetectableCallable>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_detectable_callable(node, inputs.p());
        let equivalent = apply::<_, TupleCheckType, _, Ptr<CheckDetectableCallable>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<CheckDetectableCallable, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_CHECK_DETECTABLE_CALLABLE as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_dynamic_value(&self, node: Ptr<CheckDynamicValue>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 2>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_dynamic_value(node, inputs.p());
        let equivalent = apply::<_, TupleDeoptimizeReason, _, Ptr<CheckDynamicValue>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<CheckDynamicValue, array<Ptr<ValueNode>, 2>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_CHECK_DYNAMIC_VALUE as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_float64_same_value(&self, node: Ptr<CheckFloat64SameValue>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_float64_same_value(node, inputs.p());
        let equivalent = apply_move::<_, _, Ptr<CheckFloat64SameValue>, _, _, Float64, _, _, _>(
            Ptr::to(&mut TryCSEClosure::<CheckFloat64SameValue, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_CHECK_FLOAT64_SAME_VALUE as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_instance_type(&self, node: Ptr<CheckInstanceType>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_instance_type(node, inputs.p());
        let equivalent = apply_move_check_type::<_, Ptr<CheckInstanceType>>(
            Ptr::to(&mut TryCSEClosure::<CheckInstanceType, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_CHECK_INSTANCE_TYPE as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_int32_condition(&self, node: Ptr<CheckInt32Condition>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 2>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_int32_condition(node, inputs.p());
        let equivalent = apply_move::<_, _, Ptr<CheckInt32Condition>, _, _, AssertCondition, _, _, _>(
            Ptr::to(&mut TryCSEClosure::<CheckInt32Condition, array<Ptr<ValueNode>, 2>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_CHECK_INT32_CONDITION as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_js_data_view_bounds(&self, node: Ptr<CheckJSDataViewBounds>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 2>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_js_data_view_bounds(node, inputs.p());
        let equivalent = apply::<_, tuple_1_4, _, Ptr<CheckJSDataViewBounds>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<CheckJSDataViewBounds, array<Ptr<ValueNode>, 2>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_CHECK_JS_DATA_VIEW_BOUNDS as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_js_receiver_or_null_or_undefined(
        &self,
        node: Ptr<CheckJSReceiverOrNullOrUndefined>,
    ) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_js_receiver_or_null_or_undefined(node, inputs.p());
        let equivalent = apply::<_, TupleCheckType, _, Ptr<CheckJSReceiverOrNullOrUndefined>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<CheckJSReceiverOrNullOrUndefined, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_CHECK_JS_RECEIVER_OR_NULL_OR_UNDEFINED as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_number(&self, node: Ptr<CheckNumber>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_number(node, inputs.p());
        let equivalent = apply::<_, TupleObjectConversion, _, Ptr<CheckNumber>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<CheckNumber, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_CHECK_NUMBER as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_string(&self, node: Ptr<CheckString>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_string(node, inputs.p());
        let equivalent = apply::<_, TupleCheckType, _, Ptr<CheckString>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<CheckString, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_CHECK_STRING as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_string_or_oddball(&self, node: Ptr<CheckStringOrOddball>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_string_or_oddball(node, inputs.p());
        let equivalent = apply::<_, TupleCheckType, _, Ptr<CheckStringOrOddball>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<CheckStringOrOddball, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_CHECK_STRING_OR_ODDBALL as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_string_or_string_wrapper(
        &self,
        node: Ptr<CheckStringOrStringWrapper>,
    ) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_string_or_string_wrapper(node, inputs.p());
        let equivalent = apply::<_, TupleCheckType, _, Ptr<CheckStringOrStringWrapper>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<CheckStringOrStringWrapper, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_CHECK_STRING_OR_STRING_WRAPPER as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_symbol(&self, node: Ptr<CheckSymbol>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_symbol(node, inputs.p());
        let equivalent = apply::<_, TupleCheckType, _, Ptr<CheckSymbol>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<CheckSymbol, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_CHECK_SYMBOL as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_value(&self, node: Ptr<CheckValue>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_value(node, inputs.p());
        let equivalent = apply_move::<_, _, Ptr<CheckValue>, _, _, HeapObjectRef, _, _, _>(
            Ptr::to(&mut TryCSEClosure::<CheckValue, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_CHECK_VALUE as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_value_equals_int32(&self, node: Ptr<CheckValueEqualsInt32>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_value_equals_int32(node, inputs.p());
        let equivalent = apply_move::<_, _, Ptr<CheckValueEqualsInt32>, _, _, i32, _, _, _>(
            Ptr::to(&mut TryCSEClosure::<CheckValueEqualsInt32, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_CHECK_VALUE_EQUALS_INT32 as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_check_value_equals_string(&self, node: Ptr<CheckValueEqualsString>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_check_value_equals_string(node, inputs.p());
        let equivalent = apply_move::<_, _, Ptr<CheckValueEqualsString>, _, _, InternalizedStringRef, _, _, _>(
            Ptr::to(&mut TryCSEClosure::<CheckValueEqualsString, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_CHECK_VALUE_EQUALS_STRING as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_checked_internalized_string(&self, node: Ptr<CheckedInternalizedString>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_checked_internalized_string(node, inputs.p());
        let equivalent = apply::<_, TupleCheckType, _, Ptr<CheckedInternalizedString>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<CheckedInternalizedString, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_CHECKED_INTERNALIZED_STRING as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_checked_number_or_oddball_to_float64(
        &self,
        node: Ptr<CheckedNumberOrOddballToFloat64>,
    ) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_checked_number_or_oddball_to_float64(node, inputs.p());
        let equivalent = apply::<_, tuple_1_4, _, Ptr<CheckedNumberOrOddballToFloat64>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<CheckedNumberOrOddballToFloat64, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            node.overwrite_with_identity_to(equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_CHECKED_NUMBER_OR_ODDBALL_TO_FLOAT64 as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_checked_number_or_oddball_to_holey_float64(
        &self,
        node: Ptr<CheckedNumberOrOddballToHoleyFloat64>,
    ) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_checked_number_or_oddball_to_holey_float64(node, inputs.p());
        let equivalent = apply::<_, tuple_1_4, _, Ptr<CheckedNumberOrOddballToHoleyFloat64>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<CheckedNumberOrOddballToHoleyFloat64, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            node.overwrite_with_identity_to(equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_CHECKED_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64 as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_checked_object_to_index(&self, node: Ptr<CheckedObjectToIndex>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_checked_object_to_index(node, inputs.p());
        let equivalent = apply::<_, TupleCheckType, _, Ptr<CheckedObjectToIndex>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<CheckedObjectToIndex, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_CHECKED_OBJECT_TO_INDEX as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_4<NodeT: Copy, const N: u16, const M: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        rt::local!(inputs, array_0_2<Ptr<ValueNode>>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin().__i, inputs.end().__i) {
            *input.m() = node.cast::<NodeBase>().input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node::<_, _, _, N>(node, inputs);
        let equivalent = apply_4::<_, Ptr<TryCSEClosure<NodeT, array_0_2<Ptr<ValueNode>>>>, _, N>(
            Ptr::to(&mut TryCSEClosure::<NodeT, array_0_2<Ptr<ValueNode>>> {
                this_: self.p(),
                hash: hash.p(),
                inputs,
                _of: PhantomData,
            }),
            node.cast::<NodeBase>().options(),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, M>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_3<NodeT: Copy, const N: u16, const M: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 2>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.cast::<NodeBase>().input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        canonicalize_commutative(inputs.p());
        let mut hash = hash_node::<_, _, _, N>(node, inputs.p());
        let equivalent = apply_4::<_, Ptr<TryCSEClosure<NodeT, array<Ptr<ValueNode>, 2>>>, _, N>(
            Ptr::to(&mut TryCSEClosure::<NodeT, array<Ptr<ValueNode>, 2>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            node.cast::<NodeBase>().options(),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            node.cast::<NodeBase>().overwrite_with_identity_to(equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, M>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_float64_compare(&self, node: Ptr<Float64Compare>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 2>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_float64_compare(node, inputs.p());
        let equivalent = apply::<_, TupleOperation, _, Ptr<Float64Compare>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<Float64Compare, array<Ptr<ValueNode>, 2>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_FLOAT64_COMPARE as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_float64_ieee754_binary(&self, node: Ptr<Float64Ieee754Binary>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 2>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_float64_ieee754_binary(node, inputs.p());
        let equivalent = apply::<_, TupleIeee754Function, _, Ptr<Float64Ieee754Binary>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<Float64Ieee754Binary, array<Ptr<ValueNode>, 2>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            node.overwrite_with_identity_to(equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_FLOAT64_IEEE754_BINARY as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_float64_ieee754_unary(&self, node: Ptr<Float64Ieee754Unary>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_float64_ieee754_unary(node, inputs.p());
        let equivalent = apply::<_, TupleIeee754Function_2, _, Ptr<Float64Ieee754Unary>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<Float64Ieee754Unary, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            node.overwrite_with_identity_to(equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_FLOAT64_IEEE754_UNARY as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_float64_round(&self, node: Ptr<Float64Round>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_float64_round(node, inputs.p());
        let equivalent = apply::<_, TupleFloat64RoundKind, _, Ptr<Float64Round>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<Float64Round, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            node.overwrite_with_identity_to(equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_FLOAT64_ROUND as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_float64_to_boolean(&self, node: Ptr<Float64ToBoolean>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_float64_to_boolean(node, inputs.p());
        let equivalent = apply::<_, TupleBool, _, Ptr<Float64ToBoolean>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<Float64ToBoolean, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_FLOAT64_TO_BOOLEAN as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_float64_to_silenced_float64(&self, node: Ptr<Float64ToSilencedFloat64>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_float64_to_silenced_float64(node, inputs.p());
        let equivalent = apply_tuple(
            Ptr::to(&mut TryCSEClosure::<Float64ToSilencedFloat64, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            node.options(),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_FLOAT64_TO_SILENCED_FLOAT64 as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_float64_to_tagged(&self, node: Ptr<Float64ToTagged>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_float64_to_tagged(node, inputs.p());
        let equivalent = apply::<_, TupleNumberConversionMode, _, Ptr<Float64ToTagged>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<Float64ToTagged, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_FLOAT64_TO_TAGGED as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_holey_float64_to_tagged(&self, node: Ptr<HoleyFloat64ToTagged>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_holey_float64_to_tagged(node, inputs.p());
        let equivalent = apply::<_, TupleNumberConversionMode, _, Ptr<HoleyFloat64ToTagged>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<HoleyFloat64ToTagged, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_HOLEY_FLOAT64_TO_TAGGED as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_int32_compare(&self, node: Ptr<Int32Compare>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 2>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_int32_compare(node, inputs.p());
        let equivalent = apply::<_, TupleOperation, _, Ptr<Int32Compare>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<Int32Compare, array<Ptr<ValueNode>, 2>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_INT32_COMPARE as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_int32_to_boolean(&self, node: Ptr<Int32ToBoolean>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_int32_to_boolean(node, inputs.p());
        let equivalent = apply::<_, TupleBool, _, Ptr<Int32ToBoolean>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<Int32ToBoolean, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_INT32_TO_BOOLEAN as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_int32_to_number(&self, node: Ptr<Int32ToNumber>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_int32_to_number(node, inputs.p());
        let equivalent = apply::<_, TupleNumberConversionMode, _, Ptr<Int32ToNumber>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<Int32ToNumber, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_INT32_TO_NUMBER as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_int_ptr_to_boolean(&self, node: Ptr<IntPtrToBoolean>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_int_ptr_to_boolean(node, inputs.p());
        let equivalent = apply::<_, TupleBool, _, Ptr<IntPtrToBoolean>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<IntPtrToBoolean, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_INT_PTR_TO_BOOLEAN as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_string_equal(&self, node: Ptr<StringEqual>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 2>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        canonicalize_commutative(inputs.p());
        let mut hash = hash_node_string_equal(node, inputs.p());
        let equivalent = apply::<_, TupleStringEqualInputMode, _, Ptr<StringEqual>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<StringEqual, array<Ptr<ValueNode>, 2>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            node.overwrite_with_identity_to(equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_STRING_EQUAL as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_test_type_of(&self, node: Ptr<TestTypeOf>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_test_type_of(node, inputs.p());
        let equivalent = apply::<_, TupleLiteralFlag, _, Ptr<TestTypeOf>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<TestTypeOf, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            node.overwrite_with_identity_to(equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_TEST_TYPE_OF as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_test_undetectable(&self, node: Ptr<TestUndetectable>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_test_undetectable(node, inputs.p());
        let equivalent = apply::<_, TupleCheckType, _, Ptr<TestUndetectable>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<TestUndetectable, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_TEST_UNDETECTABLE as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_throw_reference_error_if_tdz_hole(
        &self,
        node: Ptr<ThrowReferenceErrorIfTdzHole>,
    ) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_throw_reference_error_if_tdz_hole(node, inputs.p());
        let equivalent = apply::<_, TupleNameRef, _, Ptr<ThrowReferenceErrorIfTdzHole>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<ThrowReferenceErrorIfTdzHole, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_THROW_REFERENCE_ERROR_IF_TDZ_HOLE as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_to_boolean(&self, node: Ptr<ToBoolean>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_to_boolean(node, inputs.p());
        let equivalent = apply::<_, TupleCheckType, _, Ptr<ToBoolean>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<ToBoolean, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_TO_BOOLEAN as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_to_boolean_logical_not(&self, node: Ptr<ToBooleanLogicalNot>) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = NodeBase::input_node_mut(&*node, i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_to_boolean_logical_not(node, inputs.p());
        let equivalent = apply::<_, TupleCheckType, _, Ptr<ToBooleanLogicalNot>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<ToBooleanLogicalNot, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::overwrite_with_identity_to(&*node, equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects().add_expression::<_, { ADD_EXPRESSION_OP_TO_BOOLEAN_LOGICAL_NOT as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_truncate_checked_number_or_oddball_to_int32(
        &self,
        node: Ptr<TruncateCheckedNumberOrOddballToInt32>,
    ) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_truncate_checked_number_or_oddball_to_int32(node, inputs.p());
        let equivalent = apply::<_, tuple_1_4, _, Ptr<TruncateCheckedNumberOrOddballToInt32>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<TruncateCheckedNumberOrOddballToInt32, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            node.overwrite_with_identity_to(equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_TRUNCATE_CHECKED_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_truncate_unsafe_number_or_oddball_to_int32(
        &self,
        node: Ptr<TruncateUnsafeNumberOrOddballToInt32>,
    ) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_truncate_unsafe_number_or_oddball_to_int32(node, inputs.p());
        let equivalent = apply::<_, tuple_1_4, _, Ptr<TruncateUnsafeNumberOrOddballToInt32>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<TruncateUnsafeNumberOrOddballToInt32, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            node.overwrite_with_identity_to(equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_TRUNCATE_UNSAFE_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_unsafe_number_or_oddball_to_float64(
        &self,
        node: Ptr<UnsafeNumberOrOddballToFloat64>,
    ) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_unsafe_number_or_oddball_to_float64(node, inputs.p());
        let equivalent = apply::<_, tuple_1_4, _, Ptr<UnsafeNumberOrOddballToFloat64>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<UnsafeNumberOrOddballToFloat64, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            node.overwrite_with_identity_to(equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_UNSAFE_NUMBER_OR_ODDBALL_TO_FLOAT64 as u16 }>(hash, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_cse_unsafe_number_or_oddball_to_holey_float64(
        &self,
        node: Ptr<UnsafeNumberOrOddballToHoleyFloat64>,
    ) -> ProcessResult {
        let mut inputs = rt::room!(array<Ptr<ValueNode>, 1>);
        let mut i: i32 = 0;
        for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
            *input.m() = node.input_node_mut(i).unwrap_identities_mut();
            i = i.wrapping_add(1);
        }
        let mut hash = hash_node_unsafe_number_or_oddball_to_holey_float64(node, inputs.p());
        let equivalent = apply::<_, tuple_1_4, _, Ptr<UnsafeNumberOrOddballToHoleyFloat64>, _, _, 0>(
            Ptr::to(&mut TryCSEClosure::<UnsafeNumberOrOddballToHoleyFloat64, array<Ptr<ValueNode>, 1>> {
                this_: self.p(),
                hash: hash.p(),
                inputs: inputs.p(),
                _of: PhantomData,
            }),
            Ptr::to(&mut node.options()),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            node.overwrite_with_identity_to(equivalent.cast());
            return ProcessResult::Remove;
        }
        self.known_node_aspects()
            .add_expression::<_, { ADD_EXPRESSION_OP_UNSAFE_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64 as u16 }>(hash, node);
        ProcessResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCSEClosure<NodeT, T = array<Ptr<ValueNode>, 1>> {
    pub this_: Ptr<CommonSubexpressionEliminationProcessor>,
    pub hash: Ptr<u32>,
    pub inputs: Ptr<T>,
    pub _of: PhantomData<NodeT>,
}

impl<NodeT: Copy, T: Copy> TryCSEClosure<NodeT, T> {
    #[inline]
    pub unsafe fn call<const N: u16>(&self) -> Ptr<NodeT>
    where
        KnownNodeAspects: FindExpression<T, NodeT, N>,
    {
        <KnownNodeAspects as FindExpression<T, NodeT, N>>::find_expression(
            &self.this_.known_node_aspects(),
            *self.hash,
            self.inputs,
        )
    }

    #[inline]
    pub unsafe fn call_3<opts_auto0: Copy>(&self, opts: Ptr<opts_auto0>) -> Ptr<NodeT>
    where
        KnownNodeAspects: FindExpressionWithArgs<T, opts_auto0, NodeT, Ptr<opts_auto0>>,
    {
        <KnownNodeAspects as FindExpressionWithArgs<T, opts_auto0, NodeT, Ptr<opts_auto0>>>::find_expression(
            &self.this_.known_node_aspects(),
            *self.hash,
            self.inputs,
            opts,
        )
    }
}

impl<NodeT: Copy, const N: usize> TryCSEClosure<NodeT, array<Ptr<ValueNode>, N>> {
    #[inline]
    pub unsafe fn call_2<opts_auto0: Copy, opts_auto1: Copy>(
        &self,
        opts: Ptr<opts_auto0>,
        opts_2: Ptr<opts_auto1>,
    ) -> Ptr<NodeT>
    where
        KnownNodeAspects: FindExpressionWith2Args<N, opts_auto0, opts_auto1, NodeT, Ptr<opts_auto0>, Ptr<opts_auto1>>,
    {
        <KnownNodeAspects as FindExpressionWith2Args<
            N,
            opts_auto0,
            opts_auto1,
            NodeT,
            Ptr<opts_auto0>,
            Ptr<opts_auto1>,
        >>::find_expression(&self.this_.known_node_aspects(), *self.hash, self.inputs, opts, opts_2)
    }
}

impl TryCSEClosure<CheckInstanceType> {
    #[inline]
    pub unsafe fn call_instance_type(
        &self,
        opts: Ptr<CheckType>,
        opts_2: Ptr<InstanceType>,
        opts_3: Ptr<InstanceType>,
    ) -> Ptr<CheckInstanceType> {
        self.this_.known_node_aspects().find_expression_with_3_args::<Ptr<CheckType>>(
            *self.hash,
            self.inputs,
            opts,
            opts_2,
            opts_3,
        )
    }
}

impl TryCSEClosure<Float64ToSilencedFloat64> {
    #[inline]
    pub unsafe fn call_recompute_known_node_aspects_processor(&self) -> Ptr<Float64ToSilencedFloat64> {
        self.this_.known_node_aspects().find_expression_float64_to_silenced_float64(*self.hash, self.inputs)
    }
}

pub trait TryCse<NodeT>: Sized {
    unsafe fn try_cse(&self, node: Ptr<NodeT>) -> ProcessResult;
}

rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<AssertEscapeAnalysisElided>: try_cse(&self, node: Ptr<AssertEscapeAnalysisElided>) -> ProcessResult = Self::try_cse_2::<AssertEscapeAnalysisElided, 1, { NodeBase::OPCODE_OF_ASSERT_ESCAPE_ANALYSIS_ELIDED as u16 }, { ADD_EXPRESSION_OP_ASSERT_ESCAPE_ANALYSIS_ELIDED as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<AssertRangeFloat64>: try_cse(&self, node: Ptr<AssertRangeFloat64>) -> ProcessResult = Self::try_cse_2::<AssertRangeFloat64, 1, { NodeBase::OPCODE_OF_ASSERT_RANGE_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_ASSERT_RANGE_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<AssertRangeInt32>: try_cse(&self, node: Ptr<AssertRangeInt32>) -> ProcessResult = Self::try_cse_2::<AssertRangeInt32, 1, { NodeBase::OPCODE_OF_ASSERT_RANGE_INT32 as u16 }, { ADD_EXPRESSION_OP_ASSERT_RANGE_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckFloat64IsSmi>: try_cse(&self, node: Ptr<CheckFloat64IsSmi>) -> ProcessResult = Self::try_cse_2::<CheckFloat64IsSmi, 1, { NodeBase::OPCODE_OF_CHECK_FLOAT64_IS_SMI as u16 }, { ADD_EXPRESSION_OP_CHECK_FLOAT64_IS_SMI as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckHeapObject>: try_cse(&self, node: Ptr<CheckHeapObject>) -> ProcessResult = Self::try_cse_2::<CheckHeapObject, 1, { NodeBase::OPCODE_OF_CHECK_HEAP_OBJECT as u16 }, { ADD_EXPRESSION_OP_CHECK_HEAP_OBJECT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckHoleyFloat64IsSmi>: try_cse(&self, node: Ptr<CheckHoleyFloat64IsSmi>) -> ProcessResult = Self::try_cse_2::<CheckHoleyFloat64IsSmi, 1, { NodeBase::OPCODE_OF_CHECK_HOLEY_FLOAT64_IS_SMI as u16 }, { ADD_EXPRESSION_OP_CHECK_HOLEY_FLOAT64_IS_SMI as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckHoleyFloat64NotHoleOrUndefined>: try_cse(&self, node: Ptr<CheckHoleyFloat64NotHoleOrUndefined>) -> ProcessResult = Self::try_cse_2::<CheckHoleyFloat64NotHoleOrUndefined, 1, { NodeBase::OPCODE_OF_CHECK_HOLEY_FLOAT64_NOT_HOLE_OR_UNDEFINED as u16 }, { ADD_EXPRESSION_OP_CHECK_HOLEY_FLOAT64_NOT_HOLE_OR_UNDEFINED as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckInt32IsSmi>: try_cse(&self, node: Ptr<CheckInt32IsSmi>) -> ProcessResult = Self::try_cse_2::<CheckInt32IsSmi, 1, { NodeBase::OPCODE_OF_CHECK_INT32_IS_SMI as u16 }, { ADD_EXPRESSION_OP_CHECK_INT32_IS_SMI as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckIntPtrIsSmi>: try_cse(&self, node: Ptr<CheckIntPtrIsSmi>) -> ProcessResult = Self::try_cse_2::<CheckIntPtrIsSmi, 1, { NodeBase::OPCODE_OF_CHECK_INT_PTR_IS_SMI as u16 }, { ADD_EXPRESSION_OP_CHECK_INT_PTR_IS_SMI as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckNotHole>: try_cse(&self, node: Ptr<CheckNotHole>) -> ProcessResult = Self::try_cse_2::<CheckNotHole, 1, { NodeBase::OPCODE_OF_CHECK_NOT_HOLE as u16 }, { ADD_EXPRESSION_OP_CHECK_NOT_HOLE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckNotUndefined>: try_cse(&self, node: Ptr<CheckNotUndefined>) -> ProcessResult = Self::try_cse_2::<CheckNotUndefined, 1, { NodeBase::OPCODE_OF_CHECK_NOT_UNDEFINED as u16 }, { ADD_EXPRESSION_OP_CHECK_NOT_UNDEFINED as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckSmi>: try_cse(&self, node: Ptr<CheckSmi>) -> ProcessResult = Self::try_cse_2::<CheckSmi, 1, { NodeBase::OPCODE_OF_CHECK_SMI as u16 }, { ADD_EXPRESSION_OP_CHECK_SMI as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckTypedArrayBounds>: try_cse(&self, node: Ptr<CheckTypedArrayBounds>) -> ProcessResult = Self::try_cse_2::<CheckTypedArrayBounds, 2, { NodeBase::OPCODE_OF_CHECK_TYPED_ARRAY_BOUNDS as u16 }, { ADD_EXPRESSION_OP_CHECK_TYPED_ARRAY_BOUNDS as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckUint32IsSmi>: try_cse(&self, node: Ptr<CheckUint32IsSmi>) -> ProcessResult = Self::try_cse_2::<CheckUint32IsSmi, 1, { NodeBase::OPCODE_OF_CHECK_UINT32_IS_SMI as u16 }, { ADD_EXPRESSION_OP_CHECK_UINT32_IS_SMI as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ThrowIfNotCallable>: try_cse(&self, node: Ptr<ThrowIfNotCallable>) -> ProcessResult = Self::try_cse_2::<ThrowIfNotCallable, 1, { NodeBase::OPCODE_OF_THROW_IF_NOT_CALLABLE as u16 }, { ADD_EXPRESSION_OP_THROW_IF_NOT_CALLABLE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ThrowIfNotSuperConstructor>: try_cse(&self, node: Ptr<ThrowIfNotSuperConstructor>) -> ProcessResult = Self::try_cse_2::<ThrowIfNotSuperConstructor, 2, { NodeBase::OPCODE_OF_THROW_IF_NOT_SUPER_CONSTRUCTOR as u16 }, { ADD_EXPRESSION_OP_THROW_IF_NOT_SUPER_CONSTRUCTOR as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ThrowSuperAlreadyCalledIfNotTdzHole>: try_cse(&self, node: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>) -> ProcessResult = Self::try_cse_2::<ThrowSuperAlreadyCalledIfNotTdzHole, 1, { NodeBase::OPCODE_OF_THROW_SUPER_ALREADY_CALLED_IF_NOT_TDZ_HOLE as u16 }, { ADD_EXPRESSION_OP_THROW_SUPER_ALREADY_CALLED_IF_NOT_TDZ_HOLE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ThrowSuperNotCalledIfTdzHole>: try_cse(&self, node: Ptr<ThrowSuperNotCalledIfTdzHole>) -> ProcessResult = Self::try_cse_2::<ThrowSuperNotCalledIfTdzHole, 1, { NodeBase::OPCODE_OF_THROW_SUPER_NOT_CALLED_IF_TDZ_HOLE as u16 }, { ADD_EXPRESSION_OP_THROW_SUPER_NOT_CALLED_IF_TDZ_HOLE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TurbofanStaticAssert>: try_cse(&self, node: Ptr<TurbofanStaticAssert>) -> ProcessResult = Self::try_cse_2::<TurbofanStaticAssert, 1, { NodeBase::OPCODE_OF_TURBOFAN_STATIC_ASSERT as u16 }, { ADD_EXPRESSION_OP_TURBOFAN_STATIC_ASSERT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<AssertInt32>: try_cse(&self, node: Ptr<AssertInt32>) -> ProcessResult = Self::try_cse_assert_int32);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<AssertPeeled>: try_cse(&self, node: Ptr<AssertPeeled>) -> ProcessResult = Self::try_cse_assert_peeled);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<BigIntBinaryOperation>: try_cse(&self, node: Ptr<BigIntBinaryOperation>) -> ProcessResult = Self::try_cse_bigint_binary_operation);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<BigIntCompare>: try_cse(&self, node: Ptr<BigIntCompare>) -> ProcessResult = Self::try_cse_bigint_compare);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<BigIntNegate>: try_cse(&self, node: Ptr<BigIntNegate>) -> ProcessResult = Self::try_cse::<BigIntNegate, 1, { NodeBase::OPCODE_OF_BIGINT_NEGATE as u16 }, { NodeBase::OPCODE_OF_BIGINT_NEGATE as u16 }, { ADD_EXPRESSION_OP_BIGINT_NEGATE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<BuiltinStringFromCharCode>: try_cse(&self, node: Ptr<BuiltinStringFromCharCode>) -> ProcessResult = Self::try_cse::<BuiltinStringFromCharCode, 1, { NodeBase::OPCODE_OF_BUILTIN_STRING_FROM_CHAR_CODE as u16 }, { NodeBase::OPCODE_OF_BUILTIN_STRING_FROM_CHAR_CODE as u16 }, { ADD_EXPRESSION_OP_BUILTIN_STRING_FROM_CHAR_CODE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ChangeFloat64ToHoleyFloat64>: try_cse(&self, node: Ptr<ChangeFloat64ToHoleyFloat64>) -> ProcessResult = Self::try_cse::<ChangeFloat64ToHoleyFloat64, 1, { NodeBase::OPCODE_OF_CHANGE_FLOAT64_TO_HOLEY_FLOAT64 as u16 }, { NodeBase::OPCODE_OF_CHANGE_FLOAT64_TO_HOLEY_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_CHANGE_FLOAT64_TO_HOLEY_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ChangeInt32ToFloat64>: try_cse(&self, node: Ptr<ChangeInt32ToFloat64>) -> ProcessResult = Self::try_cse::<ChangeInt32ToFloat64, 1, { NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }, { NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_CHANGE_INT32_TO_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ChangeInt32ToHoleyFloat64>: try_cse(&self, node: Ptr<ChangeInt32ToHoleyFloat64>) -> ProcessResult = Self::try_cse::<ChangeInt32ToHoleyFloat64, 1, { NodeBase::OPCODE_OF_CHANGE_INT32_TO_HOLEY_FLOAT64 as u16 }, { NodeBase::OPCODE_OF_CHANGE_INT32_TO_HOLEY_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_CHANGE_INT32_TO_HOLEY_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ChangeIntPtrToFloat64>: try_cse(&self, node: Ptr<ChangeIntPtrToFloat64>) -> ProcessResult = Self::try_cse::<ChangeIntPtrToFloat64, 1, { NodeBase::OPCODE_OF_CHANGE_INT_PTR_TO_FLOAT64 as u16 }, { NodeBase::OPCODE_OF_CHANGE_INT_PTR_TO_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_CHANGE_INT_PTR_TO_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ChangeUint32ToFloat64>: try_cse(&self, node: Ptr<ChangeUint32ToFloat64>) -> ProcessResult = Self::try_cse::<ChangeUint32ToFloat64, 1, { NodeBase::OPCODE_OF_CHANGE_UINT32_TO_FLOAT64 as u16 }, { NodeBase::OPCODE_OF_CHANGE_UINT32_TO_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_CHANGE_UINT32_TO_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ChangeUint32ToHoleyFloat64>: try_cse(&self, node: Ptr<ChangeUint32ToHoleyFloat64>) -> ProcessResult = Self::try_cse::<ChangeUint32ToHoleyFloat64, 1, { NodeBase::OPCODE_OF_CHANGE_UINT32_TO_HOLEY_FLOAT64 as u16 }, { NodeBase::OPCODE_OF_CHANGE_UINT32_TO_HOLEY_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_CHANGE_UINT32_TO_HOLEY_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckConstructResult>: try_cse(&self, node: Ptr<CheckConstructResult>) -> ProcessResult = Self::try_cse::<CheckConstructResult, 2, { NodeBase::OPCODE_OF_CHECK_CONSTRUCT_RESULT as u16 }, { NodeBase::OPCODE_OF_CHECK_CONSTRUCT_RESULT as u16 }, { ADD_EXPRESSION_OP_CHECK_CONSTRUCT_RESULT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckDerivedConstructResult>: try_cse(&self, node: Ptr<CheckDerivedConstructResult>) -> ProcessResult = Self::try_cse::<CheckDerivedConstructResult, 1, { NodeBase::OPCODE_OF_CHECK_DERIVED_CONSTRUCT_RESULT as u16 }, { NodeBase::OPCODE_OF_CHECK_DERIVED_CONSTRUCT_RESULT as u16 }, { ADD_EXPRESSION_OP_CHECK_DERIVED_CONSTRUCT_RESULT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedFloat64ToInt32>: try_cse(&self, node: Ptr<CheckedFloat64ToInt32>) -> ProcessResult = Self::try_cse::<CheckedFloat64ToInt32, 1, { NodeBase::OPCODE_OF_CHECKED_FLOAT64_TO_INT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_FLOAT64_TO_INT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_FLOAT64_TO_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedFloat64ToSmiSizedInt32>: try_cse(&self, node: Ptr<CheckedFloat64ToSmiSizedInt32>) -> ProcessResult = Self::try_cse::<CheckedFloat64ToSmiSizedInt32, 1, { NodeBase::OPCODE_OF_CHECKED_FLOAT64_TO_SMI_SIZED_INT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_FLOAT64_TO_SMI_SIZED_INT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_FLOAT64_TO_SMI_SIZED_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedFloat64ToUint32>: try_cse(&self, node: Ptr<CheckedFloat64ToUint32>) -> ProcessResult = Self::try_cse::<CheckedFloat64ToUint32, 1, { NodeBase::OPCODE_OF_CHECKED_FLOAT64_TO_UINT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_FLOAT64_TO_UINT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_FLOAT64_TO_UINT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedHoleyFloat64ToFloat64>: try_cse(&self, node: Ptr<CheckedHoleyFloat64ToFloat64>) -> ProcessResult = Self::try_cse::<CheckedHoleyFloat64ToFloat64, 1, { NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_FLOAT64 as u16 }, { NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_CHECKED_HOLEY_FLOAT64_TO_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedHoleyFloat64ToInt32>: try_cse(&self, node: Ptr<CheckedHoleyFloat64ToInt32>) -> ProcessResult = Self::try_cse::<CheckedHoleyFloat64ToInt32, 1, { NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_INT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_INT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_HOLEY_FLOAT64_TO_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedHoleyFloat64ToSmiSizedInt32>: try_cse(&self, node: Ptr<CheckedHoleyFloat64ToSmiSizedInt32>) -> ProcessResult = Self::try_cse::<CheckedHoleyFloat64ToSmiSizedInt32, 1, { NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_SMI_SIZED_INT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_SMI_SIZED_INT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_HOLEY_FLOAT64_TO_SMI_SIZED_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedHoleyFloat64ToUint32>: try_cse(&self, node: Ptr<CheckedHoleyFloat64ToUint32>) -> ProcessResult = Self::try_cse::<CheckedHoleyFloat64ToUint32, 1, { NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_UINT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_UINT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_HOLEY_FLOAT64_TO_UINT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedInt32ToUint32>: try_cse(&self, node: Ptr<CheckedInt32ToUint32>) -> ProcessResult = Self::try_cse::<CheckedInt32ToUint32, 1, { NodeBase::OPCODE_OF_CHECKED_INT32_TO_UINT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_INT32_TO_UINT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_INT32_TO_UINT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedIntPtrToInt32>: try_cse(&self, node: Ptr<CheckedIntPtrToInt32>) -> ProcessResult = Self::try_cse::<CheckedIntPtrToInt32, 1, { NodeBase::OPCODE_OF_CHECKED_INT_PTR_TO_INT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_INT_PTR_TO_INT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_INT_PTR_TO_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedIntPtrToUint32>: try_cse(&self, node: Ptr<CheckedIntPtrToUint32>) -> ProcessResult = Self::try_cse::<CheckedIntPtrToUint32, 1, { NodeBase::OPCODE_OF_CHECKED_INT_PTR_TO_UINT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_INT_PTR_TO_UINT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_INT_PTR_TO_UINT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedNumberOrOddballToUint8Clamped>: try_cse(&self, node: Ptr<CheckedNumberOrOddballToUint8Clamped>) -> ProcessResult = Self::try_cse::<CheckedNumberOrOddballToUint8Clamped, 1, { NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_UINT8_CLAMPED as u16 }, { NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_UINT8_CLAMPED as u16 }, { ADD_EXPRESSION_OP_CHECKED_NUMBER_OR_ODDBALL_TO_UINT8_CLAMPED as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedNumberToFloat64>: try_cse(&self, node: Ptr<CheckedNumberToFloat64>) -> ProcessResult = Self::try_cse::<CheckedNumberToFloat64, 1, { NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_FLOAT64 as u16 }, { NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_CHECKED_NUMBER_TO_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedNumberToInt32>: try_cse(&self, node: Ptr<CheckedNumberToInt32>) -> ProcessResult = Self::try_cse::<CheckedNumberToInt32, 1, { NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_INT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_INT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_NUMBER_TO_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedSmiDecrement>: try_cse(&self, node: Ptr<CheckedSmiDecrement>) -> ProcessResult = Self::try_cse::<CheckedSmiDecrement, 1, { NodeBase::OPCODE_OF_CHECKED_SMI_DECREMENT as u16 }, { NodeBase::OPCODE_OF_CHECKED_SMI_DECREMENT as u16 }, { ADD_EXPRESSION_OP_CHECKED_SMI_DECREMENT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedSmiIncrement>: try_cse(&self, node: Ptr<CheckedSmiIncrement>) -> ProcessResult = Self::try_cse::<CheckedSmiIncrement, 1, { NodeBase::OPCODE_OF_CHECKED_SMI_INCREMENT as u16 }, { NodeBase::OPCODE_OF_CHECKED_SMI_INCREMENT as u16 }, { ADD_EXPRESSION_OP_CHECKED_SMI_INCREMENT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedSmiSizedInt32>: try_cse(&self, node: Ptr<CheckedSmiSizedInt32>) -> ProcessResult = Self::try_cse::<CheckedSmiSizedInt32, 1, { NodeBase::OPCODE_OF_CHECKED_SMI_SIZED_INT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_SMI_SIZED_INT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_SMI_SIZED_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedSmiTagFloat64>: try_cse(&self, node: Ptr<CheckedSmiTagFloat64>) -> ProcessResult = Self::try_cse::<CheckedSmiTagFloat64, 1, { NodeBase::OPCODE_OF_CHECKED_SMI_TAG_FLOAT64 as u16 }, { NodeBase::OPCODE_OF_CHECKED_SMI_TAG_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_CHECKED_SMI_TAG_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedSmiTagHoleyFloat64>: try_cse(&self, node: Ptr<CheckedSmiTagHoleyFloat64>) -> ProcessResult = Self::try_cse::<CheckedSmiTagHoleyFloat64, 1, { NodeBase::OPCODE_OF_CHECKED_SMI_TAG_HOLEY_FLOAT64 as u16 }, { NodeBase::OPCODE_OF_CHECKED_SMI_TAG_HOLEY_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_CHECKED_SMI_TAG_HOLEY_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedSmiTagInt32>: try_cse(&self, node: Ptr<CheckedSmiTagInt32>) -> ProcessResult = Self::try_cse::<CheckedSmiTagInt32, 1, { NodeBase::OPCODE_OF_CHECKED_SMI_TAG_INT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_SMI_TAG_INT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_SMI_TAG_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedSmiTagIntPtr>: try_cse(&self, node: Ptr<CheckedSmiTagIntPtr>) -> ProcessResult = Self::try_cse::<CheckedSmiTagIntPtr, 1, { NodeBase::OPCODE_OF_CHECKED_SMI_TAG_INT_PTR as u16 }, { NodeBase::OPCODE_OF_CHECKED_SMI_TAG_INT_PTR as u16 }, { ADD_EXPRESSION_OP_CHECKED_SMI_TAG_INT_PTR as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedSmiTagUint32>: try_cse(&self, node: Ptr<CheckedSmiTagUint32>) -> ProcessResult = Self::try_cse::<CheckedSmiTagUint32, 1, { NodeBase::OPCODE_OF_CHECKED_SMI_TAG_UINT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_SMI_TAG_UINT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_SMI_TAG_UINT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedSmiUntag>: try_cse(&self, node: Ptr<CheckedSmiUntag>) -> ProcessResult = Self::try_cse::<CheckedSmiUntag, 1, { NodeBase::OPCODE_OF_CHECKED_SMI_UNTAG as u16 }, { NodeBase::OPCODE_OF_CHECKED_SMI_UNTAG as u16 }, { ADD_EXPRESSION_OP_CHECKED_SMI_UNTAG as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedUint32ToInt32>: try_cse(&self, node: Ptr<CheckedUint32ToInt32>) -> ProcessResult = Self::try_cse::<CheckedUint32ToInt32, 1, { NodeBase::OPCODE_OF_CHECKED_UINT32_TO_INT32 as u16 }, { NodeBase::OPCODE_OF_CHECKED_UINT32_TO_INT32 as u16 }, { ADD_EXPRESSION_OP_CHECKED_UINT32_TO_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ConsStringMap>: try_cse(&self, node: Ptr<ConsStringMap>) -> ProcessResult = Self::try_cse::<ConsStringMap, 2, { NodeBase::OPCODE_OF_CONS_STRING_MAP as u16 }, { NodeBase::OPCODE_OF_CONS_STRING_MAP as u16 }, { ADD_EXPRESSION_OP_CONS_STRING_MAP as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ConvertHoleToUndefined>: try_cse(&self, node: Ptr<ConvertHoleToUndefined>) -> ProcessResult = Self::try_cse::<ConvertHoleToUndefined, 1, { NodeBase::OPCODE_OF_CONVERT_HOLE_TO_UNDEFINED as u16 }, { NodeBase::OPCODE_OF_CONVERT_HOLE_TO_UNDEFINED as u16 }, { ADD_EXPRESSION_OP_CONVERT_HOLE_TO_UNDEFINED as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Abs>: try_cse(&self, node: Ptr<Float64Abs>) -> ProcessResult = Self::try_cse::<Float64Abs, 1, { NodeBase::OPCODE_OF_FLOAT64_ABS as u16 }, { NodeBase::OPCODE_OF_FLOAT64_ABS as u16 }, { ADD_EXPRESSION_OP_FLOAT64_ABS as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64CountLeadingZeros>: try_cse(&self, node: Ptr<Float64CountLeadingZeros>) -> ProcessResult = Self::try_cse::<Float64CountLeadingZeros, 1, { NodeBase::OPCODE_OF_FLOAT64_COUNT_LEADING_ZEROS as u16 }, { NodeBase::OPCODE_OF_FLOAT64_COUNT_LEADING_ZEROS as u16 }, { ADD_EXPRESSION_OP_FLOAT64_COUNT_LEADING_ZEROS as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Divide>: try_cse(&self, node: Ptr<Float64Divide>) -> ProcessResult = Self::try_cse::<Float64Divide, 2, { NodeBase::OPCODE_OF_FLOAT64_DIVIDE as u16 }, { NodeBase::OPCODE_OF_FLOAT64_DIVIDE as u16 }, { ADD_EXPRESSION_OP_FLOAT64_DIVIDE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Exponentiate>: try_cse(&self, node: Ptr<Float64Exponentiate>) -> ProcessResult = Self::try_cse::<Float64Exponentiate, 2, { NodeBase::OPCODE_OF_FLOAT64_EXPONENTIATE as u16 }, { NodeBase::OPCODE_OF_FLOAT64_EXPONENTIATE as u16 }, { ADD_EXPRESSION_OP_FLOAT64_EXPONENTIATE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Modulus>: try_cse(&self, node: Ptr<Float64Modulus>) -> ProcessResult = Self::try_cse::<Float64Modulus, 2, { NodeBase::OPCODE_OF_FLOAT64_MODULUS as u16 }, { NodeBase::OPCODE_OF_FLOAT64_MODULUS as u16 }, { ADD_EXPRESSION_OP_FLOAT64_MODULUS as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Negate>: try_cse(&self, node: Ptr<Float64Negate>) -> ProcessResult = Self::try_cse::<Float64Negate, 1, { NodeBase::OPCODE_OF_FLOAT64_NEGATE as u16 }, { NodeBase::OPCODE_OF_FLOAT64_NEGATE as u16 }, { ADD_EXPRESSION_OP_FLOAT64_NEGATE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64RoundToFloat32>: try_cse(&self, node: Ptr<Float64RoundToFloat32>) -> ProcessResult = Self::try_cse::<Float64RoundToFloat32, 1, { NodeBase::OPCODE_OF_FLOAT64_ROUND_TO_FLOAT32 as u16 }, { NodeBase::OPCODE_OF_FLOAT64_ROUND_TO_FLOAT32 as u16 }, { ADD_EXPRESSION_OP_FLOAT64_ROUND_TO_FLOAT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64SameValue>: try_cse(&self, node: Ptr<Float64SameValue>) -> ProcessResult = Self::try_cse::<Float64SameValue, 2, { NodeBase::OPCODE_OF_FLOAT64_SAME_VALUE as u16 }, { NodeBase::OPCODE_OF_FLOAT64_SAME_VALUE as u16 }, { ADD_EXPRESSION_OP_FLOAT64_SAME_VALUE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Sqrt>: try_cse(&self, node: Ptr<Float64Sqrt>) -> ProcessResult = Self::try_cse::<Float64Sqrt, 1, { NodeBase::OPCODE_OF_FLOAT64_SQRT as u16 }, { NodeBase::OPCODE_OF_FLOAT64_SQRT as u16 }, { ADD_EXPRESSION_OP_FLOAT64_SQRT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Subtract>: try_cse(&self, node: Ptr<Float64Subtract>) -> ProcessResult = Self::try_cse::<Float64Subtract, 2, { NodeBase::OPCODE_OF_FLOAT64_SUBTRACT as u16 }, { NodeBase::OPCODE_OF_FLOAT64_SUBTRACT as u16 }, { ADD_EXPRESSION_OP_FLOAT64_SUBTRACT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64ToString>: try_cse(&self, node: Ptr<Float64ToString>) -> ProcessResult = Self::try_cse::<Float64ToString, 1, { NodeBase::OPCODE_OF_FLOAT64_TO_STRING as u16 }, { NodeBase::OPCODE_OF_FLOAT64_TO_STRING as u16 }, { ADD_EXPRESSION_OP_FLOAT64_TO_STRING as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64ToUint8Clamped>: try_cse(&self, node: Ptr<Float64ToUint8Clamped>) -> ProcessResult = Self::try_cse::<Float64ToUint8Clamped, 1, { NodeBase::OPCODE_OF_FLOAT64_TO_UINT8_CLAMPED as u16 }, { NodeBase::OPCODE_OF_FLOAT64_TO_UINT8_CLAMPED as u16 }, { ADD_EXPRESSION_OP_FLOAT64_TO_UINT8_CLAMPED as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<HoleyFloat64IsUndefinedOrHole>: try_cse(&self, node: Ptr<HoleyFloat64IsUndefinedOrHole>) -> ProcessResult = Self::try_cse::<HoleyFloat64IsUndefinedOrHole, 1, { NodeBase::OPCODE_OF_HOLEY_FLOAT64_IS_UNDEFINED_OR_HOLE as u16 }, { NodeBase::OPCODE_OF_HOLEY_FLOAT64_IS_UNDEFINED_OR_HOLE as u16 }, { ADD_EXPRESSION_OP_HOLEY_FLOAT64_IS_UNDEFINED_OR_HOLE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32AbsWithOverflow>: try_cse(&self, node: Ptr<Int32AbsWithOverflow>) -> ProcessResult = Self::try_cse::<Int32AbsWithOverflow, 1, { NodeBase::OPCODE_OF_INT32_ABS_WITH_OVERFLOW as u16 }, { NodeBase::OPCODE_OF_INT32_ABS_WITH_OVERFLOW as u16 }, { ADD_EXPRESSION_OP_INT32_ABS_WITH_OVERFLOW as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32BitwiseNot>: try_cse(&self, node: Ptr<Int32BitwiseNot>) -> ProcessResult = Self::try_cse::<Int32BitwiseNot, 1, { NodeBase::OPCODE_OF_INT32_BITWISE_NOT as u16 }, { NodeBase::OPCODE_OF_INT32_BITWISE_NOT as u16 }, { ADD_EXPRESSION_OP_INT32_BITWISE_NOT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32CountLeadingZeros>: try_cse(&self, node: Ptr<Int32CountLeadingZeros>) -> ProcessResult = Self::try_cse::<Int32CountLeadingZeros, 1, { NodeBase::OPCODE_OF_INT32_COUNT_LEADING_ZEROS as u16 }, { NodeBase::OPCODE_OF_INT32_COUNT_LEADING_ZEROS as u16 }, { ADD_EXPRESSION_OP_INT32_COUNT_LEADING_ZEROS as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32Decrement>: try_cse(&self, node: Ptr<Int32Decrement>) -> ProcessResult = Self::try_cse::<Int32Decrement, 1, { NodeBase::OPCODE_OF_INT32_DECREMENT as u16 }, { NodeBase::OPCODE_OF_INT32_DECREMENT as u16 }, { ADD_EXPRESSION_OP_INT32_DECREMENT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32DecrementWithOverflow>: try_cse(&self, node: Ptr<Int32DecrementWithOverflow>) -> ProcessResult = Self::try_cse::<Int32DecrementWithOverflow, 1, { NodeBase::OPCODE_OF_INT32_DECREMENT_WITH_OVERFLOW as u16 }, { NodeBase::OPCODE_OF_INT32_DECREMENT_WITH_OVERFLOW as u16 }, { ADD_EXPRESSION_OP_INT32_DECREMENT_WITH_OVERFLOW as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32Divide>: try_cse(&self, node: Ptr<Int32Divide>) -> ProcessResult = Self::try_cse::<Int32Divide, 2, { NodeBase::OPCODE_OF_INT32_DIVIDE as u16 }, { NodeBase::OPCODE_OF_INT32_DIVIDE as u16 }, { ADD_EXPRESSION_OP_INT32_DIVIDE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32DivideWithOverflow>: try_cse(&self, node: Ptr<Int32DivideWithOverflow>) -> ProcessResult = Self::try_cse::<Int32DivideWithOverflow, 2, { NodeBase::OPCODE_OF_INT32_DIVIDE_WITH_OVERFLOW as u16 }, { NodeBase::OPCODE_OF_INT32_DIVIDE_WITH_OVERFLOW as u16 }, { ADD_EXPRESSION_OP_INT32_DIVIDE_WITH_OVERFLOW as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32Increment>: try_cse(&self, node: Ptr<Int32Increment>) -> ProcessResult = Self::try_cse::<Int32Increment, 1, { NodeBase::OPCODE_OF_INT32_INCREMENT as u16 }, { NodeBase::OPCODE_OF_INT32_INCREMENT as u16 }, { ADD_EXPRESSION_OP_INT32_INCREMENT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32IncrementWithOverflow>: try_cse(&self, node: Ptr<Int32IncrementWithOverflow>) -> ProcessResult = Self::try_cse::<Int32IncrementWithOverflow, 1, { NodeBase::OPCODE_OF_INT32_INCREMENT_WITH_OVERFLOW as u16 }, { NodeBase::OPCODE_OF_INT32_INCREMENT_WITH_OVERFLOW as u16 }, { ADD_EXPRESSION_OP_INT32_INCREMENT_WITH_OVERFLOW as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32ModulusWithOverflow>: try_cse(&self, node: Ptr<Int32ModulusWithOverflow>) -> ProcessResult = Self::try_cse::<Int32ModulusWithOverflow, 2, { NodeBase::OPCODE_OF_INT32_MODULUS_WITH_OVERFLOW as u16 }, { NodeBase::OPCODE_OF_INT32_MODULUS_WITH_OVERFLOW as u16 }, { ADD_EXPRESSION_OP_INT32_MODULUS_WITH_OVERFLOW as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32NegateWithOverflow>: try_cse(&self, node: Ptr<Int32NegateWithOverflow>) -> ProcessResult = Self::try_cse::<Int32NegateWithOverflow, 1, { NodeBase::OPCODE_OF_INT32_NEGATE_WITH_OVERFLOW as u16 }, { NodeBase::OPCODE_OF_INT32_NEGATE_WITH_OVERFLOW as u16 }, { ADD_EXPRESSION_OP_INT32_NEGATE_WITH_OVERFLOW as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32ShiftLeft>: try_cse(&self, node: Ptr<Int32ShiftLeft>) -> ProcessResult = Self::try_cse::<Int32ShiftLeft, 2, { NodeBase::OPCODE_OF_INT32_SHIFT_LEFT as u16 }, { NodeBase::OPCODE_OF_INT32_SHIFT_LEFT as u16 }, { ADD_EXPRESSION_OP_INT32_SHIFT_LEFT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32ShiftRight>: try_cse(&self, node: Ptr<Int32ShiftRight>) -> ProcessResult = Self::try_cse::<Int32ShiftRight, 2, { NodeBase::OPCODE_OF_INT32_SHIFT_RIGHT as u16 }, { NodeBase::OPCODE_OF_INT32_SHIFT_RIGHT as u16 }, { ADD_EXPRESSION_OP_INT32_SHIFT_RIGHT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32ShiftRightLogical>: try_cse(&self, node: Ptr<Int32ShiftRightLogical>) -> ProcessResult = Self::try_cse::<Int32ShiftRightLogical, 2, { NodeBase::OPCODE_OF_INT32_SHIFT_RIGHT_LOGICAL as u16 }, { NodeBase::OPCODE_OF_INT32_SHIFT_RIGHT_LOGICAL as u16 }, { ADD_EXPRESSION_OP_INT32_SHIFT_RIGHT_LOGICAL as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32Subtract>: try_cse(&self, node: Ptr<Int32Subtract>) -> ProcessResult = Self::try_cse::<Int32Subtract, 2, { NodeBase::OPCODE_OF_INT32_SUBTRACT as u16 }, { NodeBase::OPCODE_OF_INT32_SUBTRACT as u16 }, { ADD_EXPRESSION_OP_INT32_SUBTRACT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32SubtractWithOverflow>: try_cse(&self, node: Ptr<Int32SubtractWithOverflow>) -> ProcessResult = Self::try_cse::<Int32SubtractWithOverflow, 2, { NodeBase::OPCODE_OF_INT32_SUBTRACT_WITH_OVERFLOW as u16 }, { NodeBase::OPCODE_OF_INT32_SUBTRACT_WITH_OVERFLOW as u16 }, { ADD_EXPRESSION_OP_INT32_SUBTRACT_WITH_OVERFLOW as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32ToString>: try_cse(&self, node: Ptr<Int32ToString>) -> ProcessResult = Self::try_cse::<Int32ToString, 1, { NodeBase::OPCODE_OF_INT32_TO_STRING as u16 }, { NodeBase::OPCODE_OF_INT32_TO_STRING as u16 }, { ADD_EXPRESSION_OP_INT32_TO_STRING as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32ToUint8Clamped>: try_cse(&self, node: Ptr<Int32ToUint8Clamped>) -> ProcessResult = Self::try_cse::<Int32ToUint8Clamped, 1, { NodeBase::OPCODE_OF_INT32_TO_UINT8_CLAMPED as u16 }, { NodeBase::OPCODE_OF_INT32_TO_UINT8_CLAMPED as u16 }, { ADD_EXPRESSION_OP_INT32_TO_UINT8_CLAMPED as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<IntPtrToNumber>: try_cse(&self, node: Ptr<IntPtrToNumber>) -> ProcessResult = Self::try_cse::<IntPtrToNumber, 1, { NodeBase::OPCODE_OF_INT_PTR_TO_NUMBER as u16 }, { NodeBase::OPCODE_OF_INT_PTR_TO_NUMBER as u16 }, { ADD_EXPRESSION_OP_INT_PTR_TO_NUMBER as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<LogicalNot>: try_cse(&self, node: Ptr<LogicalNot>) -> ProcessResult = Self::try_cse::<LogicalNot, 1, { NodeBase::OPCODE_OF_LOGICAL_NOT as u16 }, { NodeBase::OPCODE_OF_LOGICAL_NOT as u16 }, { ADD_EXPRESSION_OP_LOGICAL_NOT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<NewConsString>: try_cse(&self, node: Ptr<NewConsString>) -> ProcessResult = Self::try_cse::<NewConsString, 3, { NodeBase::OPCODE_OF_NEW_CONS_STRING as u16 }, 0, { ADD_EXPRESSION_OP_NEW_CONS_STRING as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<NumberToString>: try_cse(&self, node: Ptr<NumberToString>) -> ProcessResult = Self::try_cse::<NumberToString, 1, { NodeBase::OPCODE_OF_NUMBER_TO_STRING as u16 }, { NodeBase::OPCODE_OF_NUMBER_TO_STRING as u16 }, { ADD_EXPRESSION_OP_NUMBER_TO_STRING as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<SmiToString>: try_cse(&self, node: Ptr<SmiToString>) -> ProcessResult = Self::try_cse::<SmiToString, 1, { NodeBase::OPCODE_OF_SMI_TO_STRING as u16 }, { NodeBase::OPCODE_OF_SMI_TO_STRING as u16 }, { ADD_EXPRESSION_OP_SMI_TO_STRING as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<StringConcat>: try_cse(&self, node: Ptr<StringConcat>) -> ProcessResult = Self::try_cse::<StringConcat, 2, { NodeBase::OPCODE_OF_STRING_CONCAT as u16 }, { NodeBase::OPCODE_OF_STRING_CONCAT as u16 }, { ADD_EXPRESSION_OP_STRING_CONCAT as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TaggedCountLeadingZeros>: try_cse(&self, node: Ptr<TaggedCountLeadingZeros>) -> ProcessResult = Self::try_cse::<TaggedCountLeadingZeros, 1, { NodeBase::OPCODE_OF_TAGGED_COUNT_LEADING_ZEROS as u16 }, { NodeBase::OPCODE_OF_TAGGED_COUNT_LEADING_ZEROS as u16 }, { ADD_EXPRESSION_OP_TAGGED_COUNT_LEADING_ZEROS as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TruncateCheckedNumberAsSafeIntToInt32>: try_cse(&self, node: Ptr<TruncateCheckedNumberAsSafeIntToInt32>) -> ProcessResult = Self::try_cse::<TruncateCheckedNumberAsSafeIntToInt32, 1, { NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_AS_SAFE_INT_TO_INT32 as u16 }, { NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_AS_SAFE_INT_TO_INT32 as u16 }, { ADD_EXPRESSION_OP_TRUNCATE_CHECKED_NUMBER_AS_SAFE_INT_TO_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TruncateFloat64AsSafeIntToInt32>: try_cse(&self, node: Ptr<TruncateFloat64AsSafeIntToInt32>) -> ProcessResult = Self::try_cse::<TruncateFloat64AsSafeIntToInt32, 1, { NodeBase::OPCODE_OF_TRUNCATE_FLOAT64_AS_SAFE_INT_TO_INT32 as u16 }, { NodeBase::OPCODE_OF_TRUNCATE_FLOAT64_AS_SAFE_INT_TO_INT32 as u16 }, { ADD_EXPRESSION_OP_TRUNCATE_FLOAT64_AS_SAFE_INT_TO_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TruncateFloat64ToInt32>: try_cse(&self, node: Ptr<TruncateFloat64ToInt32>) -> ProcessResult = Self::try_cse::<TruncateFloat64ToInt32, 1, { NodeBase::OPCODE_OF_TRUNCATE_FLOAT64_TO_INT32 as u16 }, { NodeBase::OPCODE_OF_TRUNCATE_FLOAT64_TO_INT32 as u16 }, { ADD_EXPRESSION_OP_TRUNCATE_FLOAT64_TO_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TruncateHoleyFloat64AsSafeIntToInt32>: try_cse(&self, node: Ptr<TruncateHoleyFloat64AsSafeIntToInt32>) -> ProcessResult = Self::try_cse::<TruncateHoleyFloat64AsSafeIntToInt32, 1, { NodeBase::OPCODE_OF_TRUNCATE_HOLEY_FLOAT64_AS_SAFE_INT_TO_INT32 as u16 }, { NodeBase::OPCODE_OF_TRUNCATE_HOLEY_FLOAT64_AS_SAFE_INT_TO_INT32 as u16 }, { ADD_EXPRESSION_OP_TRUNCATE_HOLEY_FLOAT64_AS_SAFE_INT_TO_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TruncateHoleyFloat64ToInt32>: try_cse(&self, node: Ptr<TruncateHoleyFloat64ToInt32>) -> ProcessResult = Self::try_cse::<TruncateHoleyFloat64ToInt32, 1, { NodeBase::OPCODE_OF_TRUNCATE_HOLEY_FLOAT64_TO_INT32 as u16 }, { NodeBase::OPCODE_OF_TRUNCATE_HOLEY_FLOAT64_TO_INT32 as u16 }, { ADD_EXPRESSION_OP_TRUNCATE_HOLEY_FLOAT64_TO_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TruncateUnsafeNumberAsSafeIntToInt32>: try_cse(&self, node: Ptr<TruncateUnsafeNumberAsSafeIntToInt32>) -> ProcessResult = Self::try_cse::<TruncateUnsafeNumberAsSafeIntToInt32, 1, { NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_AS_SAFE_INT_TO_INT32 as u16 }, { NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_AS_SAFE_INT_TO_INT32 as u16 }, { ADD_EXPRESSION_OP_TRUNCATE_UNSAFE_NUMBER_AS_SAFE_INT_TO_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Uint32ToNumber>: try_cse(&self, node: Ptr<Uint32ToNumber>) -> ProcessResult = Self::try_cse::<Uint32ToNumber, 1, { NodeBase::OPCODE_OF_UINT32_TO_NUMBER as u16 }, { NodeBase::OPCODE_OF_UINT32_TO_NUMBER as u16 }, { ADD_EXPRESSION_OP_UINT32_TO_NUMBER as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Uint32ToUint8Clamped>: try_cse(&self, node: Ptr<Uint32ToUint8Clamped>) -> ProcessResult = Self::try_cse::<Uint32ToUint8Clamped, 1, { NodeBase::OPCODE_OF_UINT32_TO_UINT8_CLAMPED as u16 }, { NodeBase::OPCODE_OF_UINT32_TO_UINT8_CLAMPED as u16 }, { ADD_EXPRESSION_OP_UINT32_TO_UINT8_CLAMPED as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<UnsafeFloat64ToInt32>: try_cse(&self, node: Ptr<UnsafeFloat64ToInt32>) -> ProcessResult = Self::try_cse::<UnsafeFloat64ToInt32, 1, { NodeBase::OPCODE_OF_UNSAFE_FLOAT64_TO_INT32 as u16 }, { NodeBase::OPCODE_OF_UNSAFE_FLOAT64_TO_INT32 as u16 }, { ADD_EXPRESSION_OP_UNSAFE_FLOAT64_TO_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<UnsafeHoleyFloat64ToInt32>: try_cse(&self, node: Ptr<UnsafeHoleyFloat64ToInt32>) -> ProcessResult = Self::try_cse::<UnsafeHoleyFloat64ToInt32, 1, { NodeBase::OPCODE_OF_UNSAFE_HOLEY_FLOAT64_TO_INT32 as u16 }, { NodeBase::OPCODE_OF_UNSAFE_HOLEY_FLOAT64_TO_INT32 as u16 }, { ADD_EXPRESSION_OP_UNSAFE_HOLEY_FLOAT64_TO_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<UnsafeInt32ToUint32>: try_cse(&self, node: Ptr<UnsafeInt32ToUint32>) -> ProcessResult = Self::try_cse::<UnsafeInt32ToUint32, 1, { NodeBase::OPCODE_OF_UNSAFE_INT32_TO_UINT32 as u16 }, { NodeBase::OPCODE_OF_UNSAFE_INT32_TO_UINT32 as u16 }, { ADD_EXPRESSION_OP_UNSAFE_INT32_TO_UINT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<UnsafeNumberToFloat64>: try_cse(&self, node: Ptr<UnsafeNumberToFloat64>) -> ProcessResult = Self::try_cse::<UnsafeNumberToFloat64, 1, { NodeBase::OPCODE_OF_UNSAFE_NUMBER_TO_FLOAT64 as u16 }, { NodeBase::OPCODE_OF_UNSAFE_NUMBER_TO_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_UNSAFE_NUMBER_TO_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<UnsafeSmiTagFloat64>: try_cse(&self, node: Ptr<UnsafeSmiTagFloat64>) -> ProcessResult = Self::try_cse::<UnsafeSmiTagFloat64, 1, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_FLOAT64 as u16 }, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<UnsafeSmiTagHoleyFloat64>: try_cse(&self, node: Ptr<UnsafeSmiTagHoleyFloat64>) -> ProcessResult = Self::try_cse::<UnsafeSmiTagHoleyFloat64, 1, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_HOLEY_FLOAT64 as u16 }, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_HOLEY_FLOAT64 as u16 }, { ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_HOLEY_FLOAT64 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<UnsafeSmiTagInt32>: try_cse(&self, node: Ptr<UnsafeSmiTagInt32>) -> ProcessResult = Self::try_cse::<UnsafeSmiTagInt32, 1, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT32 as u16 }, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT32 as u16 }, { ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<UnsafeSmiTagIntPtr>: try_cse(&self, node: Ptr<UnsafeSmiTagIntPtr>) -> ProcessResult = Self::try_cse::<UnsafeSmiTagIntPtr, 1, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT_PTR as u16 }, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT_PTR as u16 }, { ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT_PTR as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<UnsafeSmiTagUint32>: try_cse(&self, node: Ptr<UnsafeSmiTagUint32>) -> ProcessResult = Self::try_cse::<UnsafeSmiTagUint32, 1, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_UINT32 as u16 }, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_UINT32 as u16 }, { ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_UINT32 as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<UnsafeSmiUntag>: try_cse(&self, node: Ptr<UnsafeSmiUntag>) -> ProcessResult = Self::try_cse::<UnsafeSmiUntag, 1, { NodeBase::OPCODE_OF_UNSAFE_SMI_UNTAG as u16 }, { NodeBase::OPCODE_OF_UNSAFE_SMI_UNTAG as u16 }, { ADD_EXPRESSION_OP_UNSAFE_SMI_UNTAG as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<UnwrapStringWrapper>: try_cse(&self, node: Ptr<UnwrapStringWrapper>) -> ProcessResult = Self::try_cse::<UnwrapStringWrapper, 1, { NodeBase::OPCODE_OF_UNWRAP_STRING_WRAPPER as u16 }, { NodeBase::OPCODE_OF_UNWRAP_STRING_WRAPPER as u16 }, { ADD_EXPRESSION_OP_UNWRAP_STRING_WRAPPER as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckDetectableCallable>: try_cse(&self, node: Ptr<CheckDetectableCallable>) -> ProcessResult = Self::try_cse_check_detectable_callable);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckDynamicValue>: try_cse(&self, node: Ptr<CheckDynamicValue>) -> ProcessResult = Self::try_cse_check_dynamic_value);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckFloat64SameValue>: try_cse(&self, node: Ptr<CheckFloat64SameValue>) -> ProcessResult = Self::try_cse_check_float64_same_value);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckInstanceType>: try_cse(&self, node: Ptr<CheckInstanceType>) -> ProcessResult = Self::try_cse_check_instance_type);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckInt32Condition>: try_cse(&self, node: Ptr<CheckInt32Condition>) -> ProcessResult = Self::try_cse_check_int32_condition);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckJSDataViewBounds>: try_cse(&self, node: Ptr<CheckJSDataViewBounds>) -> ProcessResult = Self::try_cse_check_js_data_view_bounds);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckJSReceiverOrNullOrUndefined>: try_cse(&self, node: Ptr<CheckJSReceiverOrNullOrUndefined>) -> ProcessResult = Self::try_cse_check_js_receiver_or_null_or_undefined);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckNumber>: try_cse(&self, node: Ptr<CheckNumber>) -> ProcessResult = Self::try_cse_check_number);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckString>: try_cse(&self, node: Ptr<CheckString>) -> ProcessResult = Self::try_cse_check_string);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckStringOrOddball>: try_cse(&self, node: Ptr<CheckStringOrOddball>) -> ProcessResult = Self::try_cse_check_string_or_oddball);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckStringOrStringWrapper>: try_cse(&self, node: Ptr<CheckStringOrStringWrapper>) -> ProcessResult = Self::try_cse_check_string_or_string_wrapper);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckSymbol>: try_cse(&self, node: Ptr<CheckSymbol>) -> ProcessResult = Self::try_cse_check_symbol);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckValue>: try_cse(&self, node: Ptr<CheckValue>) -> ProcessResult = Self::try_cse_check_value);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckValueEqualsInt32>: try_cse(&self, node: Ptr<CheckValueEqualsInt32>) -> ProcessResult = Self::try_cse_check_value_equals_int32);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckValueEqualsString>: try_cse(&self, node: Ptr<CheckValueEqualsString>) -> ProcessResult = Self::try_cse_check_value_equals_string);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedInternalizedString>: try_cse(&self, node: Ptr<CheckedInternalizedString>) -> ProcessResult = Self::try_cse_checked_internalized_string);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedNumberOrOddballToFloat64>: try_cse(&self, node: Ptr<CheckedNumberOrOddballToFloat64>) -> ProcessResult = Self::try_cse_checked_number_or_oddball_to_float64);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedNumberOrOddballToHoleyFloat64>: try_cse(&self, node: Ptr<CheckedNumberOrOddballToHoleyFloat64>) -> ProcessResult = Self::try_cse_checked_number_or_oddball_to_holey_float64);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<CheckedObjectToIndex>: try_cse(&self, node: Ptr<CheckedObjectToIndex>) -> ProcessResult = Self::try_cse_checked_object_to_index);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ConstantGapMove>: try_cse(&self, node: Ptr<ConstantGapMove>) -> ProcessResult = Self::try_cse_4::<ConstantGapMove, { NodeBase::OPCODE_OF_CONSTANT_GAP_MOVE as u16 }, { ADD_EXPRESSION_OP_CONSTANT_GAP_MOVE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Dead>: try_cse(&self, node: Ptr<Dead>) -> ProcessResult = Self::try_cse_4::<Dead, { NodeBase::OPCODE_OF_DEAD as u16 }, { ADD_EXPRESSION_OP_DEAD as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<GapMove>: try_cse(&self, node: Ptr<GapMove>) -> ProcessResult = Self::try_cse_4::<GapMove, { NodeBase::OPCODE_OF_GAP_MOVE as u16 }, { ADD_EXPRESSION_OP_GAP_MOVE as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Trap>: try_cse(&self, node: Ptr<Trap>) -> ProcessResult = Self::try_cse_4::<Trap, { NodeBase::OPCODE_OF_TRAP as u16 }, { ADD_EXPRESSION_OP_TRAP as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Add>: try_cse(&self, node: Ptr<Float64Add>) -> ProcessResult = Self::try_cse_3::<Float64Add, { NodeBase::OPCODE_OF_FLOAT64_ADD as u16 }, { ADD_EXPRESSION_OP_FLOAT64_ADD as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Max>: try_cse(&self, node: Ptr<Float64Max>) -> ProcessResult = Self::try_cse_3::<Float64Max, { NodeBase::OPCODE_OF_FLOAT64_MAX as u16 }, { ADD_EXPRESSION_OP_FLOAT64_MAX as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Min>: try_cse(&self, node: Ptr<Float64Min>) -> ProcessResult = Self::try_cse_3::<Float64Min, { NodeBase::OPCODE_OF_FLOAT64_MIN as u16 }, { ADD_EXPRESSION_OP_FLOAT64_MIN as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Multiply>: try_cse(&self, node: Ptr<Float64Multiply>) -> ProcessResult = Self::try_cse_3::<Float64Multiply, { NodeBase::OPCODE_OF_FLOAT64_MULTIPLY as u16 }, { ADD_EXPRESSION_OP_FLOAT64_MULTIPLY as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64SpeculateSafeAdd>: try_cse(&self, node: Ptr<Float64SpeculateSafeAdd>) -> ProcessResult = Self::try_cse_3::<Float64SpeculateSafeAdd, { NodeBase::OPCODE_OF_FLOAT64_SPECULATE_SAFE_ADD as u16 }, { ADD_EXPRESSION_OP_FLOAT64_SPECULATE_SAFE_ADD as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32Add>: try_cse(&self, node: Ptr<Int32Add>) -> ProcessResult = Self::try_cse_3::<Int32Add, { NodeBase::OPCODE_OF_INT32_ADD as u16 }, { ADD_EXPRESSION_OP_INT32_ADD as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32AddWithOverflow>: try_cse(&self, node: Ptr<Int32AddWithOverflow>) -> ProcessResult = Self::try_cse_3::<Int32AddWithOverflow, { NodeBase::OPCODE_OF_INT32_ADD_WITH_OVERFLOW as u16 }, { ADD_EXPRESSION_OP_INT32_ADD_WITH_OVERFLOW as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32BitwiseAnd>: try_cse(&self, node: Ptr<Int32BitwiseAnd>) -> ProcessResult = Self::try_cse_3::<Int32BitwiseAnd, { NodeBase::OPCODE_OF_INT32_BITWISE_AND as u16 }, { ADD_EXPRESSION_OP_INT32_BITWISE_AND as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32BitwiseOr>: try_cse(&self, node: Ptr<Int32BitwiseOr>) -> ProcessResult = Self::try_cse_3::<Int32BitwiseOr, { NodeBase::OPCODE_OF_INT32_BITWISE_OR as u16 }, { ADD_EXPRESSION_OP_INT32_BITWISE_OR as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32BitwiseXor>: try_cse(&self, node: Ptr<Int32BitwiseXor>) -> ProcessResult = Self::try_cse_3::<Int32BitwiseXor, { NodeBase::OPCODE_OF_INT32_BITWISE_XOR as u16 }, { ADD_EXPRESSION_OP_INT32_BITWISE_XOR as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32Multiply>: try_cse(&self, node: Ptr<Int32Multiply>) -> ProcessResult = Self::try_cse_3::<Int32Multiply, { NodeBase::OPCODE_OF_INT32_MULTIPLY as u16 }, { ADD_EXPRESSION_OP_INT32_MULTIPLY as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32MultiplyOverflownBits>: try_cse(&self, node: Ptr<Int32MultiplyOverflownBits>) -> ProcessResult = Self::try_cse_3::<Int32MultiplyOverflownBits, { NodeBase::OPCODE_OF_INT32_MULTIPLY_OVERFLOWN_BITS as u16 }, { ADD_EXPRESSION_OP_INT32_MULTIPLY_OVERFLOWN_BITS as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32MultiplyWithOverflow>: try_cse(&self, node: Ptr<Int32MultiplyWithOverflow>) -> ProcessResult = Self::try_cse_3::<Int32MultiplyWithOverflow, { NodeBase::OPCODE_OF_INT32_MULTIPLY_WITH_OVERFLOW as u16 }, { ADD_EXPRESSION_OP_INT32_MULTIPLY_WITH_OVERFLOW as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TaggedEqual>: try_cse(&self, node: Ptr<TaggedEqual>) -> ProcessResult = Self::try_cse_3::<TaggedEqual, { NodeBase::OPCODE_OF_TAGGED_EQUAL as u16 }, { ADD_EXPRESSION_OP_TAGGED_EQUAL as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TaggedNotEqual>: try_cse(&self, node: Ptr<TaggedNotEqual>) -> ProcessResult = Self::try_cse_3::<TaggedNotEqual, { NodeBase::OPCODE_OF_TAGGED_NOT_EQUAL as u16 }, { ADD_EXPRESSION_OP_TAGGED_NOT_EQUAL as u16 }>);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Compare>: try_cse(&self, node: Ptr<Float64Compare>) -> ProcessResult = Self::try_cse_float64_compare);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Ieee754Binary>: try_cse(&self, node: Ptr<Float64Ieee754Binary>) -> ProcessResult = Self::try_cse_float64_ieee754_binary);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Ieee754Unary>: try_cse(&self, node: Ptr<Float64Ieee754Unary>) -> ProcessResult = Self::try_cse_float64_ieee754_unary);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64Round>: try_cse(&self, node: Ptr<Float64Round>) -> ProcessResult = Self::try_cse_float64_round);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64ToBoolean>: try_cse(&self, node: Ptr<Float64ToBoolean>) -> ProcessResult = Self::try_cse_float64_to_boolean);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64ToSilencedFloat64>: try_cse(&self, node: Ptr<Float64ToSilencedFloat64>) -> ProcessResult = Self::try_cse_float64_to_silenced_float64);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Float64ToTagged>: try_cse(&self, node: Ptr<Float64ToTagged>) -> ProcessResult = Self::try_cse_float64_to_tagged);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<HoleyFloat64ToTagged>: try_cse(&self, node: Ptr<HoleyFloat64ToTagged>) -> ProcessResult = Self::try_cse_holey_float64_to_tagged);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32Compare>: try_cse(&self, node: Ptr<Int32Compare>) -> ProcessResult = Self::try_cse_int32_compare);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32ToBoolean>: try_cse(&self, node: Ptr<Int32ToBoolean>) -> ProcessResult = Self::try_cse_int32_to_boolean);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<Int32ToNumber>: try_cse(&self, node: Ptr<Int32ToNumber>) -> ProcessResult = Self::try_cse_int32_to_number);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<IntPtrToBoolean>: try_cse(&self, node: Ptr<IntPtrToBoolean>) -> ProcessResult = Self::try_cse_int_ptr_to_boolean);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<StringEqual>: try_cse(&self, node: Ptr<StringEqual>) -> ProcessResult = Self::try_cse_string_equal);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TestTypeOf>: try_cse(&self, node: Ptr<TestTypeOf>) -> ProcessResult = Self::try_cse_test_type_of);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TestUndetectable>: try_cse(&self, node: Ptr<TestUndetectable>) -> ProcessResult = Self::try_cse_test_undetectable);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ThrowReferenceErrorIfTdzHole>: try_cse(&self, node: Ptr<ThrowReferenceErrorIfTdzHole>) -> ProcessResult = Self::try_cse_throw_reference_error_if_tdz_hole);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ToBoolean>: try_cse(&self, node: Ptr<ToBoolean>) -> ProcessResult = Self::try_cse_to_boolean);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<ToBooleanLogicalNot>: try_cse(&self, node: Ptr<ToBooleanLogicalNot>) -> ProcessResult = Self::try_cse_to_boolean_logical_not);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TruncateCheckedNumberOrOddballToInt32>: try_cse(&self, node: Ptr<TruncateCheckedNumberOrOddballToInt32>) -> ProcessResult = Self::try_cse_truncate_checked_number_or_oddball_to_int32);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<TruncateUnsafeNumberOrOddballToInt32>: try_cse(&self, node: Ptr<TruncateUnsafeNumberOrOddballToInt32>) -> ProcessResult = Self::try_cse_truncate_unsafe_number_or_oddball_to_int32);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<UnsafeNumberOrOddballToFloat64>: try_cse(&self, node: Ptr<UnsafeNumberOrOddballToFloat64>) -> ProcessResult = Self::try_cse_unsafe_number_or_oddball_to_float64);
rt::forward!(CommonSubexpressionEliminationProcessor as TryCse<UnsafeNumberOrOddballToHoleyFloat64>: try_cse(&self, node: Ptr<UnsafeNumberOrOddballToHoleyFloat64>) -> ProcessResult = Self::try_cse_unsafe_number_or_oddball_to_holey_float64);

pub trait FindExpression<T, NodeT, const N: u16>: Sized {
    unsafe fn find_expression(&self, hash: u32, inputs: Ptr<T>) -> Ptr<NodeT>;
}

pub trait FindExpressionWith2Args<const N: usize, T, U, NodeT, Args0, Args1>: Sized {
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, N>>,
        args: Ptr<T>,
        args_2: Ptr<U>,
    ) -> Ptr<NodeT>;
}

pub trait FindExpressionWithArgs<T, U, NodeT, Args0>: Sized {
    unsafe fn find_expression(&self, hash: u32, inputs: Ptr<T>, args: Ptr<U>) -> Ptr<NodeT>;
}

/// TODO(victorgomes): This eliminator is block-local -- it clears its state at
/// every basic-block boundary (PreProcessBasicBlock), so a bounds check only
/// subsumes redundant checks, and only certifies Smi-safe indices, within the
/// same block. Extend it to a dominator-tree / whole-graph walk so a check in a
/// dominating block can eliminate checks (and fold Smi-size artifacts) in
/// dominated successor blocks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundsCheckEliminationProcessor {
    pub graph: Ptr<Graph>,
    pub current_block: Ptr<BasicBlock>,
    pub current_block_bounds_checks: ZoneMap<Ptr<ValueNode>, BoundsCheckInfo>,
    pub current_block_smi_safe: ZoneAbslFlatHashSetValueNode,
    pub scanned_current_block: bool,
}

impl BoundsCheckEliminationProcessor {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().graph = other.graph;
        self.m().current_block = other.current_block;
        self.current_block_bounds_checks.construct_move(other.current_block_bounds_checks.p());
        self.m().current_block_smi_safe = ZoneAbslFlatHashSetValueNode::new_move(other.current_block_smi_safe.p());
        self.m().scanned_current_block = other.scanned_current_block;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.current_block_smi_safe.destroy();
        self.current_block_bounds_checks.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundsCheckInfo {
    pub max_index: i32,
    pub emitted: bool,
}

impl BoundsCheckEliminationProcessor {
    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>) {
        self.m().graph = graph;
        self.m().current_block = Ptr::null();
        self.current_block_bounds_checks.construct(graph.zone());
        self.current_block_smi_safe.construct(graph.zone(), 0);
        self.m().scanned_current_block = false;
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        self.m().current_block = block;
        self.current_block_bounds_checks.clear();
        RawHashSetValueNodeValueNodeFlatHashSetPolicy::clear(&self.current_block_smi_safe);
        self.m().scanned_current_block = false;
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<CheckTypedArrayBounds>, state: Ptr<ProcessingState>) -> ProcessResult {
        if self.try_elide(node.base.base.base.base.p(), state) {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_int32_condition(
        &self,
        node: Ptr<CheckInt32Condition>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.record_if_smi_safe_index(node);
        if self.try_elide(node.base.base.base.base.p(), state) {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_int32_is_smi(
        &self,
        node: Ptr<CheckInt32IsSmi>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if self.is_known_smi_safe(NodeBase::input_node_mut(&*node, 0)) {
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_sized_int32(
        &self,
        node: Ptr<CheckedSmiSizedInt32>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if self.is_known_smi_safe(NodeBase::input_node_mut(&*node, 0)) {
            NodeBase::overwrite_with_identity_to(&*node, NodeBase::input_node_mut(&*node, 0));
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn try_elide(&self, node: Ptr<Node>, state: Ptr<ProcessingState>) -> bool {
        let mut index: i32 = 0;
        let mut length: Ptr<ValueNode> = Ptr::null();
        if !self.try_get_constant_bounds_check(node, index.p(), length.p()) {
            return false;
        }
        if !self.scanned_current_block {
            self.find_max_constant_indices_in_block(state.node_index(), index, length);
        }
        let it = self.current_block_bounds_checks.find_mut(length.p());
        if eq(it, self.current_block_bounds_checks.end_mut()) {
            return false;
        }
        let parts = it.arrow().second.p();
        if !parts.emitted {
            // Rewrite the very first bounds check in the block to check the maximum
            // index.
            if index < parts.max_index {
                node.change_input(0, self.graph.get_int32_constant(parts.max_index).cast());
            }
            parts.m().emitted = true;
            return false;
        } else if index > parts.max_index {
            // This bounds check did not exist when find_max_constant_indices_in_block was
            // called. Its index is larger than the maximum we found then, so we have
            // to emit a bounds check.

            // Future bounds checks can be elided if their index is less than the
            // index of this bounds check.
            parts.m().max_index = index;
            return false;
        }
        // Any subsequent constant bounds checks on this length are redundant.
        true
    }

    #[inline]
    pub unsafe fn try_get_constant_bounds_check(
        &self,
        node: Ptr<Node>,
        index_val: Ptr<i32>,
        length: Ptr<Ptr<ValueNode>>,
    ) -> bool {
        let typed_bounds_check =
            node.try_cast_mut::<CheckTypedArrayBounds, { NodeBase::OPCODE_OF_CHECK_TYPED_ARRAY_BOUNDS as u16 }>();
        let index: Ptr<ValueNode>;
        if !typed_bounds_check.is_null() {
            index = typed_bounds_check.index_input().node();
            *length.m() = typed_bounds_check.length_input().node();
        } else {
            let int_bounds_check =
                node.try_cast_mut::<CheckInt32Condition, { NodeBase::OPCODE_OF_CHECK_INT32_CONDITION as u16 }>();
            if !int_bounds_check.is_null() {
                if matches!(int_bounds_check.condition(), AssertCondition::UnsignedLessThan) {
                    index = NodeBase::input_node_mut(&*int_bounds_check, 0);
                    *length.m() = NodeBase::input_node_mut(&*int_bounds_check, 1);
                } else {
                    return false;
                }
            } else {
                return false;
            }
        }
        let const_index = self.try_get_int32_constant(index);
        if const_index.to_bool() {
            if *const_index.deref_mut() >= 0 {
                *index_val.m() = *const_index.deref_mut();
                return true;
            }
        }
        false
    }

    /// TODO(ahaas): This is a copy of MaglevReducer::try_get_int32_constant. We
    /// should share this logic.
    #[inline]
    pub unsafe fn try_get_int32_constant(&self, value: Ptr<ValueNode>) -> optional_2<i32> {
        match value.opcode() {
            Opcode::HeapConstant => {
                let object = (*value).cast_mut::<HeapConstant>().object().base;
                if object.is_heap_number() && is_int32_double(object.as_heap_number().value()) {
                    return optional_2::from_value(rt::f64_to_i32(object.as_heap_number().value()));
                }
                return optional_2::new();
            }
            Opcode::Int32Constant => return optional_2::from_value((*value).cast_mut::<Int32Constant>().value()),
            Opcode::Uint32Constant => {
                let uint32_value = (*value).cast_mut::<Uint32Constant>().value();
                if uint32_value <= 2147483647 {
                    return optional_2::from_value(uint32_value as i32);
                }
                return optional_2::new();
            }
            Opcode::SmiConstant => return optional_2::from_value((*value).cast_mut::<SmiConstant>().value().value()),
            Opcode::Float64Constant => {
                let double_value = (*value).cast_mut::<Float64Constant>().value().get_scalar();
                if !is_int32_double(double_value) {
                    return optional_2::new();
                }
                return optional_2::from_value(fast_d2_i(double_value));
            }
            _ => {}
        }
        optional_2::new()
    }

    #[inline]
    pub unsafe fn find_max_constant_indices_in_block(
        &self,
        start_index: i32,
        initial_index_val: i32,
        initial_length: Ptr<ValueNode>,
    ) {
        self.m().scanned_current_block = true;
        // This function gets called when the first bounds check in the block with a
        // constant index is encountered. We can insert it directly into the map. We
        // then have to scan the rest of the block for other bounds checks with
        // constant indices.
        // emitted=
        self.current_block_bounds_checks.insert_pair_2(Ptr::to(&mut pair::with_u1(
            initial_length,
            BoundsCheckInfo { max_index: initial_index_val, emitted: false },
        )));
        let nodes = self.current_block.nodes();
        let mut i = start_index.wrapping_add(1) as usize;
        while i < nodes.size() {
            'next: {
                let node = *nodes.index(i);
                if node.is_null() {
                    break 'next;
                }
                let mut index: i32 = 0;
                let mut length: Ptr<ValueNode> = Ptr::null();
                if self.try_get_constant_bounds_check(node, index.p(), length.p()) {
                    let it = self.current_block_bounds_checks.find_mut(length.p());
                    if ne(it, self.current_block_bounds_checks.end_mut()) {
                        it.arrow().m().second.max_index = it.arrow().second.max_index.max(index);
                    } else {
                        // emitted=
                        self.current_block_bounds_checks.insert_pair_2(Ptr::to(&mut pair::with_u1(
                            length,
                            BoundsCheckInfo { max_index: index, emitted: false },
                        )));
                    }
                }
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn record_if_smi_safe_index(&self, node: Ptr<CheckInt32Condition>) {
        if !matches!(node.condition(), AssertCondition::UnsignedLessThan) {
            return;
        }
        if !self.is_smi_bounded_length(NodeBase::input_node_mut(&*node, 1)) {
            return;
        }
        RawHashSetValueNodeValueNodeFlatHashSetPolicy::insert_move::<Ptr<ValueNode>>(
            &self.current_block_smi_safe,
            Ptr::to(&mut NodeBase::input_node_mut(&*node, 0).unwrap_identities_mut()),
        );
    }

    #[inline]
    pub unsafe fn is_known_smi_safe(&self, node: Ptr<ValueNode>) -> bool {
        RawHashSetValueNodeValueNodeFlatHashSetPolicy::contains::<Ptr<ValueNode>, Ptr<ValueNode>>(
            &self.current_block_smi_safe,
            Ptr::to(&mut node.unwrap_identities_mut()),
        )
    }

    #[inline]
    pub unsafe fn is_smi_bounded_length(&self, mut length: Ptr<ValueNode>) -> bool {
        length = length.unwrap_identities_mut();
        while length.is::<{ NodeBase::OPCODE_OF_CHECKED_SMI_UNTAG as u16 }>()
            || length.is::<{ NodeBase::OPCODE_OF_UNSAFE_SMI_UNTAG as u16 }>()
        {
            length = length.input_node_mut(0).unwrap_identities_mut();
        }
        let load = length.try_cast_mut::<LoadTaggedField, { NodeBase::OPCODE_OF_LOAD_TAGGED_FIELD as u16 }>();
        if !load.is_null() {
            return matches!(load.is_array_length(), IsArrayLength::Yes) && load.type_() == node_type::SMI;
        }
        let c = self.try_get_int32_constant(length);
        if c.to_bool() {
            return *c.deref_mut() >= 0 && *c.deref_mut() <= Smi::MAX_VALUE;
        }
        false
    }
}

impl rt::Destroy for BoundsCheckEliminationProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut BoundsCheckEliminationProcessor) { BoundsCheckEliminationProcessor::destroy(&*this) }
}

rt::forward!(BoundsCheckEliminationProcessor as ProcessCheckedSmiSizedInt32<CheckTypedArrayBounds>: process(&self, node: Ptr<CheckTypedArrayBounds>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process);
rt::forward!(BoundsCheckEliminationProcessor as ProcessCheckedSmiSizedInt32<CheckInt32Condition>: process(&self, node: Ptr<CheckInt32Condition>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_int32_condition);
rt::forward!(BoundsCheckEliminationProcessor as ProcessCheckedSmiSizedInt32<CheckInt32IsSmi>: process(&self, node: Ptr<CheckInt32IsSmi>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_int32_is_smi);
rt::forward!(BoundsCheckEliminationProcessor as ProcessCheckedSmiSizedInt32<CheckedSmiSizedInt32>: process(&self, node: Ptr<CheckedSmiSizedInt32>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_sized_int32);

/// Removes checks that an Int32 would fit into a Smi. The graph has them where a
/// tagged Phi was untagged: untagging a Smi also checks that it is one, and Phi
/// untagging keeps that part of it. But what needs the check are only conversions
/// to a Smi that rely on it. All other uses are fine with any Int32.
///
/// This finds the values that can reach something that needs a Smi, going back
/// from there. It has to run before the range analysis, which believes the
/// checks and then elides overflow checks behind them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiSizeCheckEliminator {
    pub graph: Ptr<Graph>,
    /// The values for which something relies on an earlier check.
    pub needs_smi_size: ZoneAbslFlatHashSetValueNode,
    pub visited_objects: ZoneAbslFlatHashSetVirtualObject,
    pub worklist: ZoneVector<Ptr<ValueNode>>,
}

impl SmiSizeCheckEliminator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.visited_objects.destroy();
        self.needs_smi_size.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>) {
        self.m().graph = graph;
        self.needs_smi_size.construct(graph.zone(), 0);
        self.visited_objects.construct(graph.zone(), 0);
        self.m().worklist = ZoneVector::<Ptr<ValueNode>>::new(graph.zone());
    }

    #[inline]
    pub unsafe fn run(&self) {
        if !self.has_checks() {
            return;
        }
        let range = self.graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            if block.is_dead() {
                continue;
            }
            block.for_each_node_and_control(move |node: Ptr<NodeBase>| {
                if Self::accepts_any_number(node.opcode()) {
                    return;
                }
                if Self::accepts_any_untagged_number(node.opcode()) {
                    self.mark_tagged_inputs(node);
                } else {
                    self.mark_inputs(node);
                }
            });
        }
        // Objects that only exist in deopt frames can have fields for Smis.
        let range_2 = self.graph.eager_deopt_top_frames();
        let begin = RawHashSetDeoptFrame::begin::<Ptr<DeoptFrame>>(&*range_2);
        let end = RawHashSetDeoptFrame::end::<Ptr<DeoptFrame>>(&*range_2);
        while ne_const_iterator(begin.p(), end.p()) {
            let frame = *begin.deref();
            self.mark_fields(frame.get_virtual_objects());
            begin.inc();
        }
        let range_3 = self.graph.lazy_deopt_top_frames();
        let begin_2 = RawHashSetRegister::begin::<map_slot_type<Ptr<DeoptFrame>, pair<Register, i32>>>(&*range_3);
        let end_2 = RawHashSetRegister::end::<map_slot_type<Ptr<DeoptFrame>, pair<Register, i32>>>(&*range_3);
        while ne_const_iterator(begin_2.p(), end_2.p()) {
            let parts = begin_2.deref();
            let frame = parts.first.p();
            self.mark_fields((*frame).get_virtual_objects());
            begin_2.inc();
        }
        while !self.worklist.empty() {
            let node = *self.worklist.back_mut();
            self.worklist.pop_back();
            // What a load gives doesn't depend on the size of the index.
            if !node.properties().can_read() {
                self.mark_inputs(node.base.base.p());
            }
        }
        self.remove_checks();
    }

    #[inline]
    pub unsafe fn is_check(node: Ptr<NodeBase>) -> bool {
        node.is::<{ NodeBase::OPCODE_OF_CHECKED_SMI_SIZED_INT32 as u16 }>()
            || node.is::<{ NodeBase::OPCODE_OF_CHECK_INT32_IS_SMI as u16 }>()
    }

    #[inline]
    pub unsafe fn has_checks(&self) -> bool {
        let range = self.graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            if block.is_dead() {
                continue;
            }
            let range_2 = block.nodes();
            for node in rt::values(range_2.begin_mut(), range_2.end_mut()) {
                if !node.is_null() && Self::is_check(node.cast()) {
                    return true;
                }
            }
        }
        false
    }

    /// Nodes that work with any number as input. If the uses of their result need a
    /// Smi, then that has to hold for the inputs too, but that is seen there.
    #[inline]
    pub unsafe fn accepts_any_number(opcode: Opcode) -> bool {
        match opcode {
            Opcode::Phi | Opcode::Identity | Opcode::Int32ToNumber | Opcode::Return => true,
            _ => false,
        }
    }

    /// Nodes that work with any number where they have an untagged one as input,
    /// or that check it themselves.
    #[inline]
    pub unsafe fn accepts_any_untagged_number(opcode: Opcode) -> bool {
        match opcode {
            Opcode::Int32BitwiseAnd
            | Opcode::Int32BitwiseOr
            | Opcode::Int32BitwiseXor
            | Opcode::Int32ShiftLeft
            | Opcode::Int32ShiftRight
            | Opcode::Int32ShiftRightLogical
            | Opcode::Int32AbsWithOverflow
            | Opcode::Int32Add
            | Opcode::Int32Subtract
            | Opcode::Int32Multiply
            | Opcode::Int32MultiplyOverflownBits
            | Opcode::Int32Divide
            | Opcode::Int32Increment
            | Opcode::Int32Decrement
            | Opcode::Int32AddWithOverflow
            | Opcode::Int32SubtractWithOverflow
            | Opcode::Int32MultiplyWithOverflow
            | Opcode::Int32DivideWithOverflow
            | Opcode::Int32ModulusWithOverflow
            | Opcode::Int32BitwiseNot
            | Opcode::Int32NegateWithOverflow
            | Opcode::Int32IncrementWithOverflow
            | Opcode::Int32DecrementWithOverflow
            | Opcode::Int32Compare
            | Opcode::Int32ToBoolean
            | Opcode::Float64Abs
            | Opcode::Float64Add
            | Opcode::Float64SpeculateSafeAdd
            | Opcode::Float64Subtract
            | Opcode::Float64Multiply
            | Opcode::Float64Divide
            | Opcode::Float64Exponentiate
            | Opcode::Float64Modulus
            | Opcode::Float64Negate
            | Opcode::Float64Max
            | Opcode::Float64Min
            | Opcode::Float64RoundToFloat32
            | Opcode::Float64Round
            | Opcode::Float64Compare
            | Opcode::Float64SameValue
            | Opcode::Float64ToBoolean
            | Opcode::Float64Ieee754Unary
            | Opcode::Float64Ieee754Binary
            | Opcode::Float64Sqrt
            | Opcode::CheckInt32IsSmi
            | Opcode::CheckedSmiSizedInt32
            | Opcode::ChangeInt32ToFloat64
            | Opcode::ChangeInt32ToHoleyFloat64
            | Opcode::ChangeUint32ToFloat64
            | Opcode::ChangeUint32ToHoleyFloat64
            | Opcode::ChangeFloat64ToHoleyFloat64
            | Opcode::CheckedInt32ToUint32
            | Opcode::UnsafeInt32ToUint32
            | Opcode::CheckedUint32ToInt32
            | Opcode::CheckedFloat64ToInt32
            | Opcode::CheckedHoleyFloat64ToInt32
            | Opcode::TruncateUint32ToInt32
            | Opcode::TruncateFloat64ToInt32
            | Opcode::TruncateHoleyFloat64ToInt32
            | Opcode::CheckedSmiTagInt32
            | Opcode::CheckedSmiTagUint32
            | Opcode::CheckedSmiTagFloat64
            | Opcode::CheckedSmiTagHoleyFloat64
            | Opcode::CheckInt32Condition
            | Opcode::CheckTypedArrayBounds
            | Opcode::BranchIfInt32Compare
            | Opcode::BranchIfInt32ToBooleanTrue
            | Opcode::BranchIfInt32BitwiseAndNonZero
            | Opcode::LoadFixedArrayElement
            | Opcode::LoadFixedDoubleArrayElement
            | Opcode::LoadHoleyFixedDoubleArrayElement
            | Opcode::LoadSignedIntTypedArrayElement
            | Opcode::LoadUnsignedIntTypedArrayElement
            | Opcode::LoadDoubleTypedArrayElement
            | Opcode::LoadSignedIntConstantTypedArrayElement
            | Opcode::LoadUnsignedIntConstantTypedArrayElement
            | Opcode::LoadDoubleConstantTypedArrayElement
            | Opcode::StoreFixedArrayElementWithWriteBarrier
            | Opcode::StoreFixedArrayElementNoWriteBarrier
            | Opcode::StoreFixedDoubleArrayElement
            | Opcode::StoreIntTypedArrayElement
            | Opcode::StoreDoubleTypedArrayElement
            | Opcode::StoreIntConstantTypedArrayElement
            | Opcode::StoreDoubleConstantTypedArrayElement => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn mark(&self, mut node: Ptr<ValueNode>) {
        node = node.unwrap_identities_mut();
        if is_constant_node(node.opcode()) {
            return;
        }
        // Other tagged values don't come from an Int32.
        if node.is_tagged()
            && !node.is::<{ NodeBase::OPCODE_OF_INT32_TO_NUMBER as u16 }>()
            && !node.is::<{ NodeBase::OPCODE_OF_PHI as u16 }>()
        {
            return;
        }
        if RawHashSetValueNodeValueNodeFlatHashSetPolicy::insert_value(&self.needs_smi_size, node.p()).second {
            self.worklist.push_back_copy(node.p());
        }
    }

    #[inline]
    pub unsafe fn mark_inputs(&self, node: Ptr<NodeBase>) {
        let range = node.inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let input = begin.deref();
            self.mark(input.node());
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn mark_tagged_inputs(&self, node: Ptr<NodeBase>) {
        let range = node.inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let input = begin.deref();
            if input.node().is_tagged() {
                self.mark(input.node());
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn mark_fields(&self, objects: VirtualObjectList) {
        let begin = objects.begin();
        let end = objects.end();
        while begin.ne(end) {
            let object = *begin.deref();
            // The rest of the list was visited with this object.
            if !RawHashSetVirtualObject::insert_value(&self.visited_objects, object.p()).second {
                return;
            }
            object.for_each_slot_closure_2::<ValueNode, Field>(
                move |value: Ptr<ValueNode>, _: Field| -> bool {
                    if !value.is_null() {
                        self.mark(value.unwrap());
                    }
                    true
                },
                ForEachSlotIterationMode::Default,
            );
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn remove_checks(&self) {
        let range = self.graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            if block.is_dead() {
                continue;
            }
            let range_2 = block.nodes();
            for node in rt::each(range_2.begin_mut(), range_2.end_mut()) {
                if (*node).is_null() || !Self::is_check((*node).cast()) {
                    continue;
                }
                let input = (*node).input_node_mut(0).unwrap_identities_mut();
                if RawHashSetValueNodeValueNodeFlatHashSetPolicy::contains::<Ptr<ValueNode>, Ptr<ValueNode>>(
                    &self.needs_smi_size,
                    input.p(),
                ) {
                    continue;
                }
                let check = (*node)
                    .try_cast_mut::<CheckedSmiSizedInt32, { NodeBase::OPCODE_OF_CHECKED_SMI_SIZED_INT32 as u16 }>();
                if !check.is_null() {
                    if RawHashSetValueNodeValueNodeFlatHashSetPolicy::contains::<
                        Ptr<CheckedSmiSizedInt32>,
                        Ptr<ValueNode>,
                    >(&self.needs_smi_size, check.p())
                    {
                        continue;
                    }
                    NodeBase::overwrite_with_identity_to(&*check, input);
                }
                *node.m() = Ptr::null();
            }
        }
        let range_2 = self.graph.blocks();
        for block in rt::values(range_2.begin_mut(), range_2.end_mut()) {
            if block.is_dead() {
                continue;
            }
            block.for_each_node_and_control(|node: Ptr<NodeBase>| {
                let mut i: i32 = 0;
                while i < node.input_count() {
                    let input = node.input_node_mut(i);
                    if !input.is_null() && input.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
                        node.change_input(i, input.unwrap_identities_mut());
                    }
                    i += 1;
                }
            });
        }
    }
}

impl rt::Destroy for SmiSizeCheckEliminator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmiSizeCheckEliminator) { SmiSizeCheckEliminator::destroy(&*this) }
}
