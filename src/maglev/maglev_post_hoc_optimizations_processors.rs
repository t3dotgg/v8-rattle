// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-post-hoc-optimizations-processors.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::cout;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_PrintNodeLabel_0, op_shl_StdoutStream_PrintNode_0,
    op_shl_StdoutStream_e02d, op_shl_i8_array_ref,
};
use crate::lib::__ranges::transform_view::{op_eq, transform_view, transform_view___iterator};
use crate::lib::__tree::{__tree_iterator_00b2, __tree_iterator_3dda, __tree_node_4a0d, __tree_node_daaa};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_76855, pair, pair_DeoptFrame_ptr_pair_Register_i32};
use crate::lib::__vector::vector::__Cr_vector_Node_ptr_0d15a;
use crate::lib::array::{__Cr_array_92459, __Cr_array_b7f31};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_ValueNode_ptr_6f3b, map_f593};
use crate::lib::tuple::{__Cr_apply_Lambda_ref_tuple_ref_1370_07213, __Cr_apply_Lambda_ref_tuple_ref_1370_bef5f};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::small_vector::{SmallVector_5b23, SmallVector_ValueNode_ptr_8, base_kInlineSize_ff5f3};
use crate::src::base::threaded_list::{
    ThreadedListBase_InlinedAllocation_EmptyBase, ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_,
    ThreadedListBase_Phi_EmptyBase, ThreadedListBase_Phi_EmptyBase_Iterator_,
};
use crate::src::codegen::bailout_reason::{AbortReason, abort_reason};
use crate::src::common::globals::ExternalArrayType;
use crate::src::common::operation::Operation;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{HeapNumberRef, HeapObjectRef, InternalizedStringRef, NameRef, ObjectRef};
use crate::src::copies::lib::tuple::{
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_2a147,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_2a2a3,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_49284,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_51356,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_5cba1,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_745ec,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_8e98a,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_9b9d4,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_bf5db,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_ef75c,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_fca5c,
    __Cr_apply_Lambda_tuple_Ieee754Function_Lambda_ref_tuple_Ieee754Function_ref_1370_0ecb6,
    __Cr_apply_Lambda_tuple_Ieee754Function_Lambda_ref_tuple_Ieee754Function_ref_1370_7668c,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_05512, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e3245,
    __Cr_apply_Lambda_tuple_NameRef_Lambda_ref_tuple_NameRef_ref_1370_91211,
    __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_3b9b9,
    __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_762ce,
    __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_8e39a,
    __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_9bbce,
    __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_b4aea,
    __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_c425a,
    __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_3af76,
    __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_632e1,
    __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_9cec8,
    __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_c9032,
    __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_19b96,
    __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_7b9ab,
    __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_afa7d,
    __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_b5124, apply_Lambda_355f, apply_Lambda_3c50,
    apply_Lambda_436b, apply_Lambda_469e, apply_Lambda_4985, apply_Lambda_4b08, apply_Lambda_7d57, apply_Lambda_981f,
    apply_Lambda_ac4d, apply_Lambda_ae1b, apply_Lambda_ed05, apply_Lambda_tuple_Conversion,
    apply_Lambda_tuple_DeoptimizeReason, apply_Lambda_tuple_ExternalArrayType, apply_Lambda_tuple_Kind,
    apply_Lambda_tuple_LiteralFlag,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::flags::flags::v8_flags;
use crate::src::interpreter::bytecode_flags_and_tokens::TestTypeOfFlags_LiteralFlag;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_cse::{
    CanonicalizeCommutative, HashNode, HashNode_21b5, HashNode_AssertInt32, HashNode_AssertPeeled,
    HashNode_BigIntBinaryOperation, HashNode_BigIntCompare, HashNode_CheckDetectableCallable,
    HashNode_CheckDynamicValue, HashNode_CheckFloat64SameValue, HashNode_CheckInstanceType,
    HashNode_CheckInt32Condition, HashNode_CheckJSDataViewBounds, HashNode_CheckJSReceiverOrNullOrUndefined,
    HashNode_CheckNumber, HashNode_CheckString, HashNode_CheckStringOrOddball, HashNode_CheckStringOrStringWrapper,
    HashNode_CheckSymbol, HashNode_CheckValue, HashNode_CheckValueEqualsInt32, HashNode_CheckValueEqualsString,
    HashNode_CheckedInternalizedString, HashNode_CheckedNumberOrOddballToFloat64, HashNode_CheckedObjectToIndex,
    HashNode_Float64Compare, HashNode_Float64Ieee754Binary, HashNode_Float64Ieee754Unary, HashNode_Float64Round,
    HashNode_Float64ToBoolean, HashNode_Float64ToSilencedFloat64, HashNode_Float64ToTagged,
    HashNode_HoleyFloat64ToTagged, HashNode_Int32Compare, HashNode_Int32ToBoolean, HashNode_Int32ToNumber,
    HashNode_IntPtrToBoolean, HashNode_StringEqual, HashNode_TestTypeOf, HashNode_TestUndetectable,
    HashNode_ThrowReferenceErrorIfTdzHole, HashNode_ToBoolean, HashNode_ToBooleanLogicalNot,
    HashNode_UnsafeNumberOrOddballToFloat64, HashNode_a6e5, HashNode_array_ValueNode_ptr_0_ref, HashNode_c78b,
    HashNode_cfbf,
};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNode, PrintNodeLabel, op_shl_PrintNodeLabel_ref};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, ProcessResult, ProcessingState, block_process_result, process_result,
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
    ConstantGapMove, ConvertHoleToUndefined, Dead, DeoptFrame, EagerDeoptInfo, ExceptionHandlerInfo, Float64Abs,
    Float64Add, Float64Compare, Float64Constant, Float64CountLeadingZeros, Float64Divide, Float64Exponentiate,
    Float64Ieee754Binary, Float64Ieee754Binary_Ieee754Function, Float64Ieee754Unary,
    Float64Ieee754Unary_Ieee754Function, Float64Max, Float64Min, Float64Modulus, Float64Multiply, Float64Negate,
    Float64Round, Float64RoundToFloat32, Float64Round_Kind, Float64SameValue, Float64SpeculateSafeAdd, Float64Sqrt,
    Float64Subtract, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString, Float64ToTagged,
    Float64ToUint8Clamped, GapMove, HeapConstant, HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, InitialValue,
    InlinedAllocation, Input, Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot,
    Int32BitwiseOr, Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement,
    Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow,
    Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow,
    Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract,
    Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString, Int32ToUint8Clamped, IntPtrToBoolean,
    IntPtrToNumber, IsTruncatingToInt32, JumpLoop, LazyDeoptInfo, LoadTaggedField, LogicalNot, NewConsString, Node,
    NodeBase, NodeBase_inputs_Lambda_2206, NumberConversionMode, NumberToString, Phi, SmiConstant, SmiToString,
    StringConcat, StringEqual, StringEqualInputMode, TaggedCountLeadingZeros, TaggedEqual, TaggedNotEqual, TestTypeOf,
    TestUndetectable, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToBoolean, ToBooleanLogicalNot, Trap,
    TruncateCheckedNumberAsSafeIntToInt32, TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32,
    TruncateFloat64ToInt32, TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TurbofanStaticAssert, Uint32Constant,
    Uint32ToNumber, Uint32ToUint8Clamped, UnconditionalControlNode, UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToInt32,
    UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64, UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64,
    UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32,
    UnsafeSmiUntag, UnwrapStringWrapper, UseRepresentation, ValueNode, ValueRepresentation, assert_condition,
    is_array_length, maglev_IsDead_T_12105_365db, maglev_IsDead_T_12105_3b5fd, opcode, use_representation,
    value_representation,
};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_known_node_aspects::{
    KnownNodeAspects, KnownNodeAspects_AddExpression_04e8_op, KnownNodeAspects_AddExpression_39a3_op,
    KnownNodeAspects_AddExpression_7fb3_op, KnownNodeAspects_AddExpression_AssertInt32_op,
    KnownNodeAspects_AddExpression_AssertPeeled_op, KnownNodeAspects_AddExpression_BigIntBinaryOperation_op,
    KnownNodeAspects_AddExpression_BigIntCompare_op, KnownNodeAspects_AddExpression_CheckDetectableCallable_op,
    KnownNodeAspects_AddExpression_CheckDynamicValue_op, KnownNodeAspects_AddExpression_CheckFloat64SameValue_op,
    KnownNodeAspects_AddExpression_CheckInstanceType_op, KnownNodeAspects_AddExpression_CheckInt32Condition_op,
    KnownNodeAspects_AddExpression_CheckJSDataViewBounds_op,
    KnownNodeAspects_AddExpression_CheckJSReceiverOrNullOrUndefined_op, KnownNodeAspects_AddExpression_CheckNumber_op,
    KnownNodeAspects_AddExpression_CheckStringOrOddball_op,
    KnownNodeAspects_AddExpression_CheckStringOrStringWrapper_op, KnownNodeAspects_AddExpression_CheckString_op,
    KnownNodeAspects_AddExpression_CheckSymbol_op, KnownNodeAspects_AddExpression_CheckValueEqualsInt32_op,
    KnownNodeAspects_AddExpression_CheckValueEqualsString_op, KnownNodeAspects_AddExpression_CheckValue_op,
    KnownNodeAspects_AddExpression_CheckedInternalizedString_op,
    KnownNodeAspects_AddExpression_CheckedNumberOrOddballToFloat64_op,
    KnownNodeAspects_AddExpression_CheckedObjectToIndex_op, KnownNodeAspects_AddExpression_Float64Compare_op,
    KnownNodeAspects_AddExpression_Float64Ieee754Binary_op, KnownNodeAspects_AddExpression_Float64Ieee754Unary_op,
    KnownNodeAspects_AddExpression_Float64Round_op, KnownNodeAspects_AddExpression_Float64ToBoolean_op,
    KnownNodeAspects_AddExpression_Float64ToSilencedFloat64_op, KnownNodeAspects_AddExpression_Float64ToTagged_op,
    KnownNodeAspects_AddExpression_HoleyFloat64ToTagged_op, KnownNodeAspects_AddExpression_Int32Compare_op,
    KnownNodeAspects_AddExpression_Int32ToBoolean_op, KnownNodeAspects_AddExpression_Int32ToNumber_op,
    KnownNodeAspects_AddExpression_IntPtrToBoolean_op, KnownNodeAspects_AddExpression_NewConsString_op,
    KnownNodeAspects_AddExpression_StringEqual_op, KnownNodeAspects_AddExpression_TestTypeOf_op,
    KnownNodeAspects_AddExpression_TestUndetectable_op, KnownNodeAspects_AddExpression_ThrowReferenceErrorIfTdzHole_op,
    KnownNodeAspects_AddExpression_ToBooleanLogicalNot_op, KnownNodeAspects_AddExpression_ToBoolean_op,
    KnownNodeAspects_AddExpression_UnsafeNumberOrOddballToFloat64_op, KnownNodeAspects_AddExpression_fdc0_op,
};
use crate::src::maglev::maglev_node_type::{NodeType, node_type};
use crate::src::numbers::conversions::{FastD2I, IsInt32Double};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::Object_Conversion;
use crate::src::objects::smi::Smi;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    SmallZoneVector_InlinedAllocation_ptr_2, ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq,
    ZoneAbslFlatHashSet_Phi_ptr_Hash_Eq, ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq,
    ZoneMap_ValueNode_ptr_BoundsCheckInfo, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_DeoptFrame_ptr_pair_Register_i32;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Eq, HashEq_Hash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5, raw_hash_set_4141,
    raw_hash_set_4141_const_iterator, raw_hash_set_4215, raw_hash_set_687d, raw_hash_set_687d_const_iterator,
    raw_hash_set_7646, raw_hash_set_80a2,
};

// Recomputes the use hints for all Phi nodes in the graph. This is
// necessary after inlining, as the original use hints may be out of date.
// For example, a Phi node in the caller's graph might now be used by a node
// from the inlined function, and this new use needs to be recorded.
//
// This processor first clears all existing use hints on all Phi nodes. Then,
// it iterates through all nodes in the graph and re-calculates the use hints
// for any Phi nodes that are used as inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecomputePhiUseHintsProcessor {
    pub live_loop_phis_: ZoneAbslFlatHashSet_Phi_ptr_Hash_Eq,
}

impl rt::Destroy for RecomputePhiUseHintsProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecomputePhiUseHintsProcessor) { RecomputePhiUseHintsProcessor::dtor(this) }
}

impl RecomputePhiUseHintsProcessor {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { live_loop_phis_: ZoneAbslFlatHashSet_Phi_ptr_Hash_Eq::new(&raw mut (*p1).live_loop_phis_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashSet_Phi_ptr_Hash_Eq::internal_dtor_4916d(&raw mut (*this).live_loop_phis_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ZoneAbslFlatHashSet_Phi_ptr_Hash_Eq::internal_ctor_Zone_ptr_usize_173c8(
            &raw mut (*this).live_loop_phis_,
            zone,
            0,
        );
    }

    #[inline]
    pub unsafe fn PostProcessGraph(this: *mut Self, graph: *mut Graph) {
        // Record kNonTruncated for Phis referenced by deopt frames, walking the
        // graph's deduplicated top-frame sets instead of every node's frame. This
        // uses the non-const ForEachInput, which also unwraps the frames and moves
        // their deopt uses onto the unwrapped nodes, which UnwrapDeoptFrames relies
        // on. Relies on every live top frame being registered there (the loop
        // peeler registers its cloned frames).
        let mut record_deopt_use = RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda { _empty: 0 };
        let range_1 = Graph::eager_deopt_top_frames(graph);
        let mut begin_1 = raw_hash_set_4141::begin_const::<*mut DeoptFrame>(&raw const (*range_1).base.base);
        let end_1 = raw_hash_set_4141::end_const::<*mut DeoptFrame>(&raw const (*range_1).base.base);
        while container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5::<
            FlatHashSetPolicy<*mut DeoptFrame>,
            HashEq_Hash<*mut DeoptFrame>,
            HashEq_Eq<*mut DeoptFrame>,
            *mut DeoptFrame,
            *mut DeoptFrame,
        >(&raw const begin_1, &raw const end_1)
        {
            {
                let top_frame =
                    *raw_hash_set_4141_const_iterator::container_internal_op_deref_const_c9eb9(&raw const begin_1);
                rt::local!(info, EagerDeoptInfo);
                EagerDeoptInfo::ctor(info, Graph::zone(graph), top_frame, FeedbackSource::new());
                EagerDeoptInfo::ForEachInput_Lambda_ref(info, &raw mut record_deopt_use);
            }
            raw_hash_set_4141_const_iterator::op_inc(&raw mut begin_1);
        }
        let range_2 = Graph::lazy_deopt_top_frames(graph);
        let mut begin_2 = raw_hash_set_687d::begin_const::<map_slot_type_DeoptFrame_ptr_pair_Register_i32>(
            &raw const (*range_2).base.base.base,
        );
        let end_2 = raw_hash_set_687d::end_const::<map_slot_type_DeoptFrame_ptr_pair_Register_i32>(
            &raw const (*range_2).base.base.base,
        );
        while container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5::<
            FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32,
            HashEq_Hash<*mut DeoptFrame>,
            HashEq_Eq<*mut DeoptFrame>,
            pair_DeoptFrame_ptr_pair_Register_i32,
            map_slot_type_DeoptFrame_ptr_pair_Register_i32,
        >(&raw const begin_2, &raw const end_2)
        {
            {
                let mut parts =
                    *raw_hash_set_687d_const_iterator::container_internal_op_deref_const_8bf47(&raw const begin_2);
                let top_frame = __Cr_get_T_610_76855::<*mut DeoptFrame, pair<Register, i32>>(&raw mut parts);
                let result_location = __Cr_get_T_610_04e97::<*mut DeoptFrame, pair<Register, i32>>(&raw mut parts);
                rt::local!(info, LazyDeoptInfo);
                LazyDeoptInfo::ctor(
                    info,
                    Graph::zone(graph),
                    *top_frame,
                    (*result_location).first,
                    (*result_location).second,
                    FeedbackSource::new(),
                );
                LazyDeoptInfo::ForEachInput_Lambda_ref(info, &raw mut record_deopt_use);
            }
            raw_hash_set_687d_const_iterator::op_inc(&raw mut begin_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda {
    pub _empty: u8,
}

impl RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, input: *mut ValueNode) {
        let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input).base.base);
        if phi.is_null() {
            return;
        }
        Phi::RecordUseReprHint(phi, EnumSet::<u8, i8> { bits_: -128, _of: std::marker::PhantomData }, false);
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_e02d(
                        op_shl_i8_array_ref::<StdoutStream, 13>(
                            op_shl_StdoutStream_PrintNodeLabel_0(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 17>(
                                        t_1.live(),
                                        c"[phi use hints] ".as_ptr() as *const [i8; 17],
                                    ),
                                    c"updating deopt-frame use hints for ".as_ptr() as *const [i8; 36],
                                ),
                                &PrintNodeLabel::new(&raw const (*phi).base.base),
                            ),
                            c": use_reprs=".as_ptr() as *const [i8; 13],
                        ),
                        Phi::use_repr_hints(phi),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
}

impl RecomputePhiUseHintsProcessor {
    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        if !BasicBlock::has_phi(block) {
            return block_process_result::kContinue;
        }
        let phis = BasicBlock::phis(block);
        let is_loop_header = BasicBlock::is_loop(block);
        let mut it = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(phis);
        while !{
            let a_1 = ThreadedListBase_Phi_EmptyBase::end(phis);
            it.op_eq(a_1)
        } {
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() {
                {
                    rt::temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_e02d(
                            op_shl_i8_array_ref::<StdoutStream, 26>(
                                op_shl_StdoutStream_e02d(
                                    op_shl_i8_array_ref::<StdoutStream, 30>(
                                        op_shl_StdoutStream_PrintNodeLabel_0(
                                            op_shl_i8_array_ref::<StdoutStream, 24>(
                                                op_shl_i8_array_ref::<StdoutStream, 17>(
                                                    t_2.live(),
                                                    c"[phi use hints] ".as_ptr() as *const [i8; 17],
                                                ),
                                                c"cleaning use hints for ".as_ptr() as *const [i8; 24],
                                            ),
                                            &PrintNodeLabel::new(*ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(
                                                &raw mut it,
                                            )
                                                as *const NodeBase),
                                        ),
                                        c" previous values:  use_reprs=".as_ptr() as *const [i8; 30],
                                    ),
                                    Phi::use_repr_hints(*ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(
                                        &raw mut it,
                                    )),
                                ),
                                c" and same_loop_use_reprs=".as_ptr() as *const [i8; 26],
                            ),
                            Phi::same_loop_use_repr_hints(*ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(
                                &raw mut it,
                            )),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            Phi::ClearUseHints(ThreadedListBase_Phi_EmptyBase_Iterator_::op_arrow(&raw mut it));
            if is_loop_header {
                raw_hash_set_7646::container_internal_insert_Phi_ptr_0_Phi_ptr_ref_3121_ae537(
                    &raw mut (*this).live_loop_phis_.base.base,
                    ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut it),
                );
            }
            ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut it);
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_JumpLoop_ptr(
        this: *mut Self,
        node: *mut JumpLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let loop_header = UnconditionalControlNode::target(&raw const (*node).base.base.base.base);
        if !BasicBlock::has_phi(loop_header) {
            return process_result::kContinue;
        }
        let phis = BasicBlock::phis(loop_header);
        let mut it = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(phis);
        while !{
            let a_1 = ThreadedListBase_Phi_EmptyBase::end(phis);
            it.op_eq(a_1)
        } {
            let mut range_1 =
                NodeBase::inputs(ThreadedListBase_Phi_EmptyBase_Iterator_::op_arrow(&raw mut it) as *mut NodeBase);
            let mut begin_1 = transform_view::<NodeBase_inputs_Lambda_2206>::begin(&raw mut range_1);
            let end_1 = transform_view::<NodeBase_inputs_Lambda_2206>::end(&raw mut range_1);
            while !op_eq::<NodeBase_inputs_Lambda_2206>(begin_1, end_1) {
                'next: {
                    let input = begin_1.ranges_op_deref_const_27c54();
                    if input.node().is_null() {
                        break 'next;
                    }
                    let input_phi =
                        NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input.node()).base.base);
                    if !input_phi.is_null() {
                        Phi::RecordUseReprHint(
                            input_phi,
                            Phi::use_repr_hints(*ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut it)),
                            false,
                        );
                        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() {
                            {
                                rt::temp!(t_2, StdoutStream);
                                StdoutStream::ctor(t_2.p());
                                ostream::__Cr_op_shl_fn_54236(
                                    op_shl_StdoutStream_e02d(
                                        op_shl_i8_array_ref::<StdoutStream, 26>(
                                            op_shl_StdoutStream_e02d(
                                                op_shl_i8_array_ref::<StdoutStream, 13>(
                                                    op_shl_StdoutStream_PrintNodeLabel_0(
                                                        op_shl_i8_array_ref::<StdoutStream, 24>(
                                                            op_shl_i8_array_ref::<StdoutStream, 17>(
                                                                t_2.live(),
                                                                c"[phi use hints] ".as_ptr() as *const [i8; 17],
                                                            ),
                                                            c"updating use hints for ".as_ptr() as *const [i8; 24],
                                                        ),
                                                        &PrintNodeLabel::new(&raw const (*input_phi).base.base),
                                                    ),
                                                    c": use_reprs=".as_ptr() as *const [i8; 13],
                                                ),
                                                Phi::use_repr_hints(input_phi),
                                            ),
                                            c" and same_loop_use_reprs=".as_ptr() as *const [i8; 26],
                                        ),
                                        Phi::same_loop_use_repr_hints(input_phi),
                                    ) as *mut ostream,
                                    Some(endl_i8_char_traits_i8),
                                );
                            }
                        }
                    }
                }
                transform_view___iterator::<NodeBase_inputs_Lambda_2206>::op_inc(&raw mut begin_1);
            }
            raw_hash_set_7646::erase_Phi_ptr(
                &raw mut (*this).live_loop_phis_.base.base,
                ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut it),
            );
            ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut it);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSmi_ptr(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeType_ptr(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NodeBase_ptr(
        this: *mut Self,
        node: *mut NodeBase,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let value_node = NodeBase::TryCast_ValueNode(node);
        if !value_node.is_null() {
            if ValueNode::use_count(value_node) == 0
                && !NodeBase::properties(&raw const (*value_node).base.base).is_required_when_unused()
            {
                return process_result::kContinue;
            }
        }
        let mut range_1 = NodeBase::inputs(node);
        let mut begin_1 = transform_view::<NodeBase_inputs_Lambda_2206>::begin(&raw mut range_1);
        let end_1 = transform_view::<NodeBase_inputs_Lambda_2206>::end(&raw mut range_1);
        while !op_eq::<NodeBase_inputs_Lambda_2206>(begin_1, end_1) {
            'next: {
                let input = begin_1.ranges_op_deref_const_27c54();
                if input.node().is_null() {
                    break 'next;
                }
                let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input.node()).base.base);
                if !phi.is_null() {
                    let mut use_repr = use_representation::kTagged;
                    if NodeBase::is_conversion(node) {
                        use_repr = Self::UseRepresentationFromValue(
                            this,
                            ValueNode::value_representation(NodeBase::Cast::<ValueNode>(node)),
                        );
                    } else if NodeBase::Is::<{ NodeBase::opcode_of_ReturnedValue }>(node) {
                        use_repr = Self::UseRepresentationFromValue(
                            this,
                            ValueNode::value_representation(phi as *const ValueNode),
                        );
                    } else if IsTruncatingToInt32(NodeBase::opcode(node)) {
                        use_repr = use_representation::kTruncatedInt32;
                    } else if NodeBase::Is::<{ NodeBase::opcode_of_NumberToString }>(node) {
                        use_repr = use_representation::kTaggedForNumberToString;
                    } else if NodeBase::Is::<{ NodeBase::opcode_of_ae48 }>(node)
                        || NodeBase::Is::<{ NodeBase::opcode_of_c34b }>(node)
                        || NodeBase::Is::<{ NodeBase::opcode_of_ba20 }>(node)
                    {
                        // These consume their input tagged, so is_conversion() is false and
                        // the use would otherwise default to kTagged, pinning the phi boxed.
                        // The two unboxers are how a holey-double element store consumes its
                        // value, so a phi feeding such a store can untag to HoleyFloat64 and
                        // be stored raw instead of being boxed into a HeapNumber.
                        use_repr = use_representation::kHoleyFloat64;
                    }
                    Phi::RecordUseReprHint(
                        phi,
                        EnumSet::<u8, i8>::new_initializer_list_UseRepresentation(initializer_list::<u8> {
                            __begin_: &[use_repr] as *const [UseRepresentation; 1] as *const UseRepresentation,
                            __size_: 1,
                        }),
                        raw_hash_set_7646::container_internal_contains_T_const_3528_f9af7(
                            &raw const (*this).live_loop_phis_.base.base,
                            &raw const phi,
                        ),
                    );
                    if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() {
                        {
                            rt::temp!(t_1, StdoutStream);
                            StdoutStream::ctor(t_1.p());
                            ostream::__Cr_op_shl_fn_54236(
                                op_shl_StdoutStream_PrintNode_0(
                                    op_shl_i8_array_ref::<StdoutStream, 23>(
                                        op_shl_StdoutStream_e02d(
                                            op_shl_i8_array_ref::<StdoutStream, 26>(
                                                op_shl_StdoutStream_e02d(
                                                    op_shl_i8_array_ref::<StdoutStream, 13>(
                                                        op_shl_StdoutStream_PrintNodeLabel_0(
                                                            op_shl_i8_array_ref::<StdoutStream, 24>(
                                                                op_shl_i8_array_ref::<StdoutStream, 17>(
                                                                    t_1.live(),
                                                                    c"[phi use hints] ".as_ptr() as *const [i8; 17],
                                                                ),
                                                                c"updating use hints for ".as_ptr() as *const [i8; 24],
                                                            ),
                                                            &PrintNodeLabel::new(&raw const (*phi).base.base),
                                                        ),
                                                        c": use_reprs=".as_ptr() as *const [i8; 13],
                                                    ),
                                                    Phi::use_repr_hints(phi),
                                                ),
                                                c" and same_loop_use_reprs=".as_ptr() as *const [i8; 26],
                                            ),
                                            Phi::same_loop_use_repr_hints(phi),
                                        ),
                                        c" after visiting input ".as_ptr() as *const [i8; 23],
                                    ),
                                    &PrintNode::new(node, false, false),
                                ) as *mut ostream,
                                Some(endl_i8_char_traits_i8),
                            );
                        }
                    }
                }
            }
            transform_view___iterator::<NodeBase_inputs_Lambda_2206>::op_inc(&raw mut begin_1);
        }
        // Deopt-frame uses are recorded in PostProcessGraph.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn UseRepresentationFromValue(this: *mut Self, repr: ValueRepresentation) -> UseRepresentation {
        match repr {
            value_representation::kInt32 => use_representation::kInt32,
            value_representation::kUint32 => use_representation::kUint32,
            value_representation::kFloat64 => use_representation::kFloat64,
            value_representation::kHoleyFloat64 => use_representation::kHoleyFloat64,
            _ => use_representation::kTagged,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyUseMarkingProcessor {
    pub stores_to_allocations_: __Cr_vector_Node_ptr_0d15a,
    pub drop_uses_stack_: SmallVector_ValueNode_ptr_8,
    pub run_maglev_escape_analysis_: bool,
}

impl rt::Destroy for AnyUseMarkingProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnyUseMarkingProcessor) { AnyUseMarkingProcessor::dtor(this) }
}

impl AnyUseMarkingProcessor {
    #[inline]
    pub unsafe fn ctor_AnyUseMarkingProcessor_ref(this: *mut Self, p1: *mut Self) {
        (*this).stores_to_allocations_ =
            __Cr_vector_Node_ptr_0d15a::__Cr_new_T_8c437(&raw mut (*p1).stores_to_allocations_);
        SmallVector_ValueNode_ptr_8::base_ctor_T_7725f::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).drop_uses_stack_,
            &raw mut (*p1).drop_uses_stack_,
        );
        (*this).run_maglev_escape_analysis_ = (*p1).run_maglev_escape_analysis_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_ValueNode_ptr_8::base_dtor_3888b(&raw mut (*this).drop_uses_stack_);
        __Cr_vector_Node_ptr_0d15a::__Cr_dtor_6810b(&raw mut (*this).stores_to_allocations_);
    }

    // TODO(victorgomes): extract the escape analysis to a separate processor.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, run_maglev_escape_analysis: bool) {
        (*this).stores_to_allocations_ = __Cr_vector_Node_ptr_0d15a::new();
        SmallVector_ValueNode_ptr_8::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).drop_uses_stack_);
        (*this).run_maglev_escape_analysis_ = run_maglev_escape_analysis;
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_250_58925<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_250_6f029<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if !ValueNode::is_used(node as *const ValueNode) {
            if !ValueNode::unused_inputs_were_visited(node as *const ValueNode) {
                Self::DropInputUses_ValueNode_ptr(this, node as *mut ValueNode);
            }
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_250_d10d1<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if NodeBase::Is::<{ NodeBase::opcode_of_InlinedAllocation }>(
            &raw const (*NodeBase::input(node as *mut NodeBase, 0).node()).base.base,
        ) {
            __Cr_vector_Node_ptr_0d15a::__Cr_push_back_T_780bf(
                &raw mut (*this).stores_to_allocations_,
                node as *mut Node,
            );
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InitialValue(
        this: *mut Self,
        node: *mut InitialValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if !ValueNode::is_used(node as *const ValueNode) {
            if !ValueNode::unused_inputs_were_visited(node as *const ValueNode) {
                Self::DropInputUses_ValueNode_ptr(this, node as *mut ValueNode);
            }
            InitialValue::mark_unused(node);
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        process_result::kRemove
    }

    #[inline]
    pub unsafe fn PostProcessGraph(this: *mut Self, graph: *mut Graph) {
        if (*this).run_maglev_escape_analysis_ {
            Self::RunEscapeAnalysis(this, graph);
            Self::DropUseOfValueInStoresToCapturedAllocations(this);
        }
    }

    #[inline]
    pub unsafe fn EscapeAllocation(
        this: *mut Self,
        graph: *mut Graph,
        alloc_: *mut InlinedAllocation,
        deps: *mut SmallZoneVector_InlinedAllocation_ptr_2,
    ) {
        if InlinedAllocation::HasBeenAnalysed(alloc_) && InlinedAllocation::HasEscaped(alloc_) {
            return;
        }
        InlinedAllocation::SetEscaped(alloc_);
        for dep in rt::values(
            SmallVector_5b23::begin(deps as *mut SmallVector_5b23),
            SmallVector_5b23::end(deps as *mut SmallVector_5b23),
        ) {
            Self::EscapeAllocation(
                this,
                graph,
                dep,
                &raw mut (*__map_iterator::<__tree_iterator_3dda>::__Cr_op_arrow_const_f7497(&map_f593::find(
                    Graph::allocations_escape_map(graph) as *mut map_f593,
                    &raw const dep,
                )))
                .second,
            );
        }
    }

    #[inline]
    pub unsafe fn RunEscapeAnalysis(this: *mut Self, graph: *mut Graph) {
        let range_1 = Graph::allocations_escape_map(graph);
        let mut begin_1 = map_f593::begin(range_1 as *mut map_f593);
        let end_1 = map_f593::end(range_1 as *mut map_f593);
        while __Cr_op_ne_T_T_c0603::<*mut InlinedAllocation, SmallZoneVector_InlinedAllocation_ptr_2, __tree_node_4a0d>(
            begin_1, end_1,
        ) {
            'next: {
                let it = __map_iterator::<__tree_iterator_3dda>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
                let alloc_ = (*it).first;
                if InlinedAllocation::HasBeenAnalysed(alloc_) {
                    break 'next;
                }
                // Check if all its uses are non escaping.
                if InlinedAllocation::HasEscapingUses(alloc_) {
                    // Escape this allocation and all its dependencies.
                    Self::EscapeAllocation(this, graph, alloc_, &raw mut (*it).second);
                } else {
                    // Try to capture the allocation. This can still change if a escaped
                    // allocation has this value as one of its dependencies.
                    InlinedAllocation::SetElided(alloc_);
                }
            }
            __map_iterator::<__tree_iterator_3dda>::op_inc(&raw mut begin_1);
        }
        // Check that we've reached a fixpoint.
    }

    #[inline]
    pub unsafe fn DropUseOfValueInStoresToCapturedAllocations(this: *mut Self) {
        for node in rt::values(
            __Cr_vector_Node_ptr_0d15a::begin(&raw mut (*this).stores_to_allocations_).__i_,
            __Cr_vector_Node_ptr_0d15a::end(&raw mut (*this).stores_to_allocations_).__i_,
        ) {
            let alloc_ = NodeBase::Cast::<InlinedAllocation>(
                &raw mut (*NodeBase::input(node as *mut NodeBase, 0).node()).base.base,
            );
            // Since we don't analyze if allocations will escape until a fixpoint,
            // this could drop an use of an allocation and turn it non-escaping.
            if InlinedAllocation::HasBeenAnalysed(alloc_) && InlinedAllocation::HasBeenElided(alloc_) {
                // Skip first input.
                let mut i: i32 = 1;
                while i < NodeBase::input_count(node as *const NodeBase) {
                    Self::DropInputUses(this, NodeBase::input(node as *mut NodeBase, i));
                    i = i.wrapping_add(1);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RemoveUseAndPushIfUnused(this: *mut Self, input: Input) {
        let input_node = input.node();
        if NodeBase::properties(&raw const (*input_node).base.base).is_required_when_unused()
            && !NodeBase::Is::<{ NodeBase::opcode_of_ArgumentsElements }>(&raw const (*input_node).base.base)
        {
            return;
        }
        ValueNode::remove_use(input_node);
        if !ValueNode::is_used(input_node) && !ValueNode::unused_inputs_were_visited(input_node) {
            ValueNode::mark_unused_inputs_visited(input_node);
            SmallVector_ValueNode_ptr_8::push_back(&raw mut (*this).drop_uses_stack_, input_node);
        }
    }

    #[inline]
    pub unsafe fn DrainDropUsesStack(this: *mut Self) {
        while !SmallVector_ValueNode_ptr_8::empty(&raw const (*this).drop_uses_stack_) {
            let current = *SmallVector_ValueNode_ptr_8::back(&raw mut (*this).drop_uses_stack_);
            SmallVector_ValueNode_ptr_8::base_pop_back_usize_7af63(&raw mut (*this).drop_uses_stack_, 1);
            let mut range_1 = NodeBase::inputs(&raw mut (*current).base.base);
            let mut begin_1 = transform_view::<NodeBase_inputs_Lambda_2206>::begin(&raw mut range_1);
            let end_1 = transform_view::<NodeBase_inputs_Lambda_2206>::end(&raw mut range_1);
            while !op_eq::<NodeBase_inputs_Lambda_2206>(begin_1, end_1) {
                let input = begin_1.ranges_op_deref_const_27c54();
                Self::RemoveUseAndPushIfUnused(this, input);
                transform_view___iterator::<NodeBase_inputs_Lambda_2206>::op_inc(&raw mut begin_1);
            }
        }
    }

    #[inline]
    pub unsafe fn DropInputUses(this: *mut Self, input: Input) {
        Self::RemoveUseAndPushIfUnused(this, input);
        Self::DrainDropUsesStack(this);
    }

    #[inline]
    pub unsafe fn DropInputUses_ValueNode_ptr(this: *mut Self, node: *mut ValueNode) {
        SmallVector_ValueNode_ptr_8::push_back(&raw mut (*this).drop_uses_stack_, node);
        ValueNode::mark_unused_inputs_visited(node);
        Self::DrainDropUsesStack(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadNodeSweepingProcessor {
    pub labeller_: *mut MaglevGraphLabeller,
}

impl DeadNodeSweepingProcessor {
    #[inline]
    pub unsafe fn new() -> Self { Self { labeller_: std::ptr::null_mut::<MaglevGraphLabeller>() } }

    #[inline]
    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) {
        if Graph::has_graph_labeller(graph) {
            (*this).labeller_ = Graph::graph_labeller(graph);
        }
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut AllocationBlock, state: *const ProcessingState) -> ProcessResult {
        // Note: this need to be done before ValueLocationConstraintProcessor, since
        // it access the allocation offsets.
        let mut size: i32 = 0;
        let range_1 = AllocationBlock::allocation_list(node);
        let mut begin_1 = ThreadedListBase_InlinedAllocation_EmptyBase::base_begin_1acd5(range_1);
        let end_1 = ThreadedListBase_InlinedAllocation_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let alloc_ = *ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            if !InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasEscaped(alloc_) {
                InlinedAllocation::set_offset(alloc_, size);
                size = size.wrapping_add(InlinedAllocation::size(alloc_) as i32);
            }
            ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_::base_op_inc_17788(&raw mut begin_1);
        }
        // ... and update its size.
        AllocationBlock::set_size(node, size);
        // If size is zero, then none of the inlined allocations have escaped, we
        // can remove the allocation block.
        if size == 0 {
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InlinedAllocation_ptr(
        this: *mut Self,
        node: *mut InlinedAllocation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // Remove inlined allocation that became non-escaping.
        if InlinedAllocation::HasBeenAnalysed(node) && InlinedAllocation::HasBeenElided(node) {
            if (*v8_flags.p()).trace_maglev_escape_analysis.to_bool() {
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), c"* Removing allocation node ".as_ptr()),
                        &PrintNodeLabel::new(&raw const (*node).base.base.base.base.base.base),
                    ),
                    Some(endl_i8_char_traits_i8),
                );
            }
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_436_b9635<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if Self::maglev_IsSweepableDeadNode_T_453_ff69d::<NodeT>(node) {
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_436_4b619<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if Self::maglev_IsSweepableDeadNode_T_453_9fe17::<NodeT>(node) {
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_436_0c29f<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if (*v8_flags.p()).trace_maglev_escape_analysis.to_bool()
            && Self::maglev_IsSweepableDeadNode_T_453_2d88f::<NodeT>(node)
        {
            let object = NodeBase::Cast::<InlinedAllocation>(
                &raw mut (*NodeBase::input(node as *mut NodeBase, 0).node()).base.base,
            );
            ostream::__Cr_op_shl_fn_54236(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_PrintNodeLabel_ref(
                            op_shl_char_traits_i8_i8_ptr(cout.p(), c"* Removing store node ".as_ptr()),
                            &PrintNodeLabel::new(node as *const NodeBase),
                        ),
                        c" to allocation ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*object).base.base.base.base.base.base),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
        if Self::maglev_IsSweepableDeadNode_T_453_2d88f::<NodeT>(node) {
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_IsSweepableDeadNode_T_453_ff69d<NodeT: Copy>(node: *mut NodeT) -> bool {
        if maglev_IsDead_T_12105_3b5fd::<NodeT>(node) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn maglev_IsSweepableDeadNode_T_453_9fe17<NodeT: Copy>(node: *mut NodeT) -> bool {
        if maglev_IsDead_T_12105_365db::<NodeT>(node) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn maglev_IsSweepableDeadNode_T_453_2d88f<NodeT: Copy>(node: *mut NodeT) -> bool {
        if maglev_IsDead_T_12105_3b5fd::<NodeT>(node) {
            return true;
        }
        let object = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (*NodeBase::input(node as *mut NodeBase, 0).node()).base.base,
        );
        if !object.is_null() {
            if !InlinedAllocation::HasBeenAnalysed(object) {
                return false;
            }
            if !InlinedAllocation::HasEscaped(object) {
                return true;
            }
        }
        false
    }
}

// Tracks which exception handlers are reachable by collecting catch blocks
// from throwing nodes. Unreachable exception handlers (and their successors)
// are aborted and marked dead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReachableExceptionHandlerTracker {
    pub graph_: *mut Graph,
    pub reachable_exception_handlers_: ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq,
}

impl rt::Destroy for ReachableExceptionHandlerTracker {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReachableExceptionHandlerTracker) { ReachableExceptionHandlerTracker::dtor(this) }
}

impl ReachableExceptionHandlerTracker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq::internal_dtor_62a40(&raw mut (*this).reachable_exception_handlers_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph) {
        (*this).graph_ = graph;
        ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq::internal_ctor_Zone_ptr_usize_24cb3(
            &raw mut (*this).reachable_exception_handlers_,
            Graph::zone(graph),
            0,
        );
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn MarkReachable(this: *mut Self, block: *mut BasicBlock) {
        raw_hash_set_4215::insert_BasicBlock_ptr_0(
            &raw mut (*this).reachable_exception_handlers_.base.base,
            &raw const block,
        );
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        // TODO(victorgomes): Support removing the unreachable blocks instead of
        // just skipping it.
        if BasicBlock::IsUnreachable(block) {
            return Self::AbortBlock(this, block);
        }
        if BasicBlock::is_exception_handler_block(block) {
            if !Self::IsReachable(this, block) {
                return Self::AbortBlock(this, block);
            }
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_506_2a9c1<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_506_185a1<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if ExceptionHandlerInfo::HasExceptionHandler(NodeBase::exception_handler_info(node as *mut NodeBase))
            && !ExceptionHandlerInfo::ShouldLazyDeopt(NodeBase::exception_handler_info(node as *mut NodeBase))
        {
            Self::MarkReachable(
                this,
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(node as *mut NodeBase)),
            );
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn AbortBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BasicBlock::OverwriteControlWithAbort(block, abort_reason::kUnreachable);
        BasicBlock::mark_dead(block);
        Graph::set_may_have_unreachable_blocks((*this).graph_, true);
        block_process_result::kSkip
    }

    #[inline]
    pub unsafe fn IsReachable(this: *const Self, block: *mut BasicBlock) -> bool {
        raw_hash_set_4215::container_internal_contains_T_const_3528_f9af7(
            &raw const (*this).reachable_exception_handlers_.base.base,
            &raw const block,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSubexpressionEliminationProcessor_f600 {
    pub kna_provider_: *mut RecomputeKnownNodeAspectsProcessor,
}

impl CommonSubexpressionEliminationProcessor_f600 {
    #[inline]
    pub unsafe fn new(kna_provider: *mut RecomputeKnownNodeAspectsProcessor) -> Self {
        Self { kna_provider_: kna_provider }
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_549_c27b1<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_549_bed2f<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_549_1bc85<
        NodeT: Copy,
        const N: usize,
        const M: u16,
        const K: u16,
    >(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::maglev_TryCSE_T_575_178d1::<NodeT, N, M, K>(this, node)
    }

    #[inline]
    pub unsafe fn Process_AssertInt32(
        this: *mut Self,
        node: *mut AssertInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_AssertInt32(this, node)
    }

    #[inline]
    pub unsafe fn Process_AssertPeeled(
        this: *mut Self,
        node: *mut AssertPeeled,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_AssertPeeled(this, node)
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_BigIntBinaryOperation(this, node)
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare(
        this: *mut Self,
        node: *mut BigIntCompare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_BigIntCompare(this, node)
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_549_3ade5<
        NodeT: Copy,
        const N: usize,
        const M: u16,
        const K: u16,
    >(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::maglev_TryCSE_T_575_1fbc3::<NodeT, N, M, K>(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckDetectableCallable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckDetectableCallable(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckDynamicValue(
        this: *mut Self,
        node: *mut CheckDynamicValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckDynamicValue(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64SameValue(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckFloat64SameValue(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckInstanceType(
        this: *mut Self,
        node: *mut CheckInstanceType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckInstanceType(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckInt32Condition(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckJSDataViewBounds(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckJSDataViewBounds(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckJSReceiverOrNullOrUndefined(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckNumber(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckNumber(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckString(
        this: *mut Self,
        node: *mut CheckString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckString(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckStringOrOddball(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckStringOrStringWrapper(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol(
        this: *mut Self,
        node: *mut CheckSymbol,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckSymbol(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckValue(
        this: *mut Self,
        node: *mut CheckValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckValue(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsInt32(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckValueEqualsInt32(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckValueEqualsString(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckedInternalizedString(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckedNumberOrOddballToFloat64(this, node)
    }

    #[inline]
    pub unsafe fn Process_18c8(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_67e9(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_CheckedObjectToIndex(this, node)
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_549_f1257<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::maglev_TryCSE_T_575_ea72b::<NodeT, N, M>(this, node)
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_549_eb11f<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::maglev_TryCSE_T_575_b588f::<NodeT, N, M>(this, node)
    }

    #[inline]
    pub unsafe fn Process_Float64Compare(
        this: *mut Self,
        node: *mut Float64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_Float64Compare(this, node)
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_Float64Ieee754Binary(this, node)
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_Float64Ieee754Unary(this, node)
    }

    #[inline]
    pub unsafe fn Process_Float64Round(
        this: *mut Self,
        node: *mut Float64Round,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_Float64Round(this, node)
    }

    #[inline]
    pub unsafe fn Process_Float64ToBoolean(
        this: *mut Self,
        node: *mut Float64ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_Float64ToBoolean(this, node)
    }

    #[inline]
    pub unsafe fn Process_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_Float64ToSilencedFloat64(this, node)
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged(
        this: *mut Self,
        node: *mut Float64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_Float64ToTagged(this, node)
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_HoleyFloat64ToTagged(this, node)
    }

    #[inline]
    pub unsafe fn Process_Int32Compare(
        this: *mut Self,
        node: *mut Int32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_Int32Compare(this, node)
    }

    #[inline]
    pub unsafe fn Process_Int32ToBoolean(
        this: *mut Self,
        node: *mut Int32ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_Int32ToBoolean(this, node)
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber(
        this: *mut Self,
        node: *mut Int32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_Int32ToNumber(this, node)
    }

    #[inline]
    pub unsafe fn Process_IntPtrToBoolean(
        this: *mut Self,
        node: *mut IntPtrToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_IntPtrToBoolean(this, node)
    }

    #[inline]
    pub unsafe fn Process_NewConsString(
        this: *mut Self,
        node: *mut NewConsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_NewConsString(this, node)
    }

    #[inline]
    pub unsafe fn Process_StringEqual(
        this: *mut Self,
        node: *mut StringEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_StringEqual(this, node)
    }

    #[inline]
    pub unsafe fn Process_TestTypeOf(
        this: *mut Self,
        node: *mut TestTypeOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_TestTypeOf(this, node)
    }

    #[inline]
    pub unsafe fn Process_TestUndetectable(
        this: *mut Self,
        node: *mut TestUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_TestUndetectable(this, node)
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_ThrowReferenceErrorIfTdzHole(this, node)
    }

    #[inline]
    pub unsafe fn Process_ToBoolean(
        this: *mut Self,
        node: *mut ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_ToBoolean(this, node)
    }

    #[inline]
    pub unsafe fn Process_ToBooleanLogicalNot(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_ToBooleanLogicalNot(this, node)
    }

    #[inline]
    pub unsafe fn Process_cc8f(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_7d63(this, node)
    }

    #[inline]
    pub unsafe fn Process_8894(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_8785(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_UnsafeNumberOrOddballToFloat64(this, node)
    }

    #[inline]
    pub unsafe fn Process_a4a9(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A value node is CSE'd by overwriting it in place with an Identity to
        // its equivalent. The Identity stores the equivalent in input slot 0, so
        // a zero-input value cannot be eliminated here. Checks produce no value
        // and are just removed, so they stay eligible regardless of input count.
        // TODO(victorgomes): Support CSE of zero-input value nodes.
        Self::TryCSE_e766(this, node)
    }

    #[inline]
    pub unsafe fn known_node_aspects(this: *mut Self) -> *mut KnownNodeAspects {
        RecomputeKnownNodeAspectsProcessor::known_node_aspects((*this).kna_provider_)
    }

    #[inline]
    pub unsafe fn maglev_TryCSE_T_575_178d1<NodeT: Copy, const N: usize, const M: u16, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        let mut inputs = rt::room::<__Cr_array_b7f31<*mut ValueNode, N>>();
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, N>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, N>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode::<NodeT, N, K>(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_ref_tuple_ref_1370_bef5f::<NodeT, N, K>(
            &mut CommonSubexpressionEliminationProcessor_TryCSE_Lambda::<NodeT, __Cr_array_b7f31<*mut ValueNode, N>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            NodeBase::options(node as *const NodeBase),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<NodeT, M>(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_AssertInt32(this: *mut Self, node: *mut AssertInt32) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 2>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 2>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_AssertInt32(node, &raw mut inputs);
        let equivalent = apply_Lambda_981f(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertInt32_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut AssertInt32::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<AssertInt32, { KnownNodeAspects_AddExpression_AssertInt32_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_AssertPeeled(this: *mut Self, node: *mut AssertPeeled) -> ProcessResult {
        rt::local!(inputs, __Cr_array_92459<*mut ValueNode>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_92459::<*mut ValueNode>::begin(inputs).__i_,
            __Cr_array_92459::<*mut ValueNode>::end(inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_AssertPeeled(node, inputs);
        let equivalent = __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_b5124(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertPeeled_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs,
                _of: std::marker::PhantomData,
            },
            &mut AssertPeeled::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<AssertPeeled, { KnownNodeAspects_AddExpression_AssertPeeled_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_BigIntBinaryOperation(this: *mut Self, node: *mut BigIntBinaryOperation) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 2>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 2>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_BigIntBinaryOperation(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_3af76(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntBinaryOperation_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut BigIntBinaryOperation::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            BigIntBinaryOperation,
            { KnownNodeAspects_AddExpression_BigIntBinaryOperation_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_BigIntCompare(this: *mut Self, node: *mut BigIntCompare) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 2>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 2>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_BigIntCompare(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_c9032(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntCompare_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut BigIntCompare::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<BigIntCompare, { KnownNodeAspects_AddExpression_BigIntCompare_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_TryCSE_T_575_1fbc3<NodeT: Copy, const N: usize, const M: u16, const K: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        let mut inputs = rt::room::<__Cr_array_b7f31<*mut ValueNode, N>>();
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, N>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, N>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode::<NodeT, N, K>(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_ref_tuple_ref_1370_bef5f::<NodeT, N, K>(
            &mut CommonSubexpressionEliminationProcessor_TryCSE_Lambda::<NodeT, __Cr_array_b7f31<*mut ValueNode, N>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            NodeBase::options(node as *const NodeBase),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<NodeT, M>(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckDetectableCallable(this: *mut Self, node: *mut CheckDetectableCallable) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckDetectableCallable(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_745ec(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDetectableCallable_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckDetectableCallable::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            CheckDetectableCallable,
            { KnownNodeAspects_AddExpression_CheckDetectableCallable_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckDynamicValue(this: *mut Self, node: *mut CheckDynamicValue) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 2>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 2>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckDynamicValue(node, &raw mut inputs);
        let equivalent = apply_Lambda_tuple_DeoptimizeReason(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDynamicValue_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckDynamicValue::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<CheckDynamicValue, { KnownNodeAspects_AddExpression_CheckDynamicValue_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckFloat64SameValue(this: *mut Self, node: *mut CheckFloat64SameValue) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckFloat64SameValue(node, &raw mut inputs);
        let equivalent = apply_Lambda_355f(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckFloat64SameValue_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckFloat64SameValue::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            CheckFloat64SameValue,
            { KnownNodeAspects_AddExpression_CheckFloat64SameValue_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckInstanceType(this: *mut Self, node: *mut CheckInstanceType) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckInstanceType(node, &raw mut inputs);
        let equivalent = apply_Lambda_ed05(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInstanceType_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckInstanceType::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<CheckInstanceType, { KnownNodeAspects_AddExpression_CheckInstanceType_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckInt32Condition(this: *mut Self, node: *mut CheckInt32Condition) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 2>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 2>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckInt32Condition(node, &raw mut inputs);
        let equivalent = apply_Lambda_4985(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInt32Condition_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckInt32Condition::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<CheckInt32Condition, { KnownNodeAspects_AddExpression_CheckInt32Condition_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckJSDataViewBounds(this: *mut Self, node: *mut CheckJSDataViewBounds) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 2>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 2>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckJSDataViewBounds(node, &raw mut inputs);
        let equivalent = apply_Lambda_tuple_ExternalArrayType(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSDataViewBounds_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckJSDataViewBounds::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            CheckJSDataViewBounds,
            { KnownNodeAspects_AddExpression_CheckJSDataViewBounds_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
    ) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckJSReceiverOrNullOrUndefined(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_bf5db(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSReceiverOrNullOrUndefined_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckJSReceiverOrNullOrUndefined::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            CheckJSReceiverOrNullOrUndefined,
            { KnownNodeAspects_AddExpression_CheckJSReceiverOrNullOrUndefined_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckNumber(this: *mut Self, node: *mut CheckNumber) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckNumber(node, &raw mut inputs);
        let equivalent = apply_Lambda_tuple_Conversion(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNumber_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckNumber::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<CheckNumber, { KnownNodeAspects_AddExpression_CheckNumber_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckString(this: *mut Self, node: *mut CheckString) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckString(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_51356(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckString_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckString::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<CheckString, { KnownNodeAspects_AddExpression_CheckString_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckStringOrOddball(this: *mut Self, node: *mut CheckStringOrOddball) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckStringOrOddball(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_2a2a3(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrOddball_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckStringOrOddball::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            CheckStringOrOddball,
            { KnownNodeAspects_AddExpression_CheckStringOrOddball_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
    ) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckStringOrStringWrapper(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_5cba1(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrStringWrapper_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckStringOrStringWrapper::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            CheckStringOrStringWrapper,
            { KnownNodeAspects_AddExpression_CheckStringOrStringWrapper_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckSymbol(this: *mut Self, node: *mut CheckSymbol) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckSymbol(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_2a147(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckSymbol_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckSymbol::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<CheckSymbol, { KnownNodeAspects_AddExpression_CheckSymbol_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckValue(this: *mut Self, node: *mut CheckValue) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckValue(node, &raw mut inputs);
        let equivalent = apply_Lambda_469e(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValue_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckValue::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<CheckValue, { KnownNodeAspects_AddExpression_CheckValue_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckValueEqualsInt32(this: *mut Self, node: *mut CheckValueEqualsInt32) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckValueEqualsInt32(node, &raw mut inputs);
        let equivalent = apply_Lambda_436b(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsInt32_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckValueEqualsInt32::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            CheckValueEqualsInt32,
            { KnownNodeAspects_AddExpression_CheckValueEqualsInt32_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckValueEqualsString(this: *mut Self, node: *mut CheckValueEqualsString) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckValueEqualsString(node, &raw mut inputs);
        let equivalent = apply_Lambda_3c50(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsString_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckValueEqualsString::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            CheckValueEqualsString,
            { KnownNodeAspects_AddExpression_CheckValueEqualsString_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
    ) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckedInternalizedString(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_8e98a(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedInternalizedString_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckedInternalizedString::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            CheckedInternalizedString,
            { KnownNodeAspects_AddExpression_CheckedInternalizedString_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
    ) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckedNumberOrOddballToFloat64(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_8e39a(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberOrOddballToFloat64_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckedNumberOrOddballToFloat64::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            CheckedNumberOrOddballToFloat64,
            { KnownNodeAspects_AddExpression_CheckedNumberOrOddballToFloat64_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_67e9(this: *mut Self, node: *mut CheckedNumberOrOddballToHoleyFloat64) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_a6e5(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_9bbce(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_67e9_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckedNumberOrOddballToHoleyFloat64::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            CheckedNumberOrOddballToHoleyFloat64,
            { KnownNodeAspects_AddExpression_04e8_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_CheckedObjectToIndex(this: *mut Self, node: *mut CheckedObjectToIndex) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_CheckedObjectToIndex(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_ef75c(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedObjectToIndex_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut CheckedObjectToIndex::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            CheckedObjectToIndex,
            { KnownNodeAspects_AddExpression_CheckedObjectToIndex_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_TryCSE_T_575_ea72b<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        rt::local!(inputs, __Cr_array_92459<*mut ValueNode>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_92459::<*mut ValueNode>::begin(inputs).__i_,
            __Cr_array_92459::<*mut ValueNode>::end(inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_array_ValueNode_ptr_0_ref::<NodeT, M>(node, inputs);
        let equivalent = __Cr_apply_Lambda_ref_tuple_ref_1370_07213::<NodeT, M>(
            &mut CommonSubexpressionEliminationProcessor_TryCSE_Lambda::<NodeT, __Cr_array_92459<*mut ValueNode>> {
                this_: this,
                hash: &raw mut hash,
                inputs,
                _of: std::marker::PhantomData,
            },
            NodeBase::options(node as *const NodeBase),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<NodeT, N>(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_TryCSE_T_575_b588f<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 2>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 2>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        CanonicalizeCommutative(&raw mut inputs);
        let mut hash = HashNode::<NodeT, 2, M>(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_ref_tuple_ref_1370_bef5f::<NodeT, 2, M>(
            &mut CommonSubexpressionEliminationProcessor_TryCSE_Lambda::<NodeT, __Cr_array_b7f31<*mut ValueNode, 2>> {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            NodeBase::options(node as *const NodeBase),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<NodeT, N>(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_Float64Compare(this: *mut Self, node: *mut Float64Compare) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 2>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 2>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_Float64Compare(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_632e1(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Compare_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut Float64Compare::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<Float64Compare, { KnownNodeAspects_AddExpression_Float64Compare_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_Float64Ieee754Binary(this: *mut Self, node: *mut Float64Ieee754Binary) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 2>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 2>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_Float64Ieee754Binary(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_Ieee754Function_Lambda_ref_tuple_Ieee754Function_ref_1370_0ecb6(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Binary_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut Float64Ieee754Binary::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            Float64Ieee754Binary,
            { KnownNodeAspects_AddExpression_Float64Ieee754Binary_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_Float64Ieee754Unary(this: *mut Self, node: *mut Float64Ieee754Unary) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_Float64Ieee754Unary(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_Ieee754Function_Lambda_ref_tuple_Ieee754Function_ref_1370_7668c(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Unary_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut Float64Ieee754Unary::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<Float64Ieee754Unary, { KnownNodeAspects_AddExpression_Float64Ieee754Unary_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_Float64Round(this: *mut Self, node: *mut Float64Round) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_Float64Round(node, &raw mut inputs);
        let equivalent = apply_Lambda_tuple_Kind(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Round_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut Float64Round::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<Float64Round, { KnownNodeAspects_AddExpression_Float64Round_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_Float64ToBoolean(this: *mut Self, node: *mut Float64ToBoolean) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_Float64ToBoolean(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_19b96(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToBoolean_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut Float64ToBoolean::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<Float64ToBoolean, { KnownNodeAspects_AddExpression_Float64ToBoolean_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
    ) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_Float64ToSilencedFloat64(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_05512(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToSilencedFloat64_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            Float64ToSilencedFloat64::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            Float64ToSilencedFloat64,
            { KnownNodeAspects_AddExpression_Float64ToSilencedFloat64_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_Float64ToTagged(this: *mut Self, node: *mut Float64ToTagged) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_Float64ToTagged(node, &raw mut inputs);
        let equivalent = apply_Lambda_ac4d(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToTagged_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut Float64ToTagged::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<Float64ToTagged, { KnownNodeAspects_AddExpression_Float64ToTagged_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_HoleyFloat64ToTagged(this: *mut Self, node: *mut HoleyFloat64ToTagged) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_HoleyFloat64ToTagged(node, &raw mut inputs);
        let equivalent = apply_Lambda_ae1b(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_HoleyFloat64ToTagged_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut HoleyFloat64ToTagged::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            HoleyFloat64ToTagged,
            { KnownNodeAspects_AddExpression_HoleyFloat64ToTagged_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_Int32Compare(this: *mut Self, node: *mut Int32Compare) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 2>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 2>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_Int32Compare(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_9cec8(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Compare_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut Int32Compare::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<Int32Compare, { KnownNodeAspects_AddExpression_Int32Compare_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_Int32ToBoolean(this: *mut Self, node: *mut Int32ToBoolean) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_Int32ToBoolean(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_7b9ab(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToBoolean_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut Int32ToBoolean::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<Int32ToBoolean, { KnownNodeAspects_AddExpression_Int32ToBoolean_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_Int32ToNumber(this: *mut Self, node: *mut Int32ToNumber) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_Int32ToNumber(node, &raw mut inputs);
        let equivalent = apply_Lambda_4b08(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToNumber_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut Int32ToNumber::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<Int32ToNumber, { KnownNodeAspects_AddExpression_Int32ToNumber_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_IntPtrToBoolean(this: *mut Self, node: *mut IntPtrToBoolean) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_IntPtrToBoolean(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_afa7d(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_IntPtrToBoolean_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut IntPtrToBoolean::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<IntPtrToBoolean, { KnownNodeAspects_AddExpression_IntPtrToBoolean_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_NewConsString(this: *mut Self, node: *mut NewConsString) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 3>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 3>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 3>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode::<NewConsString, 3, { NodeBase::opcode_of_NewConsString }>(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e3245(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_NewConsString_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            NodeBase::options(node as *const NodeBase),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<NewConsString, { KnownNodeAspects_AddExpression_NewConsString_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_StringEqual(this: *mut Self, node: *mut StringEqual) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 2>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 2>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 2>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        CanonicalizeCommutative(&raw mut inputs);
        let mut hash = HashNode_StringEqual(node, &raw mut inputs);
        let equivalent = apply_Lambda_7d57(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_StringEqual_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut StringEqual::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<StringEqual, { KnownNodeAspects_AddExpression_StringEqual_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_TestTypeOf(this: *mut Self, node: *mut TestTypeOf) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_TestTypeOf(node, &raw mut inputs);
        let equivalent = apply_Lambda_tuple_LiteralFlag(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_TestTypeOf_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut TestTypeOf::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<TestTypeOf, { KnownNodeAspects_AddExpression_TestTypeOf_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_TestUndetectable(this: *mut Self, node: *mut TestUndetectable) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_TestUndetectable(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_49284(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_TestUndetectable_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut TestUndetectable::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<TestUndetectable, { KnownNodeAspects_AddExpression_TestUndetectable_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
    ) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_ThrowReferenceErrorIfTdzHole(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_NameRef_Lambda_ref_tuple_NameRef_ref_1370_91211(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowReferenceErrorIfTdzHole_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut ThrowReferenceErrorIfTdzHole::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            ThrowReferenceErrorIfTdzHole,
            { KnownNodeAspects_AddExpression_ThrowReferenceErrorIfTdzHole_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_ToBoolean(this: *mut Self, node: *mut ToBoolean) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_ToBoolean(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_9b9d4(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBoolean_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut ToBoolean::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<ToBoolean, { KnownNodeAspects_AddExpression_ToBoolean_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_ToBooleanLogicalNot(this: *mut Self, node: *mut ToBooleanLogicalNot) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_ToBooleanLogicalNot(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_fca5c(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBooleanLogicalNot_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut ToBooleanLogicalNot::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<ToBooleanLogicalNot, { KnownNodeAspects_AddExpression_ToBooleanLogicalNot_op }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_7d63(this: *mut Self, node: *mut TruncateCheckedNumberOrOddballToInt32) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_21b5(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_c425a(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_7d63_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut TruncateCheckedNumberOrOddballToInt32::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            TruncateCheckedNumberOrOddballToInt32,
            { KnownNodeAspects_AddExpression_7fb3_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_8785(this: *mut Self, node: *mut TruncateUnsafeNumberOrOddballToInt32) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_cfbf(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_3b9b9(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_8785_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut TruncateUnsafeNumberOrOddballToInt32::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            TruncateUnsafeNumberOrOddballToInt32,
            { KnownNodeAspects_AddExpression_39a3_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
    ) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_UnsafeNumberOrOddballToFloat64(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_762ce(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeNumberOrOddballToFloat64_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut UnsafeNumberOrOddballToFloat64::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            UnsafeNumberOrOddballToFloat64,
            { KnownNodeAspects_AddExpression_UnsafeNumberOrOddballToFloat64_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn TryCSE_e766(this: *mut Self, node: *mut UnsafeNumberOrOddballToHoleyFloat64) -> ProcessResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 1>);
        let mut i: i32 = 0;
        for input in rt::each(
            __Cr_array_b7f31::<*mut ValueNode, 1>::begin(&raw mut inputs).__i_,
            __Cr_array_b7f31::<*mut ValueNode, 1>::end(&raw mut inputs).__i_,
        ) {
            *input = ValueNode::UnwrapIdentities(NodeBase::input_node(node as *mut NodeBase, i));
            i = i.wrapping_add(1);
        }
        let mut hash = HashNode_c78b(node, &raw mut inputs);
        let equivalent = __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_b4aea(
            &mut CommonSubexpressionEliminationProcessor_f600_TryCSE_e766_Lambda {
                this_: this,
                hash: &raw mut hash,
                inputs: &raw mut inputs,
                _of: std::marker::PhantomData,
            },
            &mut UnsafeNumberOrOddballToHoleyFloat64::options(node),
        );
        if !equivalent.is_null() {
            // Value nodes forward their uses to the equivalent via an Identity;
            // checks have no result, so a plain removal suffices.
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, equivalent as *mut ValueNode);
            return process_result::kRemove;
        }
        KnownNodeAspects::AddExpression::<
            UnsafeNumberOrOddballToHoleyFloat64,
            { KnownNodeAspects_AddExpression_fdc0_op },
        >(Self::known_node_aspects(this), hash, node);
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSubexpressionEliminationProcessor_TryCSE_Lambda<NodeT, T> {
    pub this_: *mut CommonSubexpressionEliminationProcessor_f600,
    pub hash: *mut u32,
    pub inputs: *mut T,
    pub _of: std::marker::PhantomData<NodeT>,
}

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_NewConsString_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<NewConsString, __Cr_array_b7f31<*mut ValueNode, 3>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Binary_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Ieee754Binary, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Divide_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32Divide, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntCompare_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<BigIntCompare, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Divide_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Divide, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_TaggedNotEqual_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<TaggedNotEqual, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseAnd_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32BitwiseAnd, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32SubtractWithOverflow_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        Int32SubtractWithOverflow,
        __Cr_array_b7f31<*mut ValueNode, 2>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Subtract_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32Subtract, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Exponentiate_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Exponentiate, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSDataViewBounds_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckJSDataViewBounds, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32DivideWithOverflow_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32DivideWithOverflow, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_StringEqual_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<StringEqual, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_TaggedEqual_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<TaggedEqual, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Compare_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Compare, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInt32Condition_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckInt32Condition, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Max_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Max, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32MultiplyOverflownBits_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        Int32MultiplyOverflownBits,
        __Cr_array_b7f31<*mut ValueNode, 2>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Compare_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32Compare, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ConsStringMap_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<ConsStringMap, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Multiply_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32Multiply, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ShiftLeft_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32ShiftLeft, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckTypedArrayBounds_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckTypedArrayBounds, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowIfNotSuperConstructor_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        ThrowIfNotSuperConstructor,
        __Cr_array_b7f31<*mut ValueNode, 2>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ShiftRightLogical_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32ShiftRightLogical, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32AddWithOverflow_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32AddWithOverflow, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ShiftRight_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32ShiftRight, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Min_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Min, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_StringConcat_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<StringConcat, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntBinaryOperation_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<BigIntBinaryOperation, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseXor_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32BitwiseXor, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseOr_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32BitwiseOr, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Multiply_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Multiply, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Subtract_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Subtract, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDynamicValue_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckDynamicValue, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64SpeculateSafeAdd_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64SpeculateSafeAdd, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32MultiplyWithOverflow_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        Int32MultiplyWithOverflow,
        __Cr_array_b7f31<*mut ValueNode, 2>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64SameValue_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64SameValue, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ModulusWithOverflow_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        Int32ModulusWithOverflow,
        __Cr_array_b7f31<*mut ValueNode, 2>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<AssertInt32, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckConstructResult_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckConstructResult, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Add_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32Add, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Add_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Add, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Modulus_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Modulus, __Cr_array_b7f31<*mut ValueNode, 2>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeInt32ToUint32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<UnsafeInt32ToUint32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedFloat64ToUint32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedFloat64ToUint32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiDecrement_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedSmiDecrement, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_1d5b_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        TruncateCheckedNumberAsSafeIntToInt32,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToString_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64ToString, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckUint32IsSmi_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckUint32IsSmi, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_SmiToString_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<SmiToString, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagUint32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedSmiTagUint32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedHoleyFloat64ToFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckedHoleyFloat64ToFloat64,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_TurbofanStaticAssert_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<TurbofanStaticAssert, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValue_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckValue, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrOddball_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckStringOrOddball, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDetectableCallable_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckDetectableCallable, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToUint8Clamped_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64ToUint8Clamped, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_TruncateFloat64AsSafeIntToInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        TruncateFloat64AsSafeIntToInt32,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToUint8Clamped_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32ToUint8Clamped, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowReferenceErrorIfTdzHole_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        ThrowReferenceErrorIfTdzHole,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeUint32ToFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<ChangeUint32ToFloat64, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_HoleyFloat64ToTagged_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<HoleyFloat64ToTagged, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_6ab9_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        TruncateUnsafeNumberAsSafeIntToInt32,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedSmiTagInt32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeInt32ToFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<ChangeInt32ToFloat64, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Increment_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32Increment, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseNot_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32BitwiseNot, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeInt32ToHoleyFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        ChangeInt32ToHoleyFloat64,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToTagged_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64ToTagged, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiUntag_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedSmiUntag, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNumber_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckNumber, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_TestTypeOf_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<TestTypeOf, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeNumberOrOddballToFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        UnsafeNumberOrOddballToFloat64,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_UnwrapStringWrapper_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<UnwrapStringWrapper, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Unary_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Ieee754Unary, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckIntPtrIsSmi_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckIntPtrIsSmi, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberToFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedNumberToFloat64, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_7d63_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        TruncateCheckedNumberOrOddballToInt32,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInt32IsSmi_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckInt32IsSmi, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32IncrementWithOverflow_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        Int32IncrementWithOverflow,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<UnsafeSmiTagInt32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiSizedInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedSmiSizedInt32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberOrOddballToFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckedNumberOrOddballToFloat64,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToBoolean_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32ToBoolean, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeFloat64ToInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<UnsafeFloat64ToInt32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDerivedConstructResult_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckDerivedConstructResult,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagUint32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<UnsafeSmiTagUint32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_TruncateFloat64ToInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<TruncateFloat64ToInt32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_IntPtrToBoolean_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<IntPtrToBoolean, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrStringWrapper_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckStringOrStringWrapper,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedFloat64ToSmiSizedInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckedFloat64ToSmiSizedInt32,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_1832_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckedNumberOrOddballToUint8Clamped,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNotHole_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckNotHole, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Sqrt_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Sqrt, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBooleanLogicalNot_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<ToBooleanLogicalNot, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckString_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckString, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedObjectToIndex_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedObjectToIndex, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64CountLeadingZeros_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        Float64CountLeadingZeros,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckSmi_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckSmi, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckValueEqualsInt32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32CountLeadingZeros_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32CountLeadingZeros, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedInt32ToUint32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedInt32ToUint32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Abs_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Abs, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<UnsafeSmiTagFloat64, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsString_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckValueEqualsString, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiUntag_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<UnsafeSmiUntag, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedSmiTagFloat64, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeIntPtrToFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<ChangeIntPtrToFloat64, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedHoleyFloat64ToUint32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckedHoleyFloat64ToUint32,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiIncrement_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedSmiIncrement, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToString_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32ToString, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Negate_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Negate, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeFloat64ToHoleyFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        ChangeFloat64ToHoleyFloat64,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_NumberToString_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<NumberToString, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Round_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64Round, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_BuiltinStringFromCharCode_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        BuiltinStringFromCharCode,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagHoleyFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        UnsafeSmiTagHoleyFloat64,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeNumberToFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<UnsafeNumberToFloat64, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeUint32ToHoleyFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        ChangeUint32ToHoleyFloat64,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowIfNotCallable_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<ThrowIfNotCallable, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagIntPtr_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<UnsafeSmiTagIntPtr, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_TaggedCountLeadingZeros_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<TaggedCountLeadingZeros, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_TruncateHoleyFloat64ToInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        TruncateHoleyFloat64ToInt32,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32NegateWithOverflow_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32NegateWithOverflow, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64RoundToFloat32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64RoundToFloat32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedUint32ToInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedUint32ToInt32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_7d07_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        TruncateHoleyFloat64AsSafeIntToInt32,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntNegate_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<BigIntNegate, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32DecrementWithOverflow_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        Int32DecrementWithOverflow,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertRangeInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<AssertRangeInt32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_e766_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        UnsafeNumberOrOddballToHoleyFloat64,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckHeapObject_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckHeapObject, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_de97_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckHoleyFloat64NotHoleOrUndefined,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedIntPtrToUint32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedIntPtrToUint32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToSilencedFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        Float64ToSilencedFloat64,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_IntPtrToNumber_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<IntPtrToNumber, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedIntPtrToInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedIntPtrToInt32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInstanceType_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckInstanceType, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedFloat64ToInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedFloat64ToInt32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32AbsWithOverflow_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32AbsWithOverflow, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_a320_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckedHoleyFloat64ToSmiSizedInt32,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckFloat64IsSmi_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckFloat64IsSmi, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_8785_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        TruncateUnsafeNumberOrOddballToInt32,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagHoleyFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckedSmiTagHoleyFloat64,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckHoleyFloat64IsSmi_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckHoleyFloat64IsSmi, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToNumber_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32ToNumber, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ConvertHoleToUndefined_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<ConvertHoleToUndefined, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedHoleyFloat64ToInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckedHoleyFloat64ToInt32,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_TestUndetectable_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<TestUndetectable, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagIntPtr_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedSmiTagIntPtr, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNotUndefined_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckNotUndefined, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertEscapeAnalysisElided_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        AssertEscapeAnalysisElided,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_HoleyFloat64IsUndefinedOrHole_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        HoleyFloat64IsUndefinedOrHole,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_67e9_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckedNumberOrOddballToHoleyFloat64,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBoolean_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<ToBoolean, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberToInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckedNumberToInt32, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Decrement_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Int32Decrement, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Uint32ToNumber_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Uint32ToNumber, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckSymbol_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckSymbol, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeHoleyFloat64ToInt32_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        UnsafeHoleyFloat64ToInt32,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToBoolean_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Float64ToBoolean, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowSuperNotCalledIfTdzHole_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        ThrowSuperNotCalledIfTdzHole,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_c590_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        ThrowSuperAlreadyCalledIfNotTdzHole,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedInternalizedString_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckedInternalizedString,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSReceiverOrNullOrUndefined_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<
        CheckJSReceiverOrNullOrUndefined,
        __Cr_array_b7f31<*mut ValueNode, 1>,
    >;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckFloat64SameValue_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<CheckFloat64SameValue, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_LogicalNot_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<LogicalNot, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertRangeFloat64_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<AssertRangeFloat64, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Uint32ToUint8Clamped_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Uint32ToUint8Clamped, __Cr_array_b7f31<*mut ValueNode, 1>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Dead_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Dead, __Cr_array_92459<*mut ValueNode>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_ConstantGapMove_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<ConstantGapMove, __Cr_array_92459<*mut ValueNode>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_GapMove_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<GapMove, __Cr_array_92459<*mut ValueNode>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_Trap_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<Trap, __Cr_array_92459<*mut ValueNode>>;

pub type CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertPeeled_Lambda =
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<AssertPeeled, __Cr_array_92459<*mut ValueNode>>;

impl<NodeT: Copy, const N: usize>
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda<NodeT, __Cr_array_b7f31<*mut ValueNode, N>>
{
    #[inline]
    pub unsafe fn maglev_call_const_587_48c01<const M: u16>(this: *const Self) -> *mut NodeT {
        KnownNodeAspects::maglev_FindExpression_u32_T_693_fba23::<N, NodeT, M>(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertInt32_Lambda {
    #[inline]
    pub unsafe fn call_AssertCondition_AbortReason(
        this: *const Self,
        opts: *const AssertCondition,
        opts_2: *const AbortReason,
    ) -> *mut AssertInt32 {
        KnownNodeAspects::FindExpression_AssertInt32_f766(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
            opts_2,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertPeeled_Lambda {
    #[inline]
    pub unsafe fn maglev_call_bool_bool_ref_const_587_dbc62(this: *const Self, opts: *const bool) -> *mut AssertPeeled {
        KnownNodeAspects::FindExpression_AssertPeeled_bool_ref(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntBinaryOperation_Lambda {
    #[inline]
    pub unsafe fn maglev_call_Operation_Operation_ref_const_587_4dbdd(
        this: *const Self,
        opts: *const Operation,
    ) -> *mut BigIntBinaryOperation {
        KnownNodeAspects::FindExpression_531e(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntCompare_Lambda {
    #[inline]
    pub unsafe fn maglev_call_Operation_Operation_ref_const_587_5fae3(
        this: *const Self,
        opts: *const Operation,
    ) -> *mut BigIntCompare {
        KnownNodeAspects::maglev_FindExpression_BigIntCompare_Operation_ref_u32_array_ValueNode_ptr_2_ref_Operation_ref_693_a2ff9(CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_), *(*this).hash, (*this).inputs, opts)
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDetectableCallable_Lambda {
    #[inline]
    pub unsafe fn maglev_call_CheckType_CheckType_ref_const_587_561bb(
        this: *const Self,
        opts: *const CheckType,
    ) -> *mut CheckDetectableCallable {
        KnownNodeAspects::FindExpression_d341(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDynamicValue_Lambda {
    #[inline]
    pub unsafe fn call_DeoptimizeReason(this: *const Self, opts: *const DeoptimizeReason) -> *mut CheckDynamicValue {
        KnownNodeAspects::FindExpression_0e08(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckFloat64SameValue_Lambda {
    #[inline]
    pub unsafe fn call_Float64_DeoptimizeReason(
        this: *const Self,
        opts: *const Float64,
        opts_2: *const DeoptimizeReason,
    ) -> *mut CheckFloat64SameValue {
        KnownNodeAspects::FindExpression_23a9(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
            opts_2,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInstanceType_Lambda {
    #[inline]
    pub unsafe fn call_CheckType_2fcc(
        this: *const Self,
        opts: *const CheckType,
        opts_2: *const InstanceType,
        opts_3: *const InstanceType,
    ) -> *mut CheckInstanceType {
        KnownNodeAspects::FindExpression_e9c1(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
            opts_2,
            opts_3,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInt32Condition_Lambda {
    #[inline]
    pub unsafe fn call_AssertCondition_DeoptimizeReason(
        this: *const Self,
        opts: *const AssertCondition,
        opts_2: *const DeoptimizeReason,
    ) -> *mut CheckInt32Condition {
        KnownNodeAspects::FindExpression_da3b(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
            opts_2,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSDataViewBounds_Lambda {
    #[inline]
    pub unsafe fn call_ExternalArrayType(
        this: *const Self,
        opts: *const ExternalArrayType,
    ) -> *mut CheckJSDataViewBounds {
        KnownNodeAspects::FindExpression_f816(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSReceiverOrNullOrUndefined_Lambda {
    #[inline]
    pub unsafe fn maglev_call_CheckType_CheckType_ref_const_587_4f287(
        this: *const Self,
        opts: *const CheckType,
    ) -> *mut CheckJSReceiverOrNullOrUndefined {
        KnownNodeAspects::FindExpression_0cb2(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNumber_Lambda {
    #[inline]
    pub unsafe fn call_Conversion(this: *const Self, opts: *const Object_Conversion) -> *mut CheckNumber {
        KnownNodeAspects::maglev_FindExpression_CheckNumber_Conversion_ref_u32_array_ValueNode_ptr_1_ref_Conversion_ref_69_e94a9(CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_), *(*this).hash, (*this).inputs, opts)
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckString_Lambda {
    #[inline]
    pub unsafe fn maglev_call_CheckType_CheckType_ref_const_587_2afe8(
        this: *const Self,
        opts: *const CheckType,
    ) -> *mut CheckString {
        KnownNodeAspects::FindExpression_CheckString_CheckType_ref(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrOddball_Lambda {
    #[inline]
    pub unsafe fn maglev_call_CheckType_CheckType_ref_const_587_489d6(
        this: *const Self,
        opts: *const CheckType,
    ) -> *mut CheckStringOrOddball {
        KnownNodeAspects::FindExpression_6c03(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrStringWrapper_Lambda {
    #[inline]
    pub unsafe fn maglev_call_CheckType_CheckType_ref_const_587_2af06(
        this: *const Self,
        opts: *const CheckType,
    ) -> *mut CheckStringOrStringWrapper {
        KnownNodeAspects::FindExpression_5956(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckSymbol_Lambda {
    #[inline]
    pub unsafe fn maglev_call_CheckType_CheckType_ref_const_587_d0317(
        this: *const Self,
        opts: *const CheckType,
    ) -> *mut CheckSymbol {
        KnownNodeAspects::FindExpression_CheckSymbol_CheckType_ref(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValue_Lambda {
    #[inline]
    pub unsafe fn call_HeapObjectRef_DeoptimizeReason(
        this: *const Self,
        opts: *const HeapObjectRef,
        opts_2: *const DeoptimizeReason,
    ) -> *mut CheckValue {
        KnownNodeAspects::FindExpression_CheckValue_5993(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
            opts_2,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsInt32_Lambda {
    #[inline]
    pub unsafe fn call_i32_DeoptimizeReason(
        this: *const Self,
        opts: *const i32,
        opts_2: *const DeoptimizeReason,
    ) -> *mut CheckValueEqualsInt32 {
        KnownNodeAspects::FindExpression_8a7d(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
            opts_2,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsString_Lambda {
    #[inline]
    pub unsafe fn call_e204(
        this: *const Self,
        opts: *const InternalizedStringRef,
        opts_2: *const DeoptimizeReason,
    ) -> *mut CheckValueEqualsString {
        KnownNodeAspects::FindExpression_4b55(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
            opts_2,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedInternalizedString_Lambda {
    #[inline]
    pub unsafe fn maglev_call_CheckType_CheckType_ref_const_587_33367(
        this: *const Self,
        opts: *const CheckType,
    ) -> *mut CheckedInternalizedString {
        KnownNodeAspects::FindExpression_226b(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberOrOddballToFloat64_Lambda {
    #[inline]
    pub unsafe fn maglev_call_NodeType_NodeType_ref_const_587_a7bed(
        this: *const Self,
        opts: *const NodeType,
    ) -> *mut CheckedNumberOrOddballToFloat64 {
        KnownNodeAspects::FindExpression_4be9(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_67e9_Lambda {
    #[inline]
    pub unsafe fn maglev_call_NodeType_NodeType_ref_const_587_0aa93(
        this: *const Self,
        opts: *const NodeType,
    ) -> *mut CheckedNumberOrOddballToHoleyFloat64 {
        KnownNodeAspects::FindExpression_020e(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedObjectToIndex_Lambda {
    #[inline]
    pub unsafe fn maglev_call_CheckType_CheckType_ref_const_587_ca255(
        this: *const Self,
        opts: *const CheckType,
    ) -> *mut CheckedObjectToIndex {
        KnownNodeAspects::FindExpression_5b5c(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl<NodeT: Copy> CommonSubexpressionEliminationProcessor_TryCSE_Lambda<NodeT, __Cr_array_92459<*mut ValueNode>> {
    #[inline]
    pub unsafe fn maglev_call_const_587_9a807<const N: u16>(this: *const Self) -> *mut NodeT {
        KnownNodeAspects::FindExpression_array_ValueNode_ptr_0_ref::<NodeT, N>(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Compare_Lambda {
    #[inline]
    pub unsafe fn maglev_call_Operation_Operation_ref_const_587_3764e(
        this: *const Self,
        opts: *const Operation,
    ) -> *mut Float64Compare {
        KnownNodeAspects::FindExpression_Float64Compare_Operation_ref(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Binary_Lambda {
    #[inline]
    pub unsafe fn maglev_call_Ieee754Function_Ieee754Function_ref_const_587_94b84(
        this: *const Self,
        opts: *const Float64Ieee754Binary_Ieee754Function,
    ) -> *mut Float64Ieee754Binary {
        KnownNodeAspects::FindExpression_027d(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Unary_Lambda {
    #[inline]
    pub unsafe fn maglev_call_Ieee754Function_Ieee754Function_ref_const_587_c8c84(
        this: *const Self,
        opts: *const Float64Ieee754Unary_Ieee754Function,
    ) -> *mut Float64Ieee754Unary {
        KnownNodeAspects::FindExpression_b70b(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Round_Lambda {
    #[inline]
    pub unsafe fn call_Kind(this: *const Self, opts: *const Float64Round_Kind) -> *mut Float64Round {
        KnownNodeAspects::maglev_FindExpression_Float64Round_Kind_ref_u32_array_ValueNode_ptr_1_ref_Kind_ref_693_84c2f(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToBoolean_Lambda {
    #[inline]
    pub unsafe fn maglev_call_bool_bool_ref_const_587_84297(
        this: *const Self,
        opts: *const bool,
    ) -> *mut Float64ToBoolean {
        KnownNodeAspects::FindExpression_Float64ToBoolean_bool_ref(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToSilencedFloat64_Lambda {
    #[inline]
    pub unsafe fn maglev_call_const_587_a1466(this: *const Self) -> *mut Float64ToSilencedFloat64 {
        KnownNodeAspects::FindExpression_Float64ToSilencedFloat64(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToTagged_Lambda {
    #[inline]
    pub unsafe fn maglev_call_NumberConversionMode_NumberConversionMode_ref_const_587_10414(
        this: *const Self,
        opts: *const NumberConversionMode,
    ) -> *mut Float64ToTagged {
        KnownNodeAspects::FindExpression_Float64ToTagged_6f35(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_HoleyFloat64ToTagged_Lambda {
    #[inline]
    pub unsafe fn maglev_call_NumberConversionMode_NumberConversionMode_ref_const_587_0acc5(
        this: *const Self,
        opts: *const NumberConversionMode,
    ) -> *mut HoleyFloat64ToTagged {
        KnownNodeAspects::FindExpression_1739(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Compare_Lambda {
    #[inline]
    pub unsafe fn maglev_call_Operation_Operation_ref_const_587_09fd1(
        this: *const Self,
        opts: *const Operation,
    ) -> *mut Int32Compare {
        KnownNodeAspects::FindExpression_Int32Compare_Operation_ref(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToBoolean_Lambda {
    #[inline]
    pub unsafe fn maglev_call_bool_bool_ref_const_587_f1cc0(
        this: *const Self,
        opts: *const bool,
    ) -> *mut Int32ToBoolean {
        KnownNodeAspects::FindExpression_Int32ToBoolean_bool_ref(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToNumber_Lambda {
    #[inline]
    pub unsafe fn maglev_call_NumberConversionMode_NumberConversionMode_ref_const_587_4d16f(
        this: *const Self,
        opts: *const NumberConversionMode,
    ) -> *mut Int32ToNumber {
        KnownNodeAspects::FindExpression_Int32ToNumber_6cca(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_IntPtrToBoolean_Lambda {
    #[inline]
    pub unsafe fn maglev_call_bool_bool_ref_const_587_0b33b(
        this: *const Self,
        opts: *const bool,
    ) -> *mut IntPtrToBoolean {
        KnownNodeAspects::FindExpression_IntPtrToBoolean_bool_ref(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_NewConsString_Lambda {
    #[inline]
    pub unsafe fn maglev_call_const_587_496bb(this: *const Self) -> *mut NewConsString {
        KnownNodeAspects::FindExpression_NewConsString(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_StringEqual_Lambda {
    #[inline]
    pub unsafe fn call_StringEqualInputMode(this: *const Self, opts: *const StringEqualInputMode) -> *mut StringEqual {
        KnownNodeAspects::FindExpression_StringEqual_66ca(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_TestTypeOf_Lambda {
    #[inline]
    pub unsafe fn call_LiteralFlag(this: *const Self, opts: *const TestTypeOfFlags_LiteralFlag) -> *mut TestTypeOf {
        KnownNodeAspects::FindExpression_TestTypeOf_LiteralFlag_ref(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_TestUndetectable_Lambda {
    #[inline]
    pub unsafe fn maglev_call_CheckType_CheckType_ref_const_587_7fde0(
        this: *const Self,
        opts: *const CheckType,
    ) -> *mut TestUndetectable {
        KnownNodeAspects::maglev_FindExpression_TestUndetectable_CheckType_ref_u32_array_ValueNode_ptr_1_ref_CheckType_ref_693_8e49d(CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_), *(*this).hash, (*this).inputs, opts)
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowReferenceErrorIfTdzHole_Lambda {
    #[inline]
    pub unsafe fn call_NameRef(this: *const Self, opts: *const NameRef) -> *mut ThrowReferenceErrorIfTdzHole {
        KnownNodeAspects::FindExpression_0860(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBoolean_Lambda {
    #[inline]
    pub unsafe fn maglev_call_CheckType_CheckType_ref_const_587_8b428(
        this: *const Self,
        opts: *const CheckType,
    ) -> *mut ToBoolean {
        KnownNodeAspects::FindExpression_ToBoolean_CheckType_ref(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBooleanLogicalNot_Lambda {
    #[inline]
    pub unsafe fn maglev_call_CheckType_CheckType_ref_const_587_d45f2(
        this: *const Self,
        opts: *const CheckType,
    ) -> *mut ToBooleanLogicalNot {
        KnownNodeAspects::FindExpression_c56d(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_7d63_Lambda {
    #[inline]
    pub unsafe fn maglev_call_NodeType_NodeType_ref_const_587_9909e(
        this: *const Self,
        opts: *const NodeType,
    ) -> *mut TruncateCheckedNumberOrOddballToInt32 {
        KnownNodeAspects::FindExpression_1f9a(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_8785_Lambda {
    #[inline]
    pub unsafe fn maglev_call_NodeType_NodeType_ref_const_587_6c55d(
        this: *const Self,
        opts: *const NodeType,
    ) -> *mut TruncateUnsafeNumberOrOddballToInt32 {
        KnownNodeAspects::FindExpression_d182(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeNumberOrOddballToFloat64_Lambda {
    #[inline]
    pub unsafe fn maglev_call_NodeType_NodeType_ref_const_587_7efa1(
        this: *const Self,
        opts: *const NodeType,
    ) -> *mut UnsafeNumberOrOddballToFloat64 {
        KnownNodeAspects::FindExpression_71b6(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

impl CommonSubexpressionEliminationProcessor_f600_TryCSE_e766_Lambda {
    #[inline]
    pub unsafe fn maglev_call_NodeType_NodeType_ref_const_587_22b22(
        this: *const Self,
        opts: *const NodeType,
    ) -> *mut UnsafeNumberOrOddballToHoleyFloat64 {
        KnownNodeAspects::FindExpression_23e7(
            CommonSubexpressionEliminationProcessor_f600::known_node_aspects((*this).this_),
            *(*this).hash,
            (*this).inputs,
            opts,
        )
    }
}

// TODO(victorgomes): This eliminator is block-local -- it clears its state at
// every basic-block boundary (PreProcessBasicBlock), so a bounds check only
// subsumes redundant checks, and only certifies Smi-safe indices, within the
// same block. Extend it to a dominator-tree / whole-graph walk so a check in a
// dominating block can eliminate checks (and fold Smi-size artifacts) in
// dominated successor blocks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundsCheckEliminationProcessor {
    pub graph_: *mut Graph,
    pub current_block_: *mut BasicBlock,
    pub current_block_bounds_checks_: ZoneMap_ValueNode_ptr_BoundsCheckInfo,
    pub current_block_smi_safe_: ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq,
    pub scanned_current_block_: bool,
}

impl rt::Destroy for BoundsCheckEliminationProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut BoundsCheckEliminationProcessor) { BoundsCheckEliminationProcessor::dtor(this) }
}

impl BoundsCheckEliminationProcessor {
    #[inline]
    pub unsafe fn ctor_BoundsCheckEliminationProcessor_ref(this: *mut Self, p1: *mut Self) {
        (*this).graph_ = (*p1).graph_;
        (*this).current_block_ = (*p1).current_block_;
        ZoneMap_ValueNode_ptr_BoundsCheckInfo::ctor_ZoneMap_ValueNode_ptr_BoundsCheckInfo_ref(
            &raw mut (*this).current_block_bounds_checks_,
            &raw mut (*p1).current_block_bounds_checks_,
        );
        (*this).current_block_smi_safe_ =
            ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq::new(&raw mut (*p1).current_block_smi_safe_);
        (*this).scanned_current_block_ = (*p1).scanned_current_block_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq::internal_dtor_5f7ec(&raw mut (*this).current_block_smi_safe_);
        ZoneMap_ValueNode_ptr_BoundsCheckInfo::dtor(&raw mut (*this).current_block_bounds_checks_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph) {
        (*this).graph_ = graph;
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
        ZoneMap_ValueNode_ptr_BoundsCheckInfo::ctor(&raw mut (*this).current_block_bounds_checks_, Graph::zone(graph));
        ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq::internal_ctor_Zone_ptr_usize_b09a3(
            &raw mut (*this).current_block_smi_safe_,
            Graph::zone(graph),
            0,
        );
        (*this).scanned_current_block_ = false;
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        (*this).current_block_ = block;
        map_ValueNode_ptr_6f3b::clear(&raw mut (*this).current_block_bounds_checks_.base);
        raw_hash_set_80a2::container_internal_clear_7db5f(&raw mut (*this).current_block_smi_safe_.base.base);
        (*this).scanned_current_block_ = false;
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayBounds_ptr(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if Self::TryElide(this, &raw mut (*node).base.base.base.base, state) {
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition_ptr(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::RecordIfSmiSafeIndex(this, node);
        if Self::TryElide(this, &raw mut (*node).base.base.base.base, state) {
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut CheckInt32IsSmi, p2: *const ProcessingState) -> ProcessResult {
        if Self::IsKnownSmiSafe(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0)) {
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32_ptr(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if Self::IsKnownSmiSafe(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)) {
            NodeBase::OverwriteWithIdentityTo(
                &raw mut (*node).base.base.base.base.base.base,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            );
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_T<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundsCheckEliminationProcessor_BoundsCheckInfo {
    pub max_index: i32,
    pub emitted: bool,
}

impl BoundsCheckEliminationProcessor {
    #[inline]
    pub unsafe fn TryElide(this: *mut Self, node: *mut Node, state: *const ProcessingState) -> bool {
        let mut index: i32 = 0;
        let mut length: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !Self::TryGetConstantBoundsCheck(this, node, &raw mut index, &raw mut length) {
            return false;
        }
        if !(*this).scanned_current_block_ {
            Self::FindMaxConstantIndicesInBlock(this, ProcessingState::node_index(state), index, length);
        }
        let it = map_ValueNode_ptr_6f3b::find(&raw mut (*this).current_block_bounds_checks_.base, &raw const length);
        if __Cr_op_eq_T_T_414b9::<*mut ValueNode, BoundsCheckEliminationProcessor_BoundsCheckInfo, __tree_node_daaa>(
            it,
            map_ValueNode_ptr_6f3b::end(&raw mut (*this).current_block_bounds_checks_.base),
        ) {
            return false;
        }
        let parts = &raw mut (*__map_iterator::<__tree_iterator_00b2>::__Cr_op_arrow_const_f7497(&raw const it)).second;
        if !(*parts).emitted {
            // Rewrite the very first bounds check in the block to check the maximum
            // index.
            if index < (*parts).max_index {
                NodeBase::change_input(
                    node as *mut NodeBase,
                    0,
                    Graph::GetInt32Constant((*this).graph_, (*parts).max_index) as *mut ValueNode,
                );
            }
            (*parts).emitted = true;
            return false;
        } else if index > (*parts).max_index {
            // Future bounds checks can be elided if their index is less than the
            // index of this bounds check.
            (*parts).max_index = index;
            return false;
        }
        // Any subsequent constant bounds checks on this length are redundant.
        true
    }

    #[inline]
    pub unsafe fn TryGetConstantBoundsCheck(
        this: *mut Self,
        node: *mut Node,
        index_val: *mut i32,
        length: *mut *mut ValueNode,
    ) -> bool {
        let typed_bounds_check = NodeBase::TryCast::<
            CheckTypedArrayBounds,
            { NodeBase::opcode_of_CheckTypedArrayBounds },
        >(node as *mut NodeBase);
        let index: *mut ValueNode;
        if !typed_bounds_check.is_null() {
            index = CheckTypedArrayBounds::IndexInput(typed_bounds_check).node();
            *length = CheckTypedArrayBounds::LengthInput(typed_bounds_check).node();
        } else {
            let int_bounds_check = NodeBase::TryCast::<CheckInt32Condition, { NodeBase::opcode_of_CheckInt32Condition }>(
                node as *mut NodeBase,
            );
            if !int_bounds_check.is_null() {
                if CheckInt32Condition::condition(int_bounds_check) == assert_condition::kUnsignedLessThan {
                    index = NodeBase::input_node(&raw mut (*int_bounds_check).base.base.base.base.base, 0);
                    *length = NodeBase::input_node(&raw mut (*int_bounds_check).base.base.base.base.base, 1);
                } else {
                    return false;
                }
            } else {
                return false;
            }
        }
        let mut const_index = Self::TryGetInt32Constant(this, index);
        if const_index.__Cr_to_bool_const_b2e93() {
            if *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut const_index) >= 0 {
                *index_val = *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut const_index);
                return true;
            }
        }
        false
    }

    // TODO(ahaas): This is a copy of MaglevReducer::TryGetInt32Constant. We
    // should share this logic.
    #[inline]
    pub unsafe fn TryGetInt32Constant(this: *mut Self, value: *mut ValueNode) -> __Cr_optional_15d95<i32> {
        match NodeBase::opcode(&raw const (*value).base.base) {
            opcode::kHeapConstant => {
                let object = HeapConstant::object(NodeBase::Cast::<HeapConstant>(&raw mut (*value).base.base)).base;
                if ObjectRef::IsHeapNumber(&raw const object)
                    && IsInt32Double(HeapNumberRef::value(&ObjectRef::AsHeapNumber(&raw const object)))
                {
                    return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(rt::f64_to_i32(HeapNumberRef::value(
                        &ObjectRef::AsHeapNumber(&raw const object),
                    )));
                }
                return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
            }
            opcode::kInt32Constant => {
                return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(Int32Constant::value(NodeBase::Cast::<
                    Int32Constant,
                >(
                    &raw mut (*value).base.base,
                )));
            }
            opcode::kUint32Constant => {
                let uint32_value = Uint32Constant::value(NodeBase::Cast::<Uint32Constant>(&raw mut (*value).base.base));
                if uint32_value <= 2147483647 {
                    return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(uint32_value as i32);
                }
                return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
            }
            opcode::kSmiConstant => {
                return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                    SmiConstant::value(NodeBase::Cast::<SmiConstant>(&raw mut (*value).base.base)).value(),
                );
            }
            opcode::kFloat64Constant => {
                let double_value = Float64::get_scalar(&Float64Constant::value(NodeBase::Cast::<Float64Constant>(
                    &raw mut (*value).base.base,
                )));
                if !IsInt32Double(double_value) {
                    return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
                }
                return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(FastD2I(double_value));
            }
            _ => {}
        }
        __Cr_optional_15d95::<i32>::__Cr_new_fc009()
    }

    #[inline]
    pub unsafe fn FindMaxConstantIndicesInBlock(
        this: *mut Self,
        start_index: i32,
        initial_index_val: i32,
        initial_length: *mut ValueNode,
    ) {
        (*this).scanned_current_block_ = true;
        // This function gets called when the first bounds check in the block with a
        // constant index is encountered. We can insert it directly into the map. We
        // then have to scan the rest of the block for other bounds checks with
        // constant indices.
        map_ValueNode_ptr_6f3b::__Cr_insert_T_4f065(
            &raw mut (*this).current_block_bounds_checks_.base,
            &mut pair::<*mut ValueNode, BoundsCheckEliminationProcessor_BoundsCheckInfo>::__Cr_new_T_T_155_a811d(
                initial_length,
                BoundsCheckEliminationProcessor_BoundsCheckInfo { max_index: initial_index_val, emitted: false },
            ),
        );
        let nodes = BasicBlock::nodes((*this).current_block_) as *const ZoneVector<*mut Node>;
        let mut i = start_index.wrapping_add(1) as usize;
        while i < ZoneVector::<*mut Node>::size(nodes) {
            'next: {
                let node = *ZoneVector::<*mut Node>::op_index_const(nodes, i);
                if node.is_null() {
                    break 'next;
                }
                let mut index: i32 = 0;
                let mut length: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
                if Self::TryGetConstantBoundsCheck(this, node, &raw mut index, &raw mut length) {
                    let it = map_ValueNode_ptr_6f3b::find(
                        &raw mut (*this).current_block_bounds_checks_.base,
                        &raw const length,
                    );
                    if __Cr_op_ne_T_T_c0603::<
                        *mut ValueNode,
                        BoundsCheckEliminationProcessor_BoundsCheckInfo,
                        __tree_node_daaa,
                    >(
                        it, map_ValueNode_ptr_6f3b::end(&raw mut (*this).current_block_bounds_checks_.base)
                    ) {
                        (*__map_iterator::<__tree_iterator_00b2>::__Cr_op_arrow_const_f7497(&raw const it))
                            .second
                            .max_index =
                            (*__map_iterator::<__tree_iterator_00b2>::__Cr_op_arrow_const_f7497(&raw const it))
                                .second
                                .max_index
                                .max(index);
                    } else {
                        map_ValueNode_ptr_6f3b::__Cr_insert_T_4f065(&raw mut (*this).current_block_bounds_checks_.base, &mut pair::<*mut ValueNode, BoundsCheckEliminationProcessor_BoundsCheckInfo>::__Cr_new_T_T_155_a811d(length, BoundsCheckEliminationProcessor_BoundsCheckInfo { max_index: index, emitted: false }));
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn RecordIfSmiSafeIndex(this: *mut Self, node: *mut CheckInt32Condition) {
        if CheckInt32Condition::condition(node) != assert_condition::kUnsignedLessThan {
            return;
        }
        if !Self::IsSmiBoundedLength(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 1)) {
            return;
        }
        raw_hash_set_80a2::insert_ValueNode_ptr_ref(
            &raw mut (*this).current_block_smi_safe_.base.base,
            &mut ValueNode::UnwrapIdentities(NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0)),
        );
    }

    #[inline]
    pub unsafe fn IsKnownSmiSafe(this: *mut Self, node: *mut ValueNode) -> bool {
        raw_hash_set_80a2::container_internal_contains_T_const_3528_f9af7(
            &raw const (*this).current_block_smi_safe_.base.base,
            &ValueNode::UnwrapIdentities(node),
        )
    }

    #[inline]
    pub unsafe fn IsSmiBoundedLength(this: *mut Self, mut length: *mut ValueNode) -> bool {
        length = ValueNode::UnwrapIdentities(length);
        while NodeBase::Is::<{ NodeBase::opcode_of_CheckedSmiUntag }>(&raw const (*length).base.base)
            || NodeBase::Is::<{ NodeBase::opcode_of_UnsafeSmiUntag }>(&raw const (*length).base.base)
        {
            length = ValueNode::UnwrapIdentities(NodeBase::input_node(&raw mut (*length).base.base, 0));
        }
        let load =
            NodeBase::TryCast::<LoadTaggedField, { NodeBase::opcode_of_LoadTaggedField }>(&raw mut (*length).base.base);
        if !load.is_null() {
            return LoadTaggedField::is_array_length(load) == is_array_length::kYes
                && LoadTaggedField::type_(load) == node_type::kSmi;
        }
        let mut c = Self::TryGetInt32Constant(this, length);
        if c.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut c) >= 0
                && *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut c) <= Smi::kMaxValue;
        }
        false
    }
}
