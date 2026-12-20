// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-range-analysis.h

use crate::imports::cout;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::threaded_list::{
    ThreadedListBase_LessEqualConstraint_EmptyBase, ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_,
    ThreadedListBase_Phi_EmptyBase, ThreadedListBase_Phi_EmptyBase_Iterator_,
};
use crate::src::base::vector::{Vector_BlockState, Vector_HAMT_ValueNode_ptr_Range, Vector_f5a2};
use crate::src::common::globals::{kMaxUInt16, kMaxUInt8};
use crate::src::common::operation::operation;
use crate::src::copies::lib::__optional::optional::optional_Range;
use crate::src::copies::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2eb80,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_431bd,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_5d8c8,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_66d92,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87c52,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_9addd,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b573e,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d17ec,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d5e32,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_db6b9,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_ef8c4, endl_i8_char_traits_i8,
    op_shl_StdoutStream_PrintNodeBrief_0, op_shl_StdoutStream_Range_0, op_shl_StdoutStream_u32_0,
};
use crate::src::copies::lib::__utility::pair::{get_0_ValueNode_ptr_Range, get_1_ValueNode_ptr_Range};
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::hamt::{HAMT_ValueNode_ptr_Range, HAMT_ValueNode_ptr_Range_Iterator_};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{PrintNodeBrief, op_shl_PrintNodeBrief_ref};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphProcessor_RangeProcessor, ProcessResult, ProcessingState, block_process_result,
    process_result,
};
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertEscapeAnalysisElided,
    AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation,
    BigIntCompare, BigIntNegate, BranchControlNode, BranchIfFloat64Compare, BranchIfFloat64IsHole,
    BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue,
    BranchIfInt32BitwiseAndNonZero, BranchIfInt32Compare, BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue,
    BranchIfJSReceiver, BranchIfReferenceEqual, BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue,
    BranchIfTypedArrayBounds, BranchIfUint32Compare, BranchIfUndefinedOrNull, BranchIfUndetectable,
    BuiltinStringFromCharCode, BuiltinStringPrototypeCharCodeOrCodePointAt, Call, CallBuiltin, CallForwardVarargs,
    CallKnownApiFunction, CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike,
    CallWithSpread, ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64,
    ChangeIntPtrToFloat64, ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckCacheIndicesNotCleared,
    CheckConstructResult, CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi,
    CheckFloat64SameValue, CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined,
    CheckHomomorphicMap, CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi,
    CheckJSDataViewBounds, CheckJSReceiverOrNullOrUndefined, CheckMaglevType, CheckMaps, CheckMapsWithAlreadyLoadedMap,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNotHole, CheckNotUndefined, CheckNumber, CheckSmi,
    CheckString, CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckTypedArrayBounds,
    CheckTypedArrayValid, CheckUint32IsSmi, CheckValue, CheckValueEqualsInt32, CheckValueEqualsString,
    CheckedFloat64ToInt32, CheckedFloat64ToSmiSizedInt32, CheckedFloat64ToUint32, CheckedHoleyFloat64ToFloat64,
    CheckedHoleyFloat64ToInt32, CheckedHoleyFloat64ToSmiSizedInt32, CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32,
    CheckedIntPtrToInt32, CheckedIntPtrToUint32, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedObjectToIndex, CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32,
    CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, ConsStringMap, ConstantGapMove, Construct,
    ConstructForwardVarargs, ConstructWithSpread, ControlNode, ConvertHoleToUndefined, ConvertReceiver,
    CreateArrayLiteral, CreateClosure, CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral,
    CreateRegExpLiteral, CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak,
    DefineKeyedOwnGeneric, DefineNamedOwnGeneric, DeleteProperty, Deopt, EnsureWritableFastElements,
    ExceptionHandlerInfo, ExtendPropertiesBackingStore, FastCreateClosure, Float64Abs, Float64Add, Float64Compare,
    Float64Constant, Float64CountLeadingZeros, Float64Divide, Float64Exponentiate, Float64Ieee754Binary,
    Float64Ieee754Unary, Float64Max, Float64Min, Float64Modulus, Float64Multiply, Float64Negate, Float64Round,
    Float64RoundToFloat32, Float64SameValue, Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean,
    Float64ToSilencedFloat64, Float64ToString, Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare,
    FulfillPromise, FunctionEntryStackCheck, GapMove, GeneratorRestoreRegister, GeneratorStore, GenericAdd,
    GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr, GenericBitwiseXor, GenericDecrement, GenericDivide,
    GenericEqual, GenericExponentiate, GenericGreaterThan, GenericGreaterThanOrEqual, GenericIncrement,
    GenericLessThan, GenericLessThanOrEqual, GenericModulus, GenericMultiply, GenericNegate, GenericShiftLeft,
    GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual, GenericSubtract,
    GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue, GetTemplateObject,
    HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation,
    Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr,
    Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow,
    Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow,
    Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft,
    Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber,
    Int32ToString, Int32ToUint8Clamped, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, IsConstantNode, Jump,
    JumpLoop, LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer,
    LoadDictionaryField, LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement,
    LoadEnumCacheLength, LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal,
    LoadHoleyFixedDoubleArrayElement, LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, NodeBase,
    NumberToString, ObjectIsArray, Phi, ProcessWasmArgument, ReduceInterruptBudgetForLoop,
    ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, Return, ReturnedValue, RootConstant,
    SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric, SetPendingMessage, SetPrototypeHas,
    SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier, StoreDoubleConstantTypedArrayElement,
    StoreDoubleDataViewElement, StoreDoubleTypedArrayElement, StoreFixedArrayElementNoWriteBarrier,
    StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement, StoreFixedDoubleArrayHole,
    StoreFixedHoleyDoubleArrayElement, StoreFloat64, StoreFloat64ContextCell, StoreGlobal, StoreInArrayLiteralGeneric,
    StoreInt32, StoreInt32ContextCell, StoreInt32DataViewElement, StoreIntConstantTypedArrayElement,
    StoreIntTypedArrayElement, StoreMap, StoreSmiContextCell, StoreTaggedFieldNoWriteBarrier,
    StoreTaggedFieldWithWriteBarrier, StoreTrustedPointerFieldWithWriteBarrier, StringAt, StringConcat, StringEqual,
    StringIndexOf, StringLength, StringLocaleCompareIntl, StringSlice, StringSubstring, Switch,
    TaggedCountLeadingZeros, TaggedEqual, TaggedIndexConstant, TaggedNotEqual, TestInstanceOf, TestTypeOf,
    TestUndetectable, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToBoolean, ToBooleanLogicalNot, ToName,
    ToNumberOrNumeric, ToObject, ToString, TransitionAndStoreArrayElement, TransitionElementsKind,
    TransitionElementsKindOrCheckMap, Trap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnconditionalControlNode, UnsafeFloat64ToHoleyFloat64,
    UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32,
    UnsafeNumberOrOddballToFloat64, UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64,
    UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag,
    UnwrapStringWrapper, UpdateJSArrayLength, ValueNode, VirtualObject, WeakMapPrototypeGet, is_array_length,
    load_type, opcode,
};
use crate::src::maglev::maglev_node_type::node_type;
use crate::src::maglev::maglev_range::{Range, op_shl};
use crate::src::objects::elements_kind::{ElementsKind, UINT16_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS};
use crate::src::objects::string::String_;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::internal_ZoneVector_BasicBlock_ptr_8d3f0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessEqualConstraint {
    pub lhs_: *mut ValueNode,
    pub rhs_: *mut ValueNode,
    pub next_: *mut LessEqualConstraint,
}

impl LessEqualConstraint {
    #[inline]
    pub unsafe fn new(lhs: *mut ValueNode, rhs: *mut ValueNode) -> Self {
        Self { lhs_: lhs, rhs_: rhs, next_: std::ptr::null_mut::<Self>() }
    }

    #[inline]
    pub unsafe fn is(this: *mut Self, lhs: *mut ValueNode, rhs: *mut ValueNode) -> bool {
        (*this).lhs_ == lhs && (*this).rhs_ == rhs
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeRanges {
    pub graph_: *mut Graph,
    pub block_states_: Vector_BlockState,
    pub ranges_: Vector_HAMT_ValueNode_ptr_Range,
    // This is a very naive way to avoid CheckInt32Condition after a
    // BranchIfInt32Compare(LessThan).
    pub less_equals_: Vector_f5a2,
}

impl NodeRanges {
    #[inline]
    pub unsafe fn new(graph: *mut Graph) -> Self {
        Self {
            graph_: graph,
            block_states_: Zone::NewVector_BlockState_BlockState_array(
                Graph::zone(graph),
                Graph::max_block_id(graph) as usize,
                node_ranges_block_state::kUninitialized,
            ),
            ranges_: Zone::NewVector_8249(Graph::zone(graph), Graph::max_block_id(graph) as usize),
            less_equals_: Zone::NewVector_2fd3(Graph::zone(graph), Graph::max_block_id(graph) as usize),
        }
    }

    #[inline]
    pub unsafe fn Get(this: *mut Self, block: *mut BasicBlock, node: *mut ValueNode) -> Range {
        if !Self::IsBlockTracked(this, block) {
            return ValueNode::GetStaticRange(node);
        }
        let map: *mut HAMT_ValueNode_ptr_Range = (*this).ranges_.op_index(BasicBlock::id(block) as usize);
        let range = HAMT_ValueNode_ptr_Range::find(map, &raw const node);
        if range.is_null() {
            return ValueNode::GetStaticRange(node);
        }
        *range
    }

    #[inline]
    pub unsafe fn InitializeRangeIfMissing(
        this: *mut Self,
        block: *mut BasicBlock,
        node: *mut ValueNode,
        range: Range,
    ) {
        let map: *mut HAMT_ValueNode_ptr_Range = (*this).ranges_.op_index(BasicBlock::id(block) as usize);
        if HAMT_ValueNode_ptr_Range::find(map, &raw const node).is_null() {
            *map = HAMT_ValueNode_ptr_Range::insert(map, Self::zone(this), node, range);
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(
                                        op_shl_StdoutStream_u32_0(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_66d92(
                                                t_1.live(),
                                                c"[ranges] Initializing in Block b".as_ptr() as *const [i8; 33],
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        c": ".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base),
                                ),
                                c": ".as_ptr() as *const [i8; 3],
                            ),
                            &raw const range,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
        }
    }

    #[inline]
    pub unsafe fn UnionUpdate(this: *mut Self, block: *mut BasicBlock, node: *mut ValueNode, range: Range) {
        let map: *mut HAMT_ValueNode_ptr_Range = (*this).ranges_.op_index(BasicBlock::id(block) as usize);
        let current_range = HAMT_ValueNode_ptr_Range::find(map, &raw const node);
        if current_range.is_null() {
            *map = HAMT_ValueNode_ptr_Range::insert(map, Self::zone(this), node, range);
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(
                                        op_shl_StdoutStream_u32_0(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_431bd(
                                                t_1.live(),
                                                c"[ranges] Adding to Block b".as_ptr() as *const [i8; 27],
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        c": ".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base),
                                ),
                                c": ".as_ptr() as *const [i8; 3],
                            ),
                            &raw const range,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
        } else {
            let new_range = Range::Union(*current_range, range);
            *map = HAMT_ValueNode_ptr_Range::insert(map, Self::zone(this), node, new_range);
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::large_temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(op_shl_StdoutStream_Range_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_db6b9(op_shl_StdoutStream_Range_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_PrintNodeBrief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_u32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_66d92(t_2.live(), c"[ranges] Union update in Block b".as_ptr() as *const [i8; 33]), BasicBlock::id(block)), c": ".as_ptr() as *const [i8; 3]), &PrintNodeBrief::new(&raw const (*node).base.base)), c", from: ".as_ptr() as *const [i8; 9]), current_range), c" to: ".as_ptr() as *const [i8; 6]), &raw const new_range) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
        }
    }

    #[inline]
    pub unsafe fn PrintRangesForBlock(this: *mut Self, id: i32) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(cout.p(), c"Block b".as_ptr()), id),
            c":".as_ptr(),
        );
        if *(*this).block_states_.op_index(id as usize) == node_ranges_block_state::kUninitialized {
            op_shl_char_traits_i8_i8_ptr(cout.p(), c" ranges not initialized.\n".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"\n".as_ptr());
        let map = *(*this).ranges_.op_index(id as usize);
        {
            let mut begin_1 = rt::room!(HAMT_ValueNode_ptr_Range_Iterator_);
            HAMT_ValueNode_ptr_Range::begin(&raw mut begin_1, map);
            let ___begin3 = rt::guard(&raw mut begin_1);
            let mut end_1 = rt::room!(HAMT_ValueNode_ptr_Range_Iterator_);
            HAMT_ValueNode_ptr_Range::end(&raw mut end_1, map);
            let ___end3 = rt::guard(&raw mut end_1);
            while HAMT_ValueNode_ptr_Range_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
                let mut parts = HAMT_ValueNode_ptr_Range_Iterator_::op_deref(&raw const begin_1);
                let node: *mut *mut ValueNode = get_0_ValueNode_ptr_Range(&raw mut parts);
                let range: *mut Range = get_1_ValueNode_ptr_Range(&raw mut parts);
                ostream::__Cr_op_shl_fn_54236(
                    op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_PrintNodeBrief_ref(
                                op_shl_char_traits_i8_i8_ptr(cout.p(), c"  ".as_ptr()),
                                &PrintNodeBrief::new(&raw const (**node).base.base),
                            ),
                            c": ".as_ptr(),
                        ),
                        range,
                    ),
                    Some(endl_i8_char_traits_i8),
                );
                HAMT_ValueNode_ptr_Range_Iterator_::op_inc(&raw mut begin_1);
            }
        }
    }

    #[inline]
    pub unsafe fn Print(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"Node ranges:\n".as_ptr());
        let range_1: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 = Graph::blocks((*this).graph_);
        for block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(range_1),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(range_1),
        ) {
            Self::PrintRangesForBlock(this, BasicBlock::id(block) as i32);
        }
    }

    #[inline]
    pub unsafe fn IsInitialized(this: *const Self, block: *mut BasicBlock) -> bool {
        *(*this).block_states_.op_index(BasicBlock::id(block) as usize) != node_ranges_block_state::kUninitialized
    }

    #[inline]
    pub unsafe fn MarkBlockProcessed(this: *mut Self, block: *mut BasicBlock) {
        *(*this).block_states_.op_index(BasicBlock::id(block) as usize) = node_ranges_block_state::kProcessed;
    }

    #[inline]
    pub unsafe fn Join(this: *mut Self, block: *mut BasicBlock, pred: *mut BasicBlock) {
        let map: *mut HAMT_ValueNode_ptr_Range = (*this).ranges_.op_index(BasicBlock::id(block) as usize);
        let pred_map = *(*this).ranges_.op_index(BasicBlock::id(pred) as usize);
        let mut union_ranges = NodeRanges_Join_Lambda { _empty: 0 };
        match *(*this).block_states_.op_index(BasicBlock::id(block) as usize) {
            node_ranges_block_state::kUninitialized => {
                *map = pred_map;
                *(*this).block_states_.op_index(BasicBlock::id(block) as usize) = node_ranges_block_state::kInitialized;
                if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                    if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                        {
                            rt::large_temp!(t_1, StdoutStream);
                            StdoutStream::ctor(t_1.p());
                            ostream::__Cr_op_shl_fn_54236(
                                op_shl_StdoutStream_u32_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_5d8c8(
                                        op_shl_StdoutStream_u32_0(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_9addd(
                                                t_1.live(),
                                                c"[ranges] Initializing Block b".as_ptr() as *const [i8; 30],
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        c" from Block b".as_ptr() as *const [i8; 14],
                                    ),
                                    BasicBlock::id(pred),
                                ) as *mut ostream,
                                Some(endl_i8_char_traits_i8),
                            )
                        };
                    }
                    Self::PrintRangesForBlock(this, BasicBlock::id(block) as i32);
                }
                return;
            }
            node_ranges_block_state::kInitialized => {
                // Absent keys mean GetStaticRange(), so drop non-shared keys.
                *map = HAMT_ValueNode_ptr_Range::intersect_Lambda_ref(
                    map,
                    Self::zone(this),
                    pred_map,
                    &raw mut union_ranges,
                );
            }
            node_ranges_block_state::kProcessed => {
                // Inherited keys are already shared by all preds (which never lose
                // keys), so merge_into is equivalent and keeps `block`'s definitions.
                *map = HAMT_ValueNode_ptr_Range::merge_into_Lambda_ref(
                    map,
                    Self::zone(this),
                    pred_map,
                    &raw mut union_ranges,
                );
            }
            _ => {}
        }
        if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::large_temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_u32_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_5d8c8(
                                op_shl_StdoutStream_u32_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d5e32(
                                        t_2.live(),
                                        c"[ranges] Merging Block b".as_ptr() as *const [i8; 25],
                                    ),
                                    BasicBlock::id(pred),
                                ),
                                c" into Block b".as_ptr() as *const [i8; 14],
                            ),
                            BasicBlock::id(block),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            Self::PrintRangesForBlock(this, BasicBlock::id(block) as i32);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeRanges_Join_Lambda {
    pub _empty: u8,
}

impl NodeRanges_Join_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, r1: Range, r2: Range) -> Range { Range::Union(r1, r2) }
}

impl NodeRanges {
    #[inline]
    pub unsafe fn NarrowUpdate(this: *mut Self, block: *mut BasicBlock, node: *mut ValueNode, narrowed_range: Range) {
        if IsConstantNode(NodeBase::opcode(&raw const (*node).base.base)) {
            // Don't narrow update constants.
            return;
        }
        let map: *mut HAMT_ValueNode_ptr_Range = (*this).ranges_.op_index(BasicBlock::id(block) as usize);
        let current_range = HAMT_ValueNode_ptr_Range::find(map, &raw const node);
        if current_range.is_null() {
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(
                                        op_shl_StdoutStream_u32_0(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d17ec(
                                                t_1.live(),
                                                c"[ranges] Narrow update in Block b".as_ptr() as *const [i8; 34],
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        c": ".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base),
                                ),
                                c": ".as_ptr() as *const [i8; 3],
                            ),
                            &raw const narrowed_range,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            *map = HAMT_ValueNode_ptr_Range::insert(map, Self::zone(this), node, narrowed_range);
        } else if !narrowed_range.is_empty() {
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::large_temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(op_shl_StdoutStream_Range_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87c52(op_shl_StdoutStream_Range_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_PrintNodeBrief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_u32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d17ec(t_2.live(), c"[ranges] Narrow update in Block b".as_ptr() as *const [i8; 34]), BasicBlock::id(block)), c": ".as_ptr() as *const [i8; 3]), &PrintNodeBrief::new(&raw const (*node).base.base)), c", from: ".as_ptr() as *const [i8; 9]), current_range), c", to: ".as_ptr() as *const [i8; 7]), &raw const narrowed_range) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            *map = HAMT_ValueNode_ptr_Range::insert(map, Self::zone(this), node, narrowed_range);
        } else if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
            {
                rt::large_temp!(t_3, StdoutStream);
                StdoutStream::ctor(t_3.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_Range_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87c52(
                            op_shl_StdoutStream_Range_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                                    op_shl_StdoutStream_PrintNodeBrief_0(
                                        op_shl_StdoutStream_u32_0(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_ef8c4(
                                                t_3.live(),
                                                c"[ranges] Failed narrowing update in Block b".as_ptr()
                                                    as *const [i8; 44],
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        &PrintNodeBrief::new(&raw const (*node).base.base),
                                    ),
                                    c", from: ".as_ptr() as *const [i8; 9],
                                ),
                                current_range,
                            ),
                            c", to: ".as_ptr() as *const [i8; 7],
                        ),
                        &raw const narrowed_range,
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
    }

    #[inline]
    pub unsafe fn AddLessEqualConstraint(
        this: *mut Self,
        block: *mut BasicBlock,
        mut lhs: *mut ValueNode,
        mut rhs: *mut ValueNode,
    ) {
        ThreadedListBase_LessEqualConstraint_EmptyBase::Add(
            (*this).less_equals_.op_index(BasicBlock::id(block) as usize),
            Zone::New_19a7(Self::zone(this), &raw mut lhs, &raw mut rhs),
        );
    }

    #[inline]
    pub unsafe fn IsLessEqualConstraint(
        this: *mut Self,
        block: *mut BasicBlock,
        lhs: *mut ValueNode,
        rhs: *mut ValueNode,
    ) -> bool {
        if !Self::IsBlockTracked(this, block) {
            return false;
        }
        let range_1: *mut ThreadedListBase_LessEqualConstraint_EmptyBase =
            (*this).less_equals_.op_index(BasicBlock::id(block) as usize);
        let mut begin_1 = ThreadedListBase_LessEqualConstraint_EmptyBase::begin(range_1);
        let end_1 = ThreadedListBase_LessEqualConstraint_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let constraint = *ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            if LessEqualConstraint::is(constraint, lhs, rhs) {
                return true;
            }
            ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
        }
        false
    }

    // The graph optimizer that consumes these ranges can splice in new basic
    // blocks (e.g. when expanding a node into a subgraph). Since range analysis
    // does not run again over those blocks, they fall outside the analyzed id
    // range and have no recorded ranges. Such untracked blocks are handled
    // conservatively by returning the widest possible (static) range for their
    // nodes.
    #[inline]
    pub unsafe fn IsBlockTracked(this: *const Self, block: *mut BasicBlock) -> bool {
        BasicBlock::id(block) < (*this).block_states_.size() as u32
    }
}

// A block's RangeMap is first copied from a predecessor (kInitialized),
// then also holds the block's own Phis and definitions (kProcessed).
pub type NodeRanges_BlockState = u8;
pub mod node_ranges_block_state {
    pub const kUninitialized: u8 = 0;
    pub const kInitialized: u8 = 1;
    pub const kProcessed: u8 = 2;
}

impl NodeRanges {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { Graph::zone((*this).graph_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeProcessor {
    pub ranges_: *mut NodeRanges,
    pub current_block_: *mut BasicBlock,
    pub is_done_: bool,
}

impl RangeProcessor {
    #[inline]
    pub unsafe fn new(node_ranges: *mut NodeRanges) -> Self {
        Self { ranges_: node_ranges, current_block_: std::ptr::null_mut::<BasicBlock>(), is_done_: false }
    }

    #[inline]
    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) { (*this).is_done_ = true; }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        (*this).current_block_ = block;
        NodeRanges::MarkBlockProcessed((*this).ranges_, block);
        if BasicBlock::has_phi(block) {
            Self::ProcessPhis(this, block);
            if BasicBlock::is_loop(block) {
                // Resumable loop headers might not have a live forward predecessor:
                // that part of the code might be dead even though the loop is still
                // reachable via a resume point. Make sure we initialize phis in such
                // case. If the loop has a live predecessor, ProcessPhis is called
                // above, and this code is a no-op.
                Self::InitializeLoopPhisIfMissing(this, block);
            }
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, mut block: *mut BasicBlock) -> BlockProcessResult {
        let control = NodeBase::TryCast_JumpLoop(BasicBlock::control_node(block) as *mut NodeBase);
        if !control.is_null() {
            if !Self::ProcessLoopPhisBackedge(
                this,
                UnconditionalControlNode::target(&raw const (*control).base.base.base.base),
                block,
            ) {
                // We didn't reach a fixpoint for this loop, try this loop header
                // again.
                (*this).is_done_ = false;
            }
        } else {
            let unconditional =
                NodeBase::TryCast_UnconditionalControlNode(BasicBlock::control_node(block) as *mut NodeBase);
            if !unconditional.is_null() {
                let succ = UnconditionalControlNode::target(unconditional);
                // Resume edges into a resumable loop bypass its forward predecessor.
                if !(BasicBlock::is_loop(succ)
                    && MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(succ)))
                {
                    NodeRanges::Join((*this).ranges_, succ, block);
                }
            } else {
                BasicBlock::maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_17945(
                    block,
                    &mut RangeProcessor_PostProcessBasicBlock_Lambda { this_: this, block: &raw mut block },
                );
            }
        }
        block_process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeProcessor_PostProcessBasicBlock_Lambda {
    pub this_: *mut RangeProcessor,
    pub block: *mut *mut BasicBlock,
}

impl RangeProcessor_PostProcessBasicBlock_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, succ: *mut BasicBlock) {
        NodeRanges::Join((*(*this).this_).ranges_, succ, *(*this).block);
        RangeProcessor::ProcessNodeBase((*this).this_, BasicBlock::control_node(*(*this).block), succ);
    }
}

impl RangeProcessor {
    #[inline]
    pub unsafe fn Process_UnsafeSmiUntag_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiUntag,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base,
            Range::Intersect(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)),
                Range::Smi(),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiUntag_ptr(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base,
            Range::Intersect(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)),
                Range::Smi(),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32_ptr(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base,
            Range::Intersect(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)),
                Range::Smi(),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Increment_ptr(
        this: *mut Self,
        node: *mut Int32Increment,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateTruncatingInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Add(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Range::new(1),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32IncrementWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Add(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Range::new(1),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut Int32Add, p2: *const ProcessingState) -> ProcessResult {
        Self::UnionUpdateTruncatingInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Add(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Add(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Decrement_ptr(
        this: *mut Self,
        node: *mut Int32Decrement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateTruncatingInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Sub(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Range::new(1),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DecrementWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Sub(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Range::new(1),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Subtract_ptr(
        this: *mut Self,
        node: *mut Int32Subtract,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateTruncatingInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Sub(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Sub(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Add_ptr(
        this: *mut Self,
        node: *mut Float64Add,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Add(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd_ptr(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Add(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract_ptr(
        this: *mut Self,
        node: *mut Float64Subtract,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Sub(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply_ptr(
        this: *mut Self,
        node: *mut Float64Multiply,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Mul(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Multiply_ptr(
        this: *mut Self,
        node: *mut Int32Multiply,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateTruncatingInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Mul(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Mul(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ModulusWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Mod(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::BitwiseAnd(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::BitwiseOr(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::BitwiseXor(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft_ptr(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::ShiftLeft(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight_ptr(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::ShiftRight(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical_ptr(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateUint32(
            this,
            &raw mut (*node).base.base.base.base,
            Range::ShiftRightLogical(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringPrototypeCharCodeOrCodePointAt_ptr(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base,
            if BuiltinStringPrototypeCharCodeOrCodePointAt::mode(node) as i32
                == BuiltinStringPrototypeCharCodeOrCodePointAt::kCharCodeAt as i32
            {
                Range::new_isize(0, String_::kMaxUtf16CodeUnit as isize)
            } else {
                Range::new_isize(0, String_::kMaxCodePoint as isize)
            },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateUint32(
            this,
            node as *mut ValueNode,
            Self::UnsignedTypedArrayElementRange(LoadUnsignedIntTypedArrayElement::elements_kind(node)),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntConstantTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateUint32(
            this,
            &raw mut (*node).base.base.base.base,
            Self::UnsignedTypedArrayElementRange(LoadUnsignedIntConstantTypedArrayElement::elements_kind(node)),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField_ptr(
        this: *mut Self,
        node: *mut LoadTaggedField,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if LoadTaggedField::type_(node) == node_type::kSmi {
            Self::UnionUpdate(
                this,
                node as *mut ValueNode,
                if LoadTaggedField::is_array_length(node) == is_array_length::kYes {
                    Range::NonNegativeSmi()
                } else {
                    Range::Smi()
                },
            );
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if LoadFixedArrayElement::load_type(node) == load_type::kSmi {
            Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Smi());
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Abort(this: *mut Self, node: *mut Abort, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocateElementsArray(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocationBlock(
        this: *mut Self,
        node: *mut AllocationBlock,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsElements(
        this: *mut Self,
        node: *mut ArgumentsElements,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsLength(
        this: *mut Self,
        node: *mut ArgumentsLength,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertEscapeAnalysisElided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertInt32(
        this: *mut Self,
        node: *mut AssertInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertPeeled(
        this: *mut Self,
        node: *mut AssertPeeled,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeFloat64(
        this: *mut Self,
        node: *mut AssertRangeFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeInt32(
        this: *mut Self,
        node: *mut AssertRangeInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeMap(
        this: *mut Self,
        node: *mut AssumeMap,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeType(
        this: *mut Self,
        node: *mut AssumeType,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare(
        this: *mut Self,
        node: *mut BigIntCompare,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntNegate(
        this: *mut Self,
        node: *mut BigIntNegate,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64Compare(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsHole,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_fdb7(
        this: *mut Self,
        node: *mut BranchIfHoleyFloat64ToBooleanTrue,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32BitwiseAndNonZero(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32Compare(
        this: *mut Self,
        node: *mut BranchIfInt32Compare,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfIntPtrToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfJSReceiver(
        this: *mut Self,
        node: *mut BranchIfJSReceiver,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfReferenceEqual(
        this: *mut Self,
        node: *mut BranchIfReferenceEqual,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfRootConstant(
        this: *mut Self,
        node: *mut BranchIfRootConstant,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfSmi(
        this: *mut Self,
        node: *mut BranchIfSmi,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfTypedArrayBounds(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUint32Compare(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndefinedOrNull(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndetectable(
        this: *mut Self,
        node: *mut BranchIfUndetectable,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Call(this: *mut Self, node: *mut Call, p2: *const ProcessingState) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler =
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(&raw mut (*node).base.base));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin(
        this: *mut Self,
        node: *mut CallBuiltin,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler =
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(&raw mut (*node).base.base));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallForwardVarargs(
        this: *mut Self,
        node: *mut CallForwardVarargs,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler =
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(&raw mut (*node).base.base));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownApiFunction(
        this: *mut Self,
        node: *mut CallKnownApiFunction,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownBuiltin(
        this: *mut Self,
        node: *mut CallKnownBuiltin,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler =
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(&raw mut (*node).base.base));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownJSFunction(
        this: *mut Self,
        node: *mut CallKnownJSFunction,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler =
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(&raw mut (*node).base.base));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallRuntime(
        this: *mut Self,
        node: *mut CallRuntime,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler =
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(&raw mut (*node).base.base));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallSelf(this: *mut Self, node: *mut CallSelf, p2: *const ProcessingState) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler =
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(&raw mut (*node).base.base));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithArrayLike(
        this: *mut Self,
        node: *mut CallWithArrayLike,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithSpread(
        this: *mut Self,
        node: *mut CallWithSpread,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeIntPtrToFloat64(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckConstructResult(
        this: *mut Self,
        node: *mut CheckConstructResult,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDerivedConstructResult(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDetectableCallable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDynamicValue(
        this: *mut Self,
        node: *mut CheckDynamicValue,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckFloat64IsSmi,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64SameValue(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHeapObject(
        this: *mut Self,
        node: *mut CheckHeapObject,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_f682(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHomomorphicMap(
        this: *mut Self,
        node: *mut CheckHomomorphicMap,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInstanceType(
        this: *mut Self,
        node: *mut CheckInstanceType,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32IsSmi(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckIntPtrIsSmi(
        this: *mut Self,
        node: *mut CheckIntPtrIsSmi,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSDataViewBounds(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaglevType(
        this: *mut Self,
        node: *mut CheckMaglevType,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaps(
        this: *mut Self,
        node: *mut CheckMaps,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotHole(
        this: *mut Self,
        node: *mut CheckNotHole,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotUndefined(
        this: *mut Self,
        node: *mut CheckNotUndefined,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNumber(
        this: *mut Self,
        node: *mut CheckNumber,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSmi(this: *mut Self, node: *mut CheckSmi, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckString(
        this: *mut Self,
        node: *mut CheckString,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol(
        this: *mut Self,
        node: *mut CheckSymbol,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayBounds(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayValid(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckUint32IsSmi(
        this: *mut Self,
        node: *mut CheckUint32IsSmi,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValue(
        this: *mut Self,
        node: *mut CheckValue,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsInt32(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_d298(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInt32ToUint32(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToInt32(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToUint32(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_fe97(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_c822(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToInt32(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiDecrement(
        this: *mut Self,
        node: *mut CheckedSmiDecrement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiIncrement(
        this: *mut Self,
        node: *mut CheckedSmiIncrement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagInt32(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagIntPtr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagUint32(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedUint32ToInt32(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckpointedJump(
        this: *mut Self,
        node: *mut CheckpointedJump,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConsStringMap(
        this: *mut Self,
        node: *mut ConsStringMap,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstantGapMove(
        this: *mut Self,
        node: *mut ConstantGapMove,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Construct(
        this: *mut Self,
        node: *mut Construct,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructForwardVarargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler =
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(&raw mut (*node).base.base));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructWithSpread(
        this: *mut Self,
        node: *mut ConstructWithSpread,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertHoleToUndefined(
        this: *mut Self,
        node: *mut ConvertHoleToUndefined,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertReceiver(
        this: *mut Self,
        node: *mut ConvertReceiver,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateArrayLiteral(
        this: *mut Self,
        node: *mut CreateArrayLiteral,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateClosure(
        this: *mut Self,
        node: *mut CreateClosure,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFastArrayElements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFunctionContext(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateObjectLiteral(
        this: *mut Self,
        node: *mut CreateObjectLiteral,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateRegExpLiteral(
        this: *mut Self,
        node: *mut CreateRegExpLiteral,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowArrayLiteral(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowObjectLiteral(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Dead(this: *mut Self, node: *mut Dead, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeadValue(
        this: *mut Self,
        node: *mut DeadValue,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DebugBreak(
        this: *mut Self,
        node: *mut DebugBreak,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineKeyedOwnGeneric(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineNamedOwnGeneric(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeleteProperty(
        this: *mut Self,
        node: *mut DeleteProperty,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler =
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(&raw mut (*node).base.base));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Deopt(this: *mut Self, node: *mut Deopt, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ExtendPropertiesBackingStore(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FastCreateClosure(
        this: *mut Self,
        node: *mut FastCreateClosure,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Abs(
        this: *mut Self,
        node: *mut Float64Abs,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Compare(
        this: *mut Self,
        node: *mut Float64Compare,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Constant(
        this: *mut Self,
        node: *mut Float64Constant,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64CountLeadingZeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Divide(
        this: *mut Self,
        node: *mut Float64Divide,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Exponentiate(
        this: *mut Self,
        node: *mut Float64Exponentiate,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Max(
        this: *mut Self,
        node: *mut Float64Max,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Min(
        this: *mut Self,
        node: *mut Float64Min,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Modulus(
        this: *mut Self,
        node: *mut Float64Modulus,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Negate(
        this: *mut Self,
        node: *mut Float64Negate,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Round(
        this: *mut Self,
        node: *mut Float64Round,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64RoundToFloat32(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SameValue(
        this: *mut Self,
        node: *mut Float64SameValue,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Sqrt(
        this: *mut Self,
        node: *mut Float64Sqrt,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToBoolean(
        this: *mut Self,
        node: *mut Float64ToBoolean,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToString(
        this: *mut Self,
        node: *mut Float64ToString,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged(
        this: *mut Self,
        node: *mut Float64ToTagged,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToUint8Clamped(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInNext(
        this: *mut Self,
        node: *mut ForInNext,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInPrepare(
        this: *mut Self,
        node: *mut ForInPrepare,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FulfillPromise(
        this: *mut Self,
        node: *mut FulfillPromise,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FunctionEntryStackCheck(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GapMove(this: *mut Self, node: *mut GapMove, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorRestoreRegister(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorStore(
        this: *mut Self,
        node: *mut GeneratorStore,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericAdd(
        this: *mut Self,
        node: *mut GenericAdd,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseAnd(
        this: *mut Self,
        node: *mut GenericBitwiseAnd,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseNot(
        this: *mut Self,
        node: *mut GenericBitwiseNot,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseOr(
        this: *mut Self,
        node: *mut GenericBitwiseOr,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseXor(
        this: *mut Self,
        node: *mut GenericBitwiseXor,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDecrement(
        this: *mut Self,
        node: *mut GenericDecrement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDivide(
        this: *mut Self,
        node: *mut GenericDivide,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericEqual(
        this: *mut Self,
        node: *mut GenericEqual,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericExponentiate(
        this: *mut Self,
        node: *mut GenericExponentiate,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThan(
        this: *mut Self,
        node: *mut GenericGreaterThan,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThanOrEqual(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericIncrement(
        this: *mut Self,
        node: *mut GenericIncrement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThan(
        this: *mut Self,
        node: *mut GenericLessThan,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThanOrEqual(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericModulus(
        this: *mut Self,
        node: *mut GenericModulus,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericMultiply(
        this: *mut Self,
        node: *mut GenericMultiply,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericNegate(
        this: *mut Self,
        node: *mut GenericNegate,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftLeft(
        this: *mut Self,
        node: *mut GenericShiftLeft,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRight(
        this: *mut Self,
        node: *mut GenericShiftRight,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRightLogical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericStrictEqual(
        this: *mut Self,
        node: *mut GenericStrictEqual,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericSubtract(
        this: *mut Self,
        node: *mut GenericSubtract,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_d8ff(
        this: *mut Self,
        node: *mut GetContinuationPreservedEmbedderData,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetIterator(
        this: *mut Self,
        node: *mut GetIterator,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler =
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(&raw mut (*node).base.base));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetKeyedGeneric(
        this: *mut Self,
        node: *mut GetKeyedGeneric,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetSecondReturnedValue(
        this: *mut Self,
        node: *mut GetSecondReturnedValue,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetTemplateObject(
        this: *mut Self,
        node: *mut GetTemplateObject,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HandleNoHeapWritesInterrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HasInPrototypeChain(
        this: *mut Self,
        node: *mut HasInPrototypeChain,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HeapConstant(
        this: *mut Self,
        node: *mut HeapConstant,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64Constant(
        this: *mut Self,
        node: *mut HoleyFloat64Constant,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Identity(this: *mut Self, node: *mut Identity, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InitialValue(
        this: *mut Self,
        node: *mut InitialValue,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InlinedAllocation(
        this: *mut Self,
        node: *mut InlinedAllocation,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AbsWithOverflow(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseNot(
        this: *mut Self,
        node: *mut Int32BitwiseNot,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Compare(
        this: *mut Self,
        node: *mut Int32Compare,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Constant(
        this: *mut Self,
        node: *mut Int32Constant,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32CountLeadingZeros(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Divide(
        this: *mut Self,
        node: *mut Int32Divide,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyOverflownBits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32NegateWithOverflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToBoolean(
        this: *mut Self,
        node: *mut Int32ToBoolean,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber(
        this: *mut Self,
        node: *mut Int32ToNumber,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToString(
        this: *mut Self,
        node: *mut Int32ToString,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToUint8Clamped(
        this: *mut Self,
        node: *mut Int32ToUint8Clamped,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrConstant(
        this: *mut Self,
        node: *mut IntPtrConstant,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToBoolean(
        this: *mut Self,
        node: *mut IntPtrToBoolean,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToNumber(
        this: *mut Self,
        node: *mut IntPtrToNumber,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Jump(this: *mut Self, node: *mut Jump, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_JumpLoop(this: *mut Self, node: *mut JumpLoop, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot(
        this: *mut Self,
        node: *mut LoadContextSlot,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlotNoCells(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewByteLength(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewDataPointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDictionaryField(
        this: *mut Self,
        node: *mut LoadDictionaryField,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_4acd(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleDataViewElement(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadEnumCacheLength(
        this: *mut Self,
        node: *mut LoadEnumCacheLength,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFloat64(
        this: *mut Self,
        node: *mut LoadFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadGlobal(
        this: *mut Self,
        node: *mut LoadGlobal,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadHoleyFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32(
        this: *mut Self,
        node: *mut LoadInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, node as *mut ValueNode, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32DataViewElement(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedFromSuperGeneric(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedGeneric(
        this: *mut Self,
        node: *mut LoadNamedGeneric,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_0302(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, node as *mut ValueNode, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedFieldByFieldIndex(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTypedArrayLength(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUint32DataViewElement(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LogicalNot(
        this: *mut Self,
        node: *mut LogicalNot,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MajorGCForCompilerTesting(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGet(
        this: *mut Self,
        node: *mut MapPrototypeGet,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGetInt32Key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NewConsString(
        this: *mut Self,
        node: *mut NewConsString,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NumberToString(
        this: *mut Self,
        node: *mut NumberToString,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ObjectIsArray(
        this: *mut Self,
        node: *mut ObjectIsArray,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Phi(this: *mut Self, node: *mut Phi, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ProcessWasmArgument(
        this: *mut Self,
        node: *mut ProcessWasmArgument,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForReturn(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RegisterInput(
        this: *mut Self,
        node: *mut RegisterInput,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RestLength(
        this: *mut Self,
        node: *mut RestLength,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Retain(this: *mut Self, node: *mut Retain, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Return(this: *mut Self, node: *mut Return, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue(
        this: *mut Self,
        node: *mut ReturnedValue,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RootConstant(
        this: *mut Self,
        node: *mut RootConstant,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_8642(
        this: *mut Self,
        node: *mut SetContinuationPreservedEmbedderData,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetKeyedGeneric(
        this: *mut Self,
        node: *mut SetKeyedGeneric,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetNamedGeneric(
        this: *mut Self,
        node: *mut SetNamedGeneric,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPendingMessage(
        this: *mut Self,
        node: *mut SetPendingMessage,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPrototypeHas(
        this: *mut Self,
        node: *mut SetPrototypeHas,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiConstant(
        this: *mut Self,
        node: *mut SmiConstant,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiToString(
        this: *mut Self,
        node: *mut SmiToString,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_51a9(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleDataViewElement(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_7c09(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_10c7(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayHole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_a392(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64(
        this: *mut Self,
        node: *mut StoreFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64ContextCell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreGlobal(
        this: *mut Self,
        node: *mut StoreGlobal,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInArrayLiteralGeneric(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32(
        this: *mut Self,
        node: *mut StoreInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32ContextCell(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32DataViewElement(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_b012(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreIntTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreMap(this: *mut Self, node: *mut StoreMap, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_8aaf(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringAt(this: *mut Self, node: *mut StringAt, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringConcat(
        this: *mut Self,
        node: *mut StringConcat,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringEqual(
        this: *mut Self,
        node: *mut StringEqual,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringIndexOf(
        this: *mut Self,
        node: *mut StringIndexOf,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLength(
        this: *mut Self,
        node: *mut StringLength,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLocaleCompareIntl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSlice(
        this: *mut Self,
        node: *mut StringSlice,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSubstring(
        this: *mut Self,
        node: *mut StringSubstring,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Switch(this: *mut Self, node: *mut Switch, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedCountLeadingZeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedEqual(
        this: *mut Self,
        node: *mut TaggedEqual,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedIndexConstant(
        this: *mut Self,
        node: *mut TaggedIndexConstant,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedNotEqual(
        this: *mut Self,
        node: *mut TaggedNotEqual,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestInstanceOf(
        this: *mut Self,
        node: *mut TestInstanceOf,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestTypeOf(
        this: *mut Self,
        node: *mut TestTypeOf,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestUndetectable(
        this: *mut Self,
        node: *mut TestUndetectable,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Throw(this: *mut Self, node: *mut Throw, p2: *const ProcessingState) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotCallable(
        this: *mut Self,
        node: *mut ThrowIfNotCallable,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotSuperConstructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_440e(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperNotCalledIfTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBoolean(
        this: *mut Self,
        node: *mut ToBoolean,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBooleanLogicalNot(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToName(this: *mut Self, node: *mut ToName, p2: *const ProcessingState) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToNumberOrNumeric(
        this: *mut Self,
        node: *mut ToNumberOrNumeric,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler =
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(&raw mut (*node).base.base));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToObject(this: *mut Self, node: *mut ToObject, p2: *const ProcessingState) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToString(this: *mut Self, node: *mut ToString, p2: *const ProcessingState) -> ProcessResult {
        let info = NodeBase::exception_handler_info(&raw mut (*node).base.base.base.base.base.base);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(
                &raw mut (*node).base.base.base.base.base.base,
            ));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Trap(this: *mut Self, node: *mut Trap, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_4fc4(
        this: *mut Self,
        node: *mut TruncateCheckedNumberAsSafeIntToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_8def(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, node as *mut ValueNode, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_356f(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateUint32ToInt32(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_e174(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_18db(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, node as *mut ValueNode, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TrustedConstant(
        this: *mut Self,
        node: *mut TrustedConstant,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TurbofanStaticAssert(
        this: *mut Self,
        node: *mut TurbofanStaticAssert,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32Constant(
        this: *mut Self,
        node: *mut Uint32Constant,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToNumber(
        this: *mut Self,
        node: *mut Uint32ToNumber,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToUint8Clamped(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeInt32ToUint32(
        this: *mut Self,
        node: *mut UnsafeInt32ToUint32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_aa69(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagInt32(
        this: *mut Self,
        node: *mut UnsafeSmiTagInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagIntPtr(
        this: *mut Self,
        node: *mut UnsafeSmiTagIntPtr,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagUint32(
        this: *mut Self,
        node: *mut UnsafeSmiTagUint32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnwrapStringWrapper(
        this: *mut Self,
        node: *mut UnwrapStringWrapper,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UpdateJSArrayLength(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_VirtualObject(
        this: *mut Self,
        node: *mut VirtualObject,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_WeakMapPrototypeGet(
        this: *mut Self,
        node: *mut WeakMapPrototypeGet,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessControlNodeFor(this: *mut Self, node: *mut BranchIfInt32Compare, succ: *mut BasicBlock) {
        let lhs = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        let rhs = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1);
        let lhs_range = Self::Get(this, lhs);
        let rhs_range = Self::Get(this, rhs);
        match BranchIfInt32Compare::operation(node) {
            operation::kLessThan => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainLessThan(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainGreaterThan(rhs_range, lhs_range),
                    );
                } else {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainGreaterThanOrEqual(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainLessThanOrEqual(rhs_range, lhs_range),
                    );
                }
            }
            operation::kLessThanOrEqual => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainLessThanOrEqual(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainGreaterThanOrEqual(rhs_range, lhs_range),
                    );
                } else {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainGreaterThan(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainLessThan(rhs_range, lhs_range),
                    );
                }
            }
            operation::kGreaterThan => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainGreaterThan(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainLessThan(rhs_range, lhs_range),
                    );
                } else {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainLessThanOrEqual(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainGreaterThanOrEqual(rhs_range, lhs_range),
                    );
                }
            }
            operation::kGreaterThanOrEqual => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainGreaterThanOrEqual(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainLessThanOrEqual(rhs_range, lhs_range),
                    );
                } else {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainLessThan(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainGreaterThan(rhs_range, lhs_range),
                    );
                }
            }
            operation::kEqual | operation::kStrictEqual => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    let eq = Range::Intersect(lhs_range, rhs_range);
                    NodeRanges::NarrowUpdate((*this).ranges_, succ, lhs, eq);
                    NodeRanges::NarrowUpdate((*this).ranges_, succ, rhs, eq);
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        if BranchIfInt32Compare::operation(node) == operation::kLessThan
            && BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ
        {
            NodeRanges::AddLessEqualConstraint((*this).ranges_, succ, lhs, rhs);
        }
    }

    #[inline]
    pub unsafe fn ProcessNodeBase(this: *mut Self, node: *mut ControlNode, succ: *mut BasicBlock) {
        match NodeBase::opcode(node as *const NodeBase) {
            opcode::kAbort => {}
            opcode::kReturn => {}
            opcode::kDeopt => {}
            opcode::kThrow => {}
            opcode::kSwitch => {}
            opcode::kBranchIfSmi => {}
            opcode::kBranchIfRootConstant => {}
            opcode::kBranchIfToBooleanTrue => {}
            opcode::kBranchIfInt32ToBooleanTrue => {}
            opcode::kBranchIfInt32BitwiseAndNonZero => {}
            opcode::kBranchIfIntPtrToBooleanTrue => {}
            opcode::kBranchIfFloat64ToBooleanTrue => {}
            opcode::kBranchIfHoleyFloat64ToBooleanTrue => {}
            opcode::kBranchIfFloat64IsHole => {}
            opcode::kBranchIfFloat64IsUndefinedOrHole => {}
            opcode::kBranchIfReferenceEqual => {}
            opcode::kBranchIfInt32Compare => {
                Self::ProcessControlNodeFor(this, NodeBase::Cast_BranchIfInt32Compare(node as *mut NodeBase), succ);
            }
            opcode::kBranchIfUint32Compare => {}
            opcode::kBranchIfFloat64Compare => {}
            opcode::kBranchIfUndefinedOrNull => {}
            opcode::kBranchIfUndetectable => {}
            opcode::kBranchIfJSReceiver => {}
            opcode::kBranchIfTypedArrayBounds => {}
            opcode::kJump => {}
            opcode::kCheckpointedJump => {}
            opcode::kJumpLoop => {}
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn is_done(this: *const Self) -> bool { (*this).is_done_ }

    #[inline]
    pub unsafe fn Get(this: *mut Self, node: *mut ValueNode) -> Range {
        NodeRanges::Get((*this).ranges_, (*this).current_block_, node)
    }

    #[inline]
    pub unsafe fn UnionUpdate(this: *mut Self, node: *mut ValueNode, range: Range) {
        NodeRanges::UnionUpdate((*this).ranges_, (*this).current_block_, node, range);
    }

    #[inline]
    pub unsafe fn UnionUpdateInt32(this: *mut Self, node: *mut ValueNode, range: Range) {
        NodeRanges::UnionUpdate((*this).ranges_, (*this).current_block_, node, Range::Intersect(Range::Int32(), range));
    }

    #[inline]
    pub unsafe fn UnionUpdateTruncatingInt32(this: *mut Self, node: *mut ValueNode, range: Range) {
        NodeRanges::UnionUpdate(
            (*this).ranges_,
            (*this).current_block_,
            node,
            if range.IsInt32() { range } else { Range::Int32() },
        );
    }

    #[inline]
    pub unsafe fn UnsignedTypedArrayElementRange(kind: ElementsKind) -> Range {
        match kind {
            UINT8_ELEMENTS | UINT8_CLAMPED_ELEMENTS => Range::new_isize(0, kMaxUInt8 as isize),
            UINT16_ELEMENTS => Range::new_isize(0, kMaxUInt16 as isize),
            _ => Range::Uint32(),
        }
    }

    #[inline]
    pub unsafe fn UnionUpdateUint32(this: *mut Self, node: *mut ValueNode, range: Range) {
        NodeRanges::UnionUpdate(
            (*this).ranges_,
            (*this).current_block_,
            node,
            Range::Intersect(Range::Uint32(), range),
        );
    }

    #[inline]
    pub unsafe fn ProcessPhis(this: *mut Self, block: *mut BasicBlock) {
        let pred_count: i32 = if BasicBlock::is_loop(block) {
            BasicBlock::predecessor_count(block).wrapping_sub(1)
        } else {
            BasicBlock::predecessor_count(block)
        };
        let range_1: *mut ThreadedListBase_Phi_EmptyBase = BasicBlock::phis(block);
        let mut begin_1 = ThreadedListBase_Phi_EmptyBase::begin(range_1);
        let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            // Union all inputs first, so the phi is inserted only once.
            let mut phi_range = optional_Range::new();
            for i in 0..pred_count {
                let pred = BasicBlock::predecessor_at(block, i);
                if !NodeRanges::IsInitialized((*this).ranges_, pred) {
                    continue;
                }
                let mut input_range =
                    NodeRanges::Get((*this).ranges_, pred, NodeBase::input_node(&raw mut (*phi).base.base, i));
                if ValueNode::is_int32(phi as *const ValueNode) {
                    // Since phi representation selector promoted this phi to Int32,
                    // take its range into consideration.
                    input_range = Range::Intersect(Range::Int32(), input_range);
                }
                optional_Range::op_assign_Range_0(
                    &raw mut phi_range,
                    if optional_Range::to_bool(&raw const phi_range) {
                        Range::Union(*optional_Range::op_deref(&raw mut phi_range), input_range)
                    } else {
                        input_range
                    },
                );
            }
            if optional_Range::to_bool(&raw const phi_range) {
                NodeRanges::UnionUpdate(
                    (*this).ranges_,
                    block,
                    phi as *mut ValueNode,
                    *optional_Range::op_deref(&raw mut phi_range),
                );
            }
            ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn InitializeLoopPhisIfMissing(this: *mut Self, block: *mut BasicBlock) {
        if !BasicBlock::has_phi(block) {
            return;
        }
        let range_1: *mut ThreadedListBase_Phi_EmptyBase = BasicBlock::phis(block);
        let mut begin_1 = ThreadedListBase_Phi_EmptyBase::begin(range_1);
        let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            NodeRanges::InitializeRangeIfMissing(
                (*this).ranges_,
                block,
                phi as *mut ValueNode,
                if ValueNode::is_int32(phi as *const ValueNode) { Range::Int32() } else { Range::All() },
            );
            ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    // Returns true if the loop reach a fixpoint.
    #[inline]
    pub unsafe fn ProcessLoopPhisBackedge(
        this: *mut Self,
        block: *mut BasicBlock,
        backedge_pred: *mut BasicBlock,
    ) -> bool {
        if !BasicBlock::has_phi(block) {
            return true;
        }
        if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_u32_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70(
                            t_1.live(),
                            c"[ranges] >>>> Processing backedges for Block b".as_ptr() as *const [i8; 47],
                        ),
                        BasicBlock::id(block),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        let mut is_done: bool = true;
        let range_1: *mut ThreadedListBase_Phi_EmptyBase = BasicBlock::phis(block);
        let mut begin_1 = ThreadedListBase_Phi_EmptyBase::begin(range_1);
        let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            let range = NodeRanges::Get((*this).ranges_, block, phi as *mut ValueNode);
            let backedge = NodeRanges::Get((*this).ranges_, backedge_pred, Phi::backedge(phi));
            let mut widened = Range::Widen(range, backedge);
            if ValueNode::is_int32(phi as *const ValueNode) {
                // Since phi representation selector promoted this phi to Int32,
                // take its range into consideration when widening.
                widened = Range::Intersect(Range::Int32(), widened);
            }
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::large_temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                    t_2.live(),
                                    c"[ranges] Processing ".as_ptr() as *const [i8; 21],
                                ),
                                &PrintNodeBrief::new(&raw const (*phi).base.base),
                            ),
                            c":".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::large_temp!(t_3, StdoutStream);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2eb80(
                                t_3.live(),
                                c"[ranges]     before = ".as_ptr() as *const [i8; 23],
                            ),
                            &raw const range,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::large_temp!(t_4, StdoutStream);
                    StdoutStream::ctor(t_4.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2eb80(
                                t_4.live(),
                                c"[ranges]     new    = ".as_ptr() as *const [i8; 23],
                            ),
                            &raw const backedge,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::large_temp!(t_5, StdoutStream);
                    StdoutStream::ctor(t_5.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2eb80(
                                t_5.live(),
                                c"[ranges]     widen  = ".as_ptr() as *const [i8; 23],
                            ),
                            &raw const widened,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            if !range.op_eq(widened) {
                if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                    {
                        rt::large_temp!(t_6, StdoutStream);
                        StdoutStream::ctor(t_6.p());
                        ostream::__Cr_op_shl_fn_54236(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_9addd(
                                t_6.live(),
                                c"[ranges] FIXPOINT NOT REACHED".as_ptr() as *const [i8; 30],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        )
                    };
                }
                is_done = false;
                NodeRanges::UnionUpdate((*this).ranges_, block, phi as *mut ValueNode, widened);
            }
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::large_temp!(t_7, StdoutStream);
                    StdoutStream::ctor(t_7.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_u32_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b573e(
                                t_7.live(),
                                c"[ranges] <<<< End of processing backedges for Block b".as_ptr() as *const [i8; 54],
                            ),
                            BasicBlock::id(block),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
        }
        is_done
    }
}

impl NodeRanges {
    #[inline]
    pub unsafe fn ProcessGraph(this: *mut Self) {
        // TODO(victorgomes): The first pass could be shared with another
        // optimization.
        let mut processor = GraphProcessor_RangeProcessor::new_NodeRanges_ref(this);
        while !RangeProcessor::is_done(GraphProcessor_RangeProcessor::node_processor(&raw mut processor)) {
            GraphProcessor_RangeProcessor::ProcessGraph(&raw mut processor, (*this).graph_);
        }
    }
}
