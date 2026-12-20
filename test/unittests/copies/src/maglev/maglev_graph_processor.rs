// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-processor.h

use crate::src::base::logging::V8_Fatal;
use crate::src::base::threaded_list::{ThreadedListBase_Phi_EmptyBase, ThreadedListBase_Phi_EmptyBase_Iterator_};
use crate::src::copies::base::iterator::{
    Reversed_ZoneVector_BasicBlock_ptr, base_Reversed_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_104_e8305,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    __Cr_op_ne_Node_ptr_ptr_Node_ptr_ptr_reverse_iterator_Node_ptr_ptr_ref_reverse_itera_9827b,
    __Cr_reverse_iterator_Node_ptr_ptr_c649c, op_ne_38e0, reverse_iterator_BasicBlock_ptr_ptr,
};
use crate::src::copies::lib::map::{
    __map_iterator_0f06, __map_iterator_24ac, __map_iterator_311d, __map_iterator_6750, __map_iterator_6a1d,
    __map_iterator_6d94, __map_iterator_7cb0, __map_iterator_8796, __map_iterator_8b3f, __map_iterator_9c8f,
    __map_iterator_d85a, map_HeapObjectRef_8da3, map_HeapObjectRef_9a85, map_RootIndex_a9c6, map_i32_5a35,
    map_i32_62c8, map_i32_ae10, map_isize_9533, map_u32_07c7, map_usize_1d63, map_usize_29e5, map_usize_4ac8,
    op_ne___map_iterator_0f06_ref, op_ne___map_iterator_24ac_ref, op_ne___map_iterator_311d_ref,
    op_ne___map_iterator_6750_ref, op_ne___map_iterator_6a1d_ref, op_ne___map_iterator_6d94_ref,
    op_ne___map_iterator_7cb0_ref, op_ne___map_iterator_8796_ref, op_ne___map_iterator_8b3f_ref,
    op_ne___map_iterator_9c8f_ref, op_ne___map_iterator_d85a_ref,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GetLocalHeapForSafepointPolling, NodeMultiProcessor, ProcessResult, block_process_result,
    process_result,
};
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertEscapeAnalysisElided,
    AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation,
    BigIntCompare, BigIntNegate, BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole,
    BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero,
    BranchIfInt32Compare, BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver,
    BranchIfReferenceEqual, BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds,
    BranchIfUint32Compare, BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
    BuiltinStringPrototypeCharCodeOrCodePointAt, Call, CallBuiltin, CallForwardVarargs, CallKnownApiFunction,
    CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike, CallWithSpread,
    ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64, ChangeIntPtrToFloat64,
    ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckCacheIndicesNotCleared, CheckConstructResult,
    CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi, CheckFloat64SameValue,
    CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined, CheckHomomorphicMap,
    CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi, CheckJSDataViewBounds,
    CheckJSReceiverOrNullOrUndefined, CheckMaglevType, CheckMaps, CheckMapsWithAlreadyLoadedMap,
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
    ConstructForwardVarargs, ConstructWithSpread, ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral,
    CreateClosure, CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral,
    CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak, DefineKeyedOwnGeneric,
    DefineNamedOwnGeneric, DeleteProperty, Deopt, EnsureWritableFastElements, ExtendPropertiesBackingStore,
    FastCreateClosure, Float64Abs, Float64Add, Float64Compare, Float64Constant, Float64CountLeadingZeros,
    Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min,
    Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32, Float64SameValue,
    Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString,
    Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare, FulfillPromise, FunctionEntryStackCheck, GapMove,
    GeneratorRestoreRegister, GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr,
    GenericBitwiseXor, GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan,
    GenericGreaterThanOrEqual, GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus,
    GenericMultiply, GenericNegate, GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual,
    GenericSubtract, GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue,
    GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation,
    Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr,
    Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow,
    Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow,
    Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft,
    Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber,
    Int32ToString, Int32ToUint8Clamped, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, Jump, JumpLoop,
    LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
    LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength,
    LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement,
    LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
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
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnsafeFloat64ToHoleyFloat64, UnsafeFloat64ToInt32,
    UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper,
    UpdateJSArrayLength, VirtualObject, WeakMapPrototypeGet, opcode,
};
use crate::src::zone::zone_containers::{
    ZoneMap_HeapObjectRef_9652, ZoneMap_HeapObjectRef_HeapConstant_ptr, ZoneMap_RootIndex_RootConstant_ptr,
    ZoneMap_i32_Int32Constant_ptr, ZoneMap_i32_SmiConstant_ptr, ZoneMap_i32_TaggedIndexConstant_ptr,
    ZoneMap_isize_IntPtrConstant_ptr, ZoneMap_u32_Uint32Constant_ptr, ZoneMap_usize_Float64Constant_ptr,
    ZoneMap_usize_HeapConstant_ptr, ZoneMap_usize_HoleyFloat64Constant_ptr,
};
use crate::test_::unittests::maglev::maglev_graph_processor_unittest::{FirstBackwardProcessor, SecondBackwardProcessor};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBackwardProcessor_ad07 {
    pub node_processor_: NodeMultiProcessor_eb94,
}

impl GraphBackwardProcessor_ad07 {
    #[inline]
    pub unsafe fn new_d26c(args: FirstBackwardProcessor, args_2: SecondBackwardProcessor) -> Self {
        Self { node_processor_: NodeMultiProcessor_eb94::new_SecondBackwardProcessor(args, args_2) }
    }

    #[inline]
    pub unsafe fn ProcessGraph(this: *mut Self, graph: *mut Graph) {
        let local_heap = GetLocalHeapForSafepointPolling(graph);
        NodeMultiProcessor_eb94::PreProcessGraph(&raw mut (*this).node_processor_, graph);
        let range_1 = Reversed_ZoneVector_BasicBlock_ptr(Graph::blocks(graph));
        let mut begin_1: reverse_iterator_BasicBlock_ptr_ptr = range_1.begin();
        let end_1: reverse_iterator_BasicBlock_ptr_ptr = range_1.end();
        while op_ne_38e0(begin_1, end_1) {
            'next: {
                let block = *begin_1.op_deref();
                if BasicBlock::is_dead(block) {
                    break 'next;
                }
                LocalHeap::Safepoint(local_heap);
                let preprocess_result =
                    NodeMultiProcessor_eb94::PreProcessBasicBlock(&raw mut (*this).node_processor_, block);
                match preprocess_result {
                    block_process_result::kContinue => {}
                    block_process_result::kSkip => break 'next,
                    block_process_result::kRevisitLoop => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
                let control_result = Self::ProcessNodeBase(this, BasicBlock::control_node(block) as *mut NodeBase);
                match control_result {
                    process_result::kContinue => {}
                    process_result::kAbort => return,
                    process_result::kRevisit | process_result::kRemove | process_result::kTruncateBlock => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
                let range_2 =
                    base_Reversed_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_104_e8305(BasicBlock::nodes(block));
                let mut begin_2: __Cr_reverse_iterator_Node_ptr_ptr_c649c = range_2.begin();
                let end_2: __Cr_reverse_iterator_Node_ptr_ptr_c649c = range_2.end();
                while __Cr_op_ne_Node_ptr_ptr_Node_ptr_ptr_reverse_iterator_Node_ptr_ptr_ref_reverse_itera_9827b(
                    begin_2, end_2,
                ) {
                    'next2: {
                        let node = *begin_2.op_deref();
                        if node.is_null() {
                            break 'next2;
                        }
                        LocalHeap::Safepoint(local_heap);
                        let result = Self::ProcessNodeBase(this, node as *mut NodeBase);
                        match result {
                            process_result::kContinue => {}
                            process_result::kAbort => return,
                            process_result::kRevisit | process_result::kRemove | process_result::kTruncateBlock => {
                                rt::fatal!(V8_Fatal, c"unreachable code");
                            }
                            _ => {}
                        }
                    }
                    __Cr_reverse_iterator_Node_ptr_ptr_c649c::op_inc(&raw mut begin_2);
                }
                if BasicBlock::has_phi(block) {
                    let phis: *mut ThreadedListBase_Phi_EmptyBase = BasicBlock::phis(block);
                    let mut it = ThreadedListBase_Phi_EmptyBase::begin(phis);
                    while !{
                        let a_1 = ThreadedListBase_Phi_EmptyBase::end(phis);
                        it.op_eq(a_1)
                    } {
                        let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut it);
                        let result = NodeMultiProcessor_eb94::Process_Phi(&raw mut (*this).node_processor_, phi);
                        match result {
                            process_result::kContinue => {
                                ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut it);
                            }
                            process_result::kRemove => {
                                it = ThreadedListBase_Phi_EmptyBase::RemoveAt(phis, it);
                            }
                            process_result::kAbort => return,
                            process_result::kTruncateBlock | process_result::kRevisit => {
                                rt::fatal!(V8_Fatal, c"unreachable code");
                            }
                            _ => {}
                        }
                    }
                }
                NodeMultiProcessor_eb94::PostProcessBasicBlock(&raw mut (*this).node_processor_, block);
            }
            reverse_iterator_BasicBlock_ptr_ptr::op_inc(&raw mut begin_1);
        }
        let process_constants = GraphBackwardProcessor_ad07_ProcessGraph_Lambda { this_: this };
        // LINT.IfChange(maglev_backward_constant_nodes)
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::call_bcd0(
            &raw const process_constants,
            Graph::heap_constants(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::call_5a07(&raw const process_constants, Graph::root(graph));
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::call_ZoneMap_i32_SmiConstant_ptr(
            &raw const process_constants,
            Graph::smi(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::call_3670(
            &raw const process_constants,
            Graph::tagged_index(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::call_ZoneMap_i32_Int32Constant_ptr(
            &raw const process_constants,
            Graph::int32(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::call_ZoneMap_u32_Uint32Constant_ptr(
            &raw const process_constants,
            Graph::uint32(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::call_ZoneMap_isize_IntPtrConstant_ptr(
            &raw const process_constants,
            Graph::intptr(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::call_e4b1(&raw const process_constants, Graph::float64(graph));
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::call_1883(
            &raw const process_constants,
            Graph::holey_float64(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::call_ZoneMap_usize_HeapConstant_ptr(
            &raw const process_constants,
            Graph::heap_number(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::call_ce1f(
            &raw const process_constants,
            Graph::trusted_constants(graph),
        );
        NodeMultiProcessor_eb94::PostProcessGraph(&raw mut (*this).node_processor_, graph);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBackwardProcessor_ad07_ProcessGraph_Lambda {
    pub this_: *mut GraphBackwardProcessor_ad07,
}

impl GraphBackwardProcessor_ad07_ProcessGraph_Lambda {
    #[inline]
    pub unsafe fn call_ZoneMap_i32_Int32Constant_ptr(this: *const Self, map: *mut ZoneMap_i32_Int32Constant_ptr) {
        let mut it = map_i32_ae10::begin(map as *mut map_i32_ae10);
        while op_ne___map_iterator_0f06_ref(it, map_i32_ae10::end(map as *mut map_i32_ae10)) {
            let result = NodeMultiProcessor_eb94::Process_Int32Constant(
                &raw mut (*(*this).this_).node_processor_,
                (*__map_iterator_0f06::op_arrow(&raw const it)).second,
            );
            match result {
                process_result::kContinue => {
                    __map_iterator_0f06::op_inc(&raw mut it);
                }
                process_result::kRemove => {
                    it = map_i32_ae10::erase(map as *mut map_i32_ae10, it);
                }
                process_result::kRevisit | process_result::kAbort | process_result::kTruncateBlock => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub unsafe fn call_ZoneMap_i32_SmiConstant_ptr(this: *const Self, map: *mut ZoneMap_i32_SmiConstant_ptr) {
        let mut it = map_i32_62c8::begin(map as *mut map_i32_62c8);
        while op_ne___map_iterator_9c8f_ref(it, map_i32_62c8::end(map as *mut map_i32_62c8)) {
            let result = NodeMultiProcessor_eb94::Process_SmiConstant(
                &raw mut (*(*this).this_).node_processor_,
                (*__map_iterator_9c8f::op_arrow(&raw const it)).second,
            );
            match result {
                process_result::kContinue => {
                    __map_iterator_9c8f::op_inc(&raw mut it);
                }
                process_result::kRemove => {
                    it = map_i32_62c8::erase(map as *mut map_i32_62c8, it);
                }
                process_result::kRevisit | process_result::kAbort | process_result::kTruncateBlock => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub unsafe fn call_3670(this: *const Self, map: *mut ZoneMap_i32_TaggedIndexConstant_ptr) {
        let mut it = map_i32_5a35::begin(map as *mut map_i32_5a35);
        while op_ne___map_iterator_6a1d_ref(it, map_i32_5a35::end(map as *mut map_i32_5a35)) {
            let result = NodeMultiProcessor_eb94::Process_TaggedIndexConstant(
                &raw mut (*(*this).this_).node_processor_,
                (*__map_iterator_6a1d::op_arrow(&raw const it)).second,
            );
            match result {
                process_result::kContinue => {
                    __map_iterator_6a1d::op_inc(&raw mut it);
                }
                process_result::kRemove => {
                    it = map_i32_5a35::erase(map as *mut map_i32_5a35, it);
                }
                process_result::kRevisit | process_result::kAbort | process_result::kTruncateBlock => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub unsafe fn call_ZoneMap_isize_IntPtrConstant_ptr(this: *const Self, map: *mut ZoneMap_isize_IntPtrConstant_ptr) {
        let mut it = map_isize_9533::begin(map as *mut map_isize_9533);
        while op_ne___map_iterator_8b3f_ref(it, map_isize_9533::end(map as *mut map_isize_9533)) {
            let result = NodeMultiProcessor_eb94::Process_IntPtrConstant(
                &raw mut (*(*this).this_).node_processor_,
                (*__map_iterator_8b3f::op_arrow(&raw const it)).second,
            );
            match result {
                process_result::kContinue => {
                    __map_iterator_8b3f::op_inc(&raw mut it);
                }
                process_result::kRemove => {
                    it = map_isize_9533::erase(map as *mut map_isize_9533, it);
                }
                process_result::kRevisit | process_result::kAbort | process_result::kTruncateBlock => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub unsafe fn call_ZoneMap_u32_Uint32Constant_ptr(this: *const Self, map: *mut ZoneMap_u32_Uint32Constant_ptr) {
        let mut it = map_u32_07c7::begin(map as *mut map_u32_07c7);
        while op_ne___map_iterator_6750_ref(it, map_u32_07c7::end(map as *mut map_u32_07c7)) {
            let result = NodeMultiProcessor_eb94::Process_Uint32Constant(
                &raw mut (*(*this).this_).node_processor_,
                (*__map_iterator_6750::op_arrow(&raw const it)).second,
            );
            match result {
                process_result::kContinue => {
                    __map_iterator_6750::op_inc(&raw mut it);
                }
                process_result::kRemove => {
                    it = map_u32_07c7::erase(map as *mut map_u32_07c7, it);
                }
                process_result::kRevisit | process_result::kAbort | process_result::kTruncateBlock => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub unsafe fn call_e4b1(this: *const Self, map: *mut ZoneMap_usize_Float64Constant_ptr) {
        let mut it = map_usize_29e5::begin(map as *mut map_usize_29e5);
        while op_ne___map_iterator_311d_ref(it, map_usize_29e5::end(map as *mut map_usize_29e5)) {
            let result = NodeMultiProcessor_eb94::Process_Float64Constant(
                &raw mut (*(*this).this_).node_processor_,
                (*__map_iterator_311d::op_arrow(&raw const it)).second,
            );
            match result {
                process_result::kContinue => {
                    __map_iterator_311d::op_inc(&raw mut it);
                }
                process_result::kRemove => {
                    it = map_usize_29e5::erase(map as *mut map_usize_29e5, it);
                }
                process_result::kRevisit | process_result::kAbort | process_result::kTruncateBlock => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub unsafe fn call_ZoneMap_usize_HeapConstant_ptr(this: *const Self, map: *mut ZoneMap_usize_HeapConstant_ptr) {
        let mut it = map_usize_1d63::begin(map as *mut map_usize_1d63);
        while op_ne___map_iterator_8796_ref(it, map_usize_1d63::end(map as *mut map_usize_1d63)) {
            let result = NodeMultiProcessor_eb94::Process_HeapConstant(
                &raw mut (*(*this).this_).node_processor_,
                (*__map_iterator_8796::op_arrow(&raw const it)).second,
            );
            match result {
                process_result::kContinue => {
                    __map_iterator_8796::op_inc(&raw mut it);
                }
                process_result::kRemove => {
                    it = map_usize_1d63::erase(map as *mut map_usize_1d63, it);
                }
                process_result::kRevisit | process_result::kAbort | process_result::kTruncateBlock => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub unsafe fn call_1883(this: *const Self, map: *mut ZoneMap_usize_HoleyFloat64Constant_ptr) {
        let mut it = map_usize_4ac8::begin(map as *mut map_usize_4ac8);
        while op_ne___map_iterator_24ac_ref(it, map_usize_4ac8::end(map as *mut map_usize_4ac8)) {
            let result = NodeMultiProcessor_eb94::Process_HoleyFloat64Constant(
                &raw mut (*(*this).this_).node_processor_,
                (*__map_iterator_24ac::op_arrow(&raw const it)).second,
            );
            match result {
                process_result::kContinue => {
                    __map_iterator_24ac::op_inc(&raw mut it);
                }
                process_result::kRemove => {
                    it = map_usize_4ac8::erase(map as *mut map_usize_4ac8, it);
                }
                process_result::kRevisit | process_result::kAbort | process_result::kTruncateBlock => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub unsafe fn call_5a07(this: *const Self, map: *mut ZoneMap_RootIndex_RootConstant_ptr) {
        let mut it = map_RootIndex_a9c6::begin(map as *mut map_RootIndex_a9c6);
        while op_ne___map_iterator_d85a_ref(it, map_RootIndex_a9c6::end(map as *mut map_RootIndex_a9c6)) {
            let result = NodeMultiProcessor_eb94::Process_RootConstant(
                &raw mut (*(*this).this_).node_processor_,
                (*__map_iterator_d85a::op_arrow(&raw const it)).second,
            );
            match result {
                process_result::kContinue => {
                    __map_iterator_d85a::op_inc(&raw mut it);
                }
                process_result::kRemove => {
                    it = map_RootIndex_a9c6::erase(map as *mut map_RootIndex_a9c6, it);
                }
                process_result::kRevisit | process_result::kAbort | process_result::kTruncateBlock => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub unsafe fn call_bcd0(this: *const Self, map: *mut ZoneMap_HeapObjectRef_HeapConstant_ptr) {
        let mut it = map_HeapObjectRef_8da3::begin(map as *mut map_HeapObjectRef_8da3);
        while op_ne___map_iterator_6d94_ref(it, map_HeapObjectRef_8da3::end(map as *mut map_HeapObjectRef_8da3)) {
            let result = NodeMultiProcessor_eb94::Process_HeapConstant(
                &raw mut (*(*this).this_).node_processor_,
                (*__map_iterator_6d94::op_arrow(&raw const it)).second,
            );
            match result {
                process_result::kContinue => {
                    __map_iterator_6d94::op_inc(&raw mut it);
                }
                process_result::kRemove => {
                    it = map_HeapObjectRef_8da3::erase(map as *mut map_HeapObjectRef_8da3, it);
                }
                process_result::kRevisit | process_result::kAbort | process_result::kTruncateBlock => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub unsafe fn call_ce1f(this: *const Self, map: *mut ZoneMap_HeapObjectRef_9652) {
        let mut it = map_HeapObjectRef_9a85::begin(map as *mut map_HeapObjectRef_9a85);
        while op_ne___map_iterator_7cb0_ref(it, map_HeapObjectRef_9a85::end(map as *mut map_HeapObjectRef_9a85)) {
            let result = NodeMultiProcessor_eb94::Process_TrustedConstant(
                &raw mut (*(*this).this_).node_processor_,
                (*__map_iterator_7cb0::op_arrow(&raw const it)).second,
            );
            match result {
                process_result::kContinue => {
                    __map_iterator_7cb0::op_inc(&raw mut it);
                }
                process_result::kRemove => {
                    it = map_HeapObjectRef_9a85::erase(map as *mut map_HeapObjectRef_9a85, it);
                }
                process_result::kRevisit | process_result::kAbort | process_result::kTruncateBlock => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
    }
}

impl GraphBackwardProcessor_ad07 {
    #[inline]
    pub unsafe fn ProcessNodeBase(this: *mut Self, node: *mut NodeBase) -> ProcessResult {
        match NodeBase::opcode(node) {
            opcode::kAssertInt32 => {
                return NodeMultiProcessor_eb94::Process_AssertInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_AssertInt32(node),
                );
            }
            opcode::kAssertRangeInt32 => {
                return NodeMultiProcessor_eb94::Process_AssertRangeInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_AssertRangeInt32(node),
                );
            }
            opcode::kAssertRangeFloat64 => {
                return NodeMultiProcessor_eb94::Process_AssertRangeFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_AssertRangeFloat64(node),
                );
            }
            opcode::kCheckDynamicValue => {
                return NodeMultiProcessor_eb94::Process_CheckDynamicValue(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckDynamicValue(node),
                );
            }
            opcode::kCheckInt32IsSmi => {
                return NodeMultiProcessor_eb94::Process_CheckInt32IsSmi(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckInt32IsSmi(node),
                );
            }
            opcode::kCheckUint32IsSmi => {
                return NodeMultiProcessor_eb94::Process_CheckUint32IsSmi(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckUint32IsSmi(node),
                );
            }
            opcode::kCheckIntPtrIsSmi => {
                return NodeMultiProcessor_eb94::Process_CheckIntPtrIsSmi(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckIntPtrIsSmi(node),
                );
            }
            opcode::kCheckFloat64IsSmi => {
                return NodeMultiProcessor_eb94::Process_CheckFloat64IsSmi(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckFloat64IsSmi(node),
                );
            }
            opcode::kCheckHoleyFloat64IsSmi => {
                return NodeMultiProcessor_eb94::Process_CheckHoleyFloat64IsSmi(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckHoleyFloat64IsSmi(node),
                );
            }
            opcode::kCheckHeapObject => {
                return NodeMultiProcessor_eb94::Process_CheckHeapObject(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckHeapObject(node),
                );
            }
            opcode::kCheckInt32Condition => {
                return NodeMultiProcessor_eb94::Process_CheckInt32Condition(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckInt32Condition(node),
                );
            }
            opcode::kCheckCacheIndicesNotCleared => {
                return NodeMultiProcessor_eb94::Process_CheckCacheIndicesNotCleared(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckCacheIndicesNotCleared(node),
                );
            }
            opcode::kCheckJSDataViewBounds => {
                return NodeMultiProcessor_eb94::Process_CheckJSDataViewBounds(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckJSDataViewBounds(node),
                );
            }
            opcode::kCheckTypedArrayBounds => {
                return NodeMultiProcessor_eb94::Process_CheckTypedArrayBounds(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckTypedArrayBounds(node),
                );
            }
            opcode::kCheckTypedArrayValid => {
                return NodeMultiProcessor_eb94::Process_CheckTypedArrayValid(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckTypedArrayValid(node),
                );
            }
            opcode::kCheckMaps => {
                return NodeMultiProcessor_eb94::Process_CheckMaps(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckMaps(node),
                );
            }
            opcode::kCheckHomomorphicMap => {
                return NodeMultiProcessor_eb94::Process_CheckHomomorphicMap(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckHomomorphicMap(node),
                );
            }
            opcode::kCheckMapsWithMigrationAndDeopt => {
                return NodeMultiProcessor_eb94::Process_CheckMapsWithMigrationAndDeopt(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckMapsWithMigrationAndDeopt(node),
                );
            }
            opcode::kCheckMapsWithMigration => {
                return NodeMultiProcessor_eb94::Process_CheckMapsWithMigration(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckMapsWithMigration(node),
                );
            }
            opcode::kCheckMapsWithAlreadyLoadedMap => {
                return NodeMultiProcessor_eb94::Process_CheckMapsWithAlreadyLoadedMap(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckMapsWithAlreadyLoadedMap(node),
                );
            }
            opcode::kCheckDetectableCallable => {
                return NodeMultiProcessor_eb94::Process_CheckDetectableCallable(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckDetectableCallable(node),
                );
            }
            opcode::kCheckJSReceiverOrNullOrUndefined => {
                return NodeMultiProcessor_eb94::Process_CheckJSReceiverOrNullOrUndefined(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckJSReceiverOrNullOrUndefined(node),
                );
            }
            opcode::kCheckNotHole => {
                return NodeMultiProcessor_eb94::Process_CheckNotHole(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckNotHole(node),
                );
            }
            opcode::kCheckNotUndefined => {
                return NodeMultiProcessor_eb94::Process_CheckNotUndefined(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckNotUndefined(node),
                );
            }
            opcode::kCheckHoleyFloat64NotHoleOrUndefined => {
                return NodeMultiProcessor_eb94::Process_5741(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_cec3(node),
                );
            }
            opcode::kCheckNumber => {
                return NodeMultiProcessor_eb94::Process_CheckNumber(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckNumber(node),
                );
            }
            opcode::kCheckSmi => {
                return NodeMultiProcessor_eb94::Process_CheckSmi(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckSmi(node),
                );
            }
            opcode::kCheckString => {
                return NodeMultiProcessor_eb94::Process_CheckString(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckString(node),
                );
            }
            opcode::kCheckStringOrStringWrapper => {
                return NodeMultiProcessor_eb94::Process_CheckStringOrStringWrapper(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckStringOrStringWrapper(node),
                );
            }
            opcode::kCheckStringOrOddball => {
                return NodeMultiProcessor_eb94::Process_CheckStringOrOddball(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckStringOrOddball(node),
                );
            }
            opcode::kCheckSymbol => {
                return NodeMultiProcessor_eb94::Process_CheckSymbol(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckSymbol(node),
                );
            }
            opcode::kCheckValue => {
                return NodeMultiProcessor_eb94::Process_CheckValue(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckValue(node),
                );
            }
            opcode::kCheckValueEqualsInt32 => {
                return NodeMultiProcessor_eb94::Process_CheckValueEqualsInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckValueEqualsInt32(node),
                );
            }
            opcode::kCheckFloat64SameValue => {
                return NodeMultiProcessor_eb94::Process_CheckFloat64SameValue(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckFloat64SameValue(node),
                );
            }
            opcode::kCheckValueEqualsString => {
                return NodeMultiProcessor_eb94::Process_CheckValueEqualsString(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckValueEqualsString(node),
                );
            }
            opcode::kCheckInstanceType => {
                return NodeMultiProcessor_eb94::Process_CheckInstanceType(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckInstanceType(node),
                );
            }
            opcode::kDead => {
                return NodeMultiProcessor_eb94::Process_Dead(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Dead(node),
                );
            }
            opcode::kDebugBreak => {
                return NodeMultiProcessor_eb94::Process_DebugBreak(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_DebugBreak(node),
                );
            }
            opcode::kRetain => {
                return NodeMultiProcessor_eb94::Process_Retain(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Retain(node),
                );
            }
            opcode::kMajorGCForCompilerTesting => {
                return NodeMultiProcessor_eb94::Process_MajorGCForCompilerTesting(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_MajorGCForCompilerTesting(node),
                );
            }
            opcode::kFunctionEntryStackCheck => {
                return NodeMultiProcessor_eb94::Process_FunctionEntryStackCheck(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_FunctionEntryStackCheck(node),
                );
            }
            opcode::kGeneratorStore => {
                return NodeMultiProcessor_eb94::Process_GeneratorStore(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GeneratorStore(node),
                );
            }
            opcode::kStoreMap => {
                return NodeMultiProcessor_eb94::Process_StoreMap(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreMap(node),
                );
            }
            opcode::kStoreFixedArrayElementWithWriteBarrier => {
                return NodeMultiProcessor_eb94::Process_6d99(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_2e22(node),
                );
            }
            opcode::kStoreFixedArrayElementNoWriteBarrier => {
                return NodeMultiProcessor_eb94::Process_20f4(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_cc72(node),
                );
            }
            opcode::kStoreFixedDoubleArrayElement => {
                return NodeMultiProcessor_eb94::Process_StoreFixedDoubleArrayElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreFixedDoubleArrayElement(node),
                );
            }
            opcode::kStoreFixedDoubleArrayHole => {
                return NodeMultiProcessor_eb94::Process_StoreFixedDoubleArrayHole(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreFixedDoubleArrayHole(node),
                );
            }
            opcode::kStoreFixedHoleyDoubleArrayElement => {
                return NodeMultiProcessor_eb94::Process_29d5(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_d9ad(node),
                );
            }
            opcode::kStoreInt32 => {
                return NodeMultiProcessor_eb94::Process_StoreInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreInt32(node),
                );
            }
            opcode::kStoreFloat64 => {
                return NodeMultiProcessor_eb94::Process_StoreFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreFloat64(node),
                );
            }
            opcode::kStoreIntTypedArrayElement => {
                return NodeMultiProcessor_eb94::Process_StoreIntTypedArrayElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreIntTypedArrayElement(node),
                );
            }
            opcode::kStoreDoubleTypedArrayElement => {
                return NodeMultiProcessor_eb94::Process_StoreDoubleTypedArrayElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreDoubleTypedArrayElement(node),
                );
            }
            opcode::kStoreIntConstantTypedArrayElement => {
                return NodeMultiProcessor_eb94::Process_78d6(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_fb3d(node),
                );
            }
            opcode::kStoreDoubleConstantTypedArrayElement => {
                return NodeMultiProcessor_eb94::Process_5543(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_c0da(node),
                );
            }
            opcode::kStoreInt32DataViewElement => {
                return NodeMultiProcessor_eb94::Process_StoreInt32DataViewElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreInt32DataViewElement(node),
                );
            }
            opcode::kStoreDoubleDataViewElement => {
                return NodeMultiProcessor_eb94::Process_StoreDoubleDataViewElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreDoubleDataViewElement(node),
                );
            }
            opcode::kStoreTaggedFieldNoWriteBarrier => {
                return NodeMultiProcessor_eb94::Process_StoreTaggedFieldNoWriteBarrier(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreTaggedFieldNoWriteBarrier(node),
                );
            }
            opcode::kStoreTaggedFieldWithWriteBarrier => {
                return NodeMultiProcessor_eb94::Process_StoreTaggedFieldWithWriteBarrier(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreTaggedFieldWithWriteBarrier(node),
                );
            }
            opcode::kStoreSmiContextCell => {
                return NodeMultiProcessor_eb94::Process_StoreSmiContextCell(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreSmiContextCell(node),
                );
            }
            opcode::kStoreInt32ContextCell => {
                return NodeMultiProcessor_eb94::Process_StoreInt32ContextCell(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreInt32ContextCell(node),
                );
            }
            opcode::kStoreFloat64ContextCell => {
                return NodeMultiProcessor_eb94::Process_StoreFloat64ContextCell(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreFloat64ContextCell(node),
                );
            }
            opcode::kStoreContextSlotWithWriteBarrier => {
                return NodeMultiProcessor_eb94::Process_StoreContextSlotWithWriteBarrier(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreContextSlotWithWriteBarrier(node),
                );
            }
            opcode::kStoreTrustedPointerFieldWithWriteBarrier => {
                return NodeMultiProcessor_eb94::Process_beec(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_0e83(node),
                );
            }
            opcode::kHandleNoHeapWritesInterrupt => {
                return NodeMultiProcessor_eb94::Process_HandleNoHeapWritesInterrupt(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_HandleNoHeapWritesInterrupt(node),
                );
            }
            opcode::kReduceInterruptBudgetForLoop => {
                return NodeMultiProcessor_eb94::Process_ReduceInterruptBudgetForLoop(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ReduceInterruptBudgetForLoop(node),
                );
            }
            opcode::kReduceInterruptBudgetForReturn => {
                return NodeMultiProcessor_eb94::Process_ReduceInterruptBudgetForReturn(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ReduceInterruptBudgetForReturn(node),
                );
            }
            opcode::kThrowReferenceErrorIfTdzHole => {
                return NodeMultiProcessor_eb94::Process_ThrowReferenceErrorIfTdzHole(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ThrowReferenceErrorIfTdzHole(node),
                );
            }
            opcode::kThrowSuperNotCalledIfTdzHole => {
                return NodeMultiProcessor_eb94::Process_ThrowSuperNotCalledIfTdzHole(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ThrowSuperNotCalledIfTdzHole(node),
                );
            }
            opcode::kThrowSuperAlreadyCalledIfNotTdzHole => {
                return NodeMultiProcessor_eb94::Process_2c78(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_3764(node),
                );
            }
            opcode::kThrowIfNotCallable => {
                return NodeMultiProcessor_eb94::Process_ThrowIfNotCallable(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ThrowIfNotCallable(node),
                );
            }
            opcode::kThrowIfNotSuperConstructor => {
                return NodeMultiProcessor_eb94::Process_ThrowIfNotSuperConstructor(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ThrowIfNotSuperConstructor(node),
                );
            }
            opcode::kTransitionElementsKindOrCheckMap => {
                return NodeMultiProcessor_eb94::Process_TransitionElementsKindOrCheckMap(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TransitionElementsKindOrCheckMap(node),
                );
            }
            opcode::kSetContinuationPreservedEmbedderData => {
                return NodeMultiProcessor_eb94::Process_542e(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_eb2d(node),
                );
            }
            opcode::kFulfillPromise => {
                return NodeMultiProcessor_eb94::Process_FulfillPromise(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_FulfillPromise(node),
                );
            }
            opcode::kCheckMaglevType => {
                return NodeMultiProcessor_eb94::Process_CheckMaglevType(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckMaglevType(node),
                );
            }
            opcode::kTrap => {
                return NodeMultiProcessor_eb94::Process_Trap(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Trap(node),
                );
            }
            opcode::kConstantGapMove => {
                return NodeMultiProcessor_eb94::Process_ConstantGapMove(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ConstantGapMove(node),
                );
            }
            opcode::kGapMove => {
                return NodeMultiProcessor_eb94::Process_GapMove(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GapMove(node),
                );
            }
            opcode::kTransitionAndStoreArrayElement => {
                return NodeMultiProcessor_eb94::Process_TransitionAndStoreArrayElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TransitionAndStoreArrayElement(node),
                );
            }
            opcode::kTurbofanStaticAssert => {
                return NodeMultiProcessor_eb94::Process_TurbofanStaticAssert(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TurbofanStaticAssert(node),
                );
            }
            opcode::kAssertPeeled => {
                return NodeMultiProcessor_eb94::Process_AssertPeeled(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_AssertPeeled(node),
                );
            }
            opcode::kAssertEscapeAnalysisElided => {
                return NodeMultiProcessor_eb94::Process_AssertEscapeAnalysisElided(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_AssertEscapeAnalysisElided(node),
                );
            }
            opcode::kAssumeMap => {
                return NodeMultiProcessor_eb94::Process_AssumeMap(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_AssumeMap(node),
                );
            }
            opcode::kAssumeType => {
                return NodeMultiProcessor_eb94::Process_AssumeType(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_AssumeType(node),
                );
            }
            opcode::kIdentity => {
                return NodeMultiProcessor_eb94::Process_Identity(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Identity(node),
                );
            }
            opcode::kDeadValue => {
                return NodeMultiProcessor_eb94::Process_DeadValue(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_DeadValue(node),
                );
            }
            opcode::kAllocationBlock => {
                return NodeMultiProcessor_eb94::Process_AllocationBlock(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_AllocationBlock(node),
                );
            }
            opcode::kArgumentsElements => {
                return NodeMultiProcessor_eb94::Process_ArgumentsElements(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ArgumentsElements(node),
                );
            }
            opcode::kArgumentsLength => {
                return NodeMultiProcessor_eb94::Process_ArgumentsLength(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ArgumentsLength(node),
                );
            }
            opcode::kRestLength => {
                return NodeMultiProcessor_eb94::Process_RestLength(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_RestLength(node),
                );
            }
            opcode::kCall => {
                return NodeMultiProcessor_eb94::Process_Call(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Call(node),
                );
            }
            opcode::kCallBuiltin => {
                return NodeMultiProcessor_eb94::Process_CallBuiltin(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CallBuiltin(node),
                );
            }
            opcode::kCallForwardVarargs => {
                return NodeMultiProcessor_eb94::Process_CallForwardVarargs(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CallForwardVarargs(node),
                );
            }
            opcode::kCallRuntime => {
                return NodeMultiProcessor_eb94::Process_CallRuntime(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CallRuntime(node),
                );
            }
            opcode::kCallWithArrayLike => {
                return NodeMultiProcessor_eb94::Process_CallWithArrayLike(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CallWithArrayLike(node),
                );
            }
            opcode::kCallWithSpread => {
                return NodeMultiProcessor_eb94::Process_CallWithSpread(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CallWithSpread(node),
                );
            }
            opcode::kCallKnownApiFunction => {
                return NodeMultiProcessor_eb94::Process_CallKnownApiFunction(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CallKnownApiFunction(node),
                );
            }
            opcode::kCallKnownBuiltin => {
                return NodeMultiProcessor_eb94::Process_CallKnownBuiltin(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CallKnownBuiltin(node),
                );
            }
            opcode::kCallKnownJSFunction => {
                return NodeMultiProcessor_eb94::Process_CallKnownJSFunction(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CallKnownJSFunction(node),
                );
            }
            opcode::kCallSelf => {
                return NodeMultiProcessor_eb94::Process_CallSelf(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CallSelf(node),
                );
            }
            opcode::kConstruct => {
                return NodeMultiProcessor_eb94::Process_Construct(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Construct(node),
                );
            }
            opcode::kConstructForwardVarargs => {
                return NodeMultiProcessor_eb94::Process_ConstructForwardVarargs(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ConstructForwardVarargs(node),
                );
            }
            opcode::kCheckConstructResult => {
                return NodeMultiProcessor_eb94::Process_CheckConstructResult(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckConstructResult(node),
                );
            }
            opcode::kCheckDerivedConstructResult => {
                return NodeMultiProcessor_eb94::Process_CheckDerivedConstructResult(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckDerivedConstructResult(node),
                );
            }
            opcode::kConstructWithSpread => {
                return NodeMultiProcessor_eb94::Process_ConstructWithSpread(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ConstructWithSpread(node),
                );
            }
            opcode::kConvertReceiver => {
                return NodeMultiProcessor_eb94::Process_ConvertReceiver(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ConvertReceiver(node),
                );
            }
            opcode::kConvertHoleToUndefined => {
                return NodeMultiProcessor_eb94::Process_ConvertHoleToUndefined(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ConvertHoleToUndefined(node),
                );
            }
            opcode::kCreateArrayLiteral => {
                return NodeMultiProcessor_eb94::Process_CreateArrayLiteral(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CreateArrayLiteral(node),
                );
            }
            opcode::kCreateShallowArrayLiteral => {
                return NodeMultiProcessor_eb94::Process_CreateShallowArrayLiteral(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CreateShallowArrayLiteral(node),
                );
            }
            opcode::kCreateObjectLiteral => {
                return NodeMultiProcessor_eb94::Process_CreateObjectLiteral(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CreateObjectLiteral(node),
                );
            }
            opcode::kCreateShallowObjectLiteral => {
                return NodeMultiProcessor_eb94::Process_CreateShallowObjectLiteral(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CreateShallowObjectLiteral(node),
                );
            }
            opcode::kCreateFunctionContext => {
                return NodeMultiProcessor_eb94::Process_CreateFunctionContext(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CreateFunctionContext(node),
                );
            }
            opcode::kCreateClosure => {
                return NodeMultiProcessor_eb94::Process_CreateClosure(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CreateClosure(node),
                );
            }
            opcode::kFastCreateClosure => {
                return NodeMultiProcessor_eb94::Process_FastCreateClosure(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_FastCreateClosure(node),
                );
            }
            opcode::kCreateRegExpLiteral => {
                return NodeMultiProcessor_eb94::Process_CreateRegExpLiteral(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CreateRegExpLiteral(node),
                );
            }
            opcode::kDeleteProperty => {
                return NodeMultiProcessor_eb94::Process_DeleteProperty(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_DeleteProperty(node),
                );
            }
            opcode::kEnsureWritableFastElements => {
                return NodeMultiProcessor_eb94::Process_EnsureWritableFastElements(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_EnsureWritableFastElements(node),
                );
            }
            opcode::kExtendPropertiesBackingStore => {
                return NodeMultiProcessor_eb94::Process_ExtendPropertiesBackingStore(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ExtendPropertiesBackingStore(node),
                );
            }
            opcode::kInlinedAllocation => {
                return NodeMultiProcessor_eb94::Process_InlinedAllocation(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_InlinedAllocation(node),
                );
            }
            opcode::kForInPrepare => {
                return NodeMultiProcessor_eb94::Process_ForInPrepare(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ForInPrepare(node),
                );
            }
            opcode::kForInNext => {
                return NodeMultiProcessor_eb94::Process_ForInNext(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ForInNext(node),
                );
            }
            opcode::kGeneratorRestoreRegister => {
                return NodeMultiProcessor_eb94::Process_GeneratorRestoreRegister(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GeneratorRestoreRegister(node),
                );
            }
            opcode::kGetIterator => {
                return NodeMultiProcessor_eb94::Process_GetIterator(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GetIterator(node),
                );
            }
            opcode::kGetSecondReturnedValue => {
                return NodeMultiProcessor_eb94::Process_GetSecondReturnedValue(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GetSecondReturnedValue(node),
                );
            }
            opcode::kGetTemplateObject => {
                return NodeMultiProcessor_eb94::Process_GetTemplateObject(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GetTemplateObject(node),
                );
            }
            opcode::kHasInPrototypeChain => {
                return NodeMultiProcessor_eb94::Process_HasInPrototypeChain(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_HasInPrototypeChain(node),
                );
            }
            opcode::kInitialValue => {
                return NodeMultiProcessor_eb94::Process_InitialValue(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_InitialValue(node),
                );
            }
            opcode::kLoadTaggedField => {
                return NodeMultiProcessor_eb94::Process_LoadTaggedField(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadTaggedField(node),
                );
            }
            opcode::kLoadContextSlotNoCells => {
                return NodeMultiProcessor_eb94::Process_LoadContextSlotNoCells(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadContextSlotNoCells(node),
                );
            }
            opcode::kLoadContextSlot => {
                return NodeMultiProcessor_eb94::Process_LoadContextSlot(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadContextSlot(node),
                );
            }
            opcode::kLoadFloat64 => {
                return NodeMultiProcessor_eb94::Process_LoadFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadFloat64(node),
                );
            }
            opcode::kLoadInt32 => {
                return NodeMultiProcessor_eb94::Process_LoadInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadInt32(node),
                );
            }
            opcode::kLoadTaggedFieldByFieldIndex => {
                return NodeMultiProcessor_eb94::Process_LoadTaggedFieldByFieldIndex(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadTaggedFieldByFieldIndex(node),
                );
            }
            opcode::kLoadFixedArrayElement => {
                return NodeMultiProcessor_eb94::Process_LoadFixedArrayElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadFixedArrayElement(node),
                );
            }
            opcode::kLoadFixedDoubleArrayElement => {
                return NodeMultiProcessor_eb94::Process_LoadFixedDoubleArrayElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadFixedDoubleArrayElement(node),
                );
            }
            opcode::kLoadHoleyFixedDoubleArrayElement => {
                return NodeMultiProcessor_eb94::Process_LoadHoleyFixedDoubleArrayElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadHoleyFixedDoubleArrayElement(node),
                );
            }
            opcode::kLoadInt32DataViewElement => {
                return NodeMultiProcessor_eb94::Process_LoadInt32DataViewElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadInt32DataViewElement(node),
                );
            }
            opcode::kLoadUint32DataViewElement => {
                return NodeMultiProcessor_eb94::Process_LoadUint32DataViewElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadUint32DataViewElement(node),
                );
            }
            opcode::kLoadDoubleDataViewElement => {
                return NodeMultiProcessor_eb94::Process_LoadDoubleDataViewElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadDoubleDataViewElement(node),
                );
            }
            opcode::kLoadTypedArrayLength => {
                return NodeMultiProcessor_eb94::Process_LoadTypedArrayLength(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadTypedArrayLength(node),
                );
            }
            opcode::kLoadDataViewByteLength => {
                return NodeMultiProcessor_eb94::Process_LoadDataViewByteLength(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadDataViewByteLength(node),
                );
            }
            opcode::kLoadDataViewDataPointer => {
                return NodeMultiProcessor_eb94::Process_LoadDataViewDataPointer(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadDataViewDataPointer(node),
                );
            }
            opcode::kLoadSignedIntTypedArrayElement => {
                return NodeMultiProcessor_eb94::Process_LoadSignedIntTypedArrayElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadSignedIntTypedArrayElement(node),
                );
            }
            opcode::kLoadUnsignedIntTypedArrayElement => {
                return NodeMultiProcessor_eb94::Process_LoadUnsignedIntTypedArrayElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadUnsignedIntTypedArrayElement(node),
                );
            }
            opcode::kLoadDoubleTypedArrayElement => {
                return NodeMultiProcessor_eb94::Process_LoadDoubleTypedArrayElement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadDoubleTypedArrayElement(node),
                );
            }
            opcode::kLoadSignedIntConstantTypedArrayElement => {
                return NodeMultiProcessor_eb94::Process_bc21(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_cb01(node),
                );
            }
            opcode::kLoadUnsignedIntConstantTypedArrayElement => {
                return NodeMultiProcessor_eb94::Process_4eda(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_8f37(node),
                );
            }
            opcode::kLoadDoubleConstantTypedArrayElement => {
                return NodeMultiProcessor_eb94::Process_75fe(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_f090(node),
                );
            }
            opcode::kLoadEnumCacheLength => {
                return NodeMultiProcessor_eb94::Process_LoadEnumCacheLength(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadEnumCacheLength(node),
                );
            }
            opcode::kLoadGlobal => {
                return NodeMultiProcessor_eb94::Process_LoadGlobal(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadGlobal(node),
                );
            }
            opcode::kLoadNamedGeneric => {
                return NodeMultiProcessor_eb94::Process_LoadNamedGeneric(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadNamedGeneric(node),
                );
            }
            opcode::kLoadNamedFromSuperGeneric => {
                return NodeMultiProcessor_eb94::Process_LoadNamedFromSuperGeneric(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadNamedFromSuperGeneric(node),
                );
            }
            opcode::kLoadDictionaryField => {
                return NodeMultiProcessor_eb94::Process_LoadDictionaryField(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LoadDictionaryField(node),
                );
            }
            opcode::kMaybeGrowFastElements => {
                return NodeMultiProcessor_eb94::Process_MaybeGrowFastElements(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_MaybeGrowFastElements(node),
                );
            }
            opcode::kMigrateMapIfNeeded => {
                return NodeMultiProcessor_eb94::Process_MigrateMapIfNeeded(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_MigrateMapIfNeeded(node),
                );
            }
            opcode::kSetNamedGeneric => {
                return NodeMultiProcessor_eb94::Process_SetNamedGeneric(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_SetNamedGeneric(node),
                );
            }
            opcode::kDefineNamedOwnGeneric => {
                return NodeMultiProcessor_eb94::Process_DefineNamedOwnGeneric(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_DefineNamedOwnGeneric(node),
                );
            }
            opcode::kStoreInArrayLiteralGeneric => {
                return NodeMultiProcessor_eb94::Process_StoreInArrayLiteralGeneric(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreInArrayLiteralGeneric(node),
                );
            }
            opcode::kStoreGlobal => {
                return NodeMultiProcessor_eb94::Process_StoreGlobal(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StoreGlobal(node),
                );
            }
            opcode::kGetKeyedGeneric => {
                return NodeMultiProcessor_eb94::Process_GetKeyedGeneric(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GetKeyedGeneric(node),
                );
            }
            opcode::kSetKeyedGeneric => {
                return NodeMultiProcessor_eb94::Process_SetKeyedGeneric(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_SetKeyedGeneric(node),
                );
            }
            opcode::kDefineKeyedOwnGeneric => {
                return NodeMultiProcessor_eb94::Process_DefineKeyedOwnGeneric(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_DefineKeyedOwnGeneric(node),
                );
            }
            opcode::kPhi => {
                return NodeMultiProcessor_eb94::Process_Phi(&raw mut (*this).node_processor_, NodeBase::Cast_Phi(node));
            }
            opcode::kRegisterInput => {
                return NodeMultiProcessor_eb94::Process_RegisterInput(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_RegisterInput(node),
                );
            }
            opcode::kCheckedInternalizedString => {
                return NodeMultiProcessor_eb94::Process_CheckedInternalizedString(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedInternalizedString(node),
                );
            }
            opcode::kTruncateCheckedNumberAsSafeIntToInt32 => {
                return NodeMultiProcessor_eb94::Process_4562(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_306d(node),
                );
            }
            opcode::kTruncateUnsafeNumberAsSafeIntToInt32 => {
                return NodeMultiProcessor_eb94::Process_560b(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_e430(node),
                );
            }
            opcode::kTruncateFloat64AsSafeIntToInt32 => {
                return NodeMultiProcessor_eb94::Process_TruncateFloat64AsSafeIntToInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TruncateFloat64AsSafeIntToInt32(node),
                );
            }
            opcode::kTruncateHoleyFloat64AsSafeIntToInt32 => {
                return NodeMultiProcessor_eb94::Process_ae78(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_3515(node),
                );
            }
            opcode::kTruncateCheckedNumberOrOddballToInt32 => {
                return NodeMultiProcessor_eb94::Process_03c8(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_1d04(node),
                );
            }
            opcode::kTruncateUnsafeNumberOrOddballToInt32 => {
                return NodeMultiProcessor_eb94::Process_e26b(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_a046(node),
                );
            }
            opcode::kTruncateFloat64ToInt32 => {
                return NodeMultiProcessor_eb94::Process_TruncateFloat64ToInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TruncateFloat64ToInt32(node),
                );
            }
            opcode::kTruncateHoleyFloat64ToInt32 => {
                return NodeMultiProcessor_eb94::Process_TruncateHoleyFloat64ToInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TruncateHoleyFloat64ToInt32(node),
                );
            }
            opcode::kTruncateUint32ToInt32 => {
                return NodeMultiProcessor_eb94::Process_TruncateUint32ToInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TruncateUint32ToInt32(node),
                );
            }
            opcode::kInt32ToUint8Clamped => {
                return NodeMultiProcessor_eb94::Process_Int32ToUint8Clamped(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32ToUint8Clamped(node),
                );
            }
            opcode::kUint32ToUint8Clamped => {
                return NodeMultiProcessor_eb94::Process_Uint32ToUint8Clamped(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Uint32ToUint8Clamped(node),
                );
            }
            opcode::kFloat64ToUint8Clamped => {
                return NodeMultiProcessor_eb94::Process_Float64ToUint8Clamped(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64ToUint8Clamped(node),
                );
            }
            opcode::kCheckedNumberOrOddballToUint8Clamped => {
                return NodeMultiProcessor_eb94::Process_15d9(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_bd4c(node),
                );
            }
            opcode::kInt32CountLeadingZeros => {
                return NodeMultiProcessor_eb94::Process_Int32CountLeadingZeros(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32CountLeadingZeros(node),
                );
            }
            opcode::kTaggedCountLeadingZeros => {
                return NodeMultiProcessor_eb94::Process_TaggedCountLeadingZeros(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TaggedCountLeadingZeros(node),
                );
            }
            opcode::kFloat64CountLeadingZeros => {
                return NodeMultiProcessor_eb94::Process_Float64CountLeadingZeros(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64CountLeadingZeros(node),
                );
            }
            opcode::kIntPtrToBoolean => {
                return NodeMultiProcessor_eb94::Process_IntPtrToBoolean(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_IntPtrToBoolean(node),
                );
            }
            opcode::kCheckedNumberOrOddballToFloat64 => {
                return NodeMultiProcessor_eb94::Process_CheckedNumberOrOddballToFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedNumberOrOddballToFloat64(node),
                );
            }
            opcode::kCheckedNumberOrOddballToHoleyFloat64 => {
                return NodeMultiProcessor_eb94::Process_f02f(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_8383(node),
                );
            }
            opcode::kUnsafeNumberOrOddballToFloat64 => {
                return NodeMultiProcessor_eb94::Process_UnsafeNumberOrOddballToFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnsafeNumberOrOddballToFloat64(node),
                );
            }
            opcode::kUnsafeNumberOrOddballToHoleyFloat64 => {
                return NodeMultiProcessor_eb94::Process_9811(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_7d6e(node),
                );
            }
            opcode::kUnsafeHoleyFloat64ToFloat64 => {
                return NodeMultiProcessor_eb94::Process_UnsafeHoleyFloat64ToFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnsafeHoleyFloat64ToFloat64(node),
                );
            }
            opcode::kUnsafeFloat64ToHoleyFloat64 => {
                return NodeMultiProcessor_eb94::Process_UnsafeFloat64ToHoleyFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnsafeFloat64ToHoleyFloat64(node),
                );
            }
            opcode::kFloat64ToSilencedFloat64 => {
                return NodeMultiProcessor_eb94::Process_Float64ToSilencedFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64ToSilencedFloat64(node),
                );
            }
            opcode::kHoleyFloat64IsUndefinedOrHole => {
                return NodeMultiProcessor_eb94::Process_HoleyFloat64IsUndefinedOrHole(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_HoleyFloat64IsUndefinedOrHole(node),
                );
            }
            opcode::kLogicalNot => {
                return NodeMultiProcessor_eb94::Process_LogicalNot(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_LogicalNot(node),
                );
            }
            opcode::kSetPendingMessage => {
                return NodeMultiProcessor_eb94::Process_SetPendingMessage(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_SetPendingMessage(node),
                );
            }
            opcode::kStringAt => {
                return NodeMultiProcessor_eb94::Process_StringAt(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StringAt(node),
                );
            }
            opcode::kStringEqual => {
                return NodeMultiProcessor_eb94::Process_StringEqual(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StringEqual(node),
                );
            }
            opcode::kStringLength => {
                return NodeMultiProcessor_eb94::Process_StringLength(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StringLength(node),
                );
            }
            opcode::kStringConcat => {
                return NodeMultiProcessor_eb94::Process_StringConcat(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StringConcat(node),
                );
            }
            opcode::kStringIndexOf => {
                return NodeMultiProcessor_eb94::Process_StringIndexOf(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StringIndexOf(node),
                );
            }
            opcode::kStringLocaleCompareIntl => {
                return NodeMultiProcessor_eb94::Process_StringLocaleCompareIntl(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StringLocaleCompareIntl(node),
                );
            }
            opcode::kConsStringMap => {
                return NodeMultiProcessor_eb94::Process_ConsStringMap(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ConsStringMap(node),
                );
            }
            opcode::kUnwrapStringWrapper => {
                return NodeMultiProcessor_eb94::Process_UnwrapStringWrapper(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnwrapStringWrapper(node),
                );
            }
            opcode::kToBoolean => {
                return NodeMultiProcessor_eb94::Process_ToBoolean(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ToBoolean(node),
                );
            }
            opcode::kToBooleanLogicalNot => {
                return NodeMultiProcessor_eb94::Process_ToBooleanLogicalNot(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ToBooleanLogicalNot(node),
                );
            }
            opcode::kAllocateElementsArray => {
                return NodeMultiProcessor_eb94::Process_AllocateElementsArray(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_AllocateElementsArray(node),
                );
            }
            opcode::kTaggedEqual => {
                return NodeMultiProcessor_eb94::Process_TaggedEqual(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TaggedEqual(node),
                );
            }
            opcode::kTaggedNotEqual => {
                return NodeMultiProcessor_eb94::Process_TaggedNotEqual(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TaggedNotEqual(node),
                );
            }
            opcode::kTestInstanceOf => {
                return NodeMultiProcessor_eb94::Process_TestInstanceOf(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TestInstanceOf(node),
                );
            }
            opcode::kTestUndetectable => {
                return NodeMultiProcessor_eb94::Process_TestUndetectable(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TestUndetectable(node),
                );
            }
            opcode::kTestTypeOf => {
                return NodeMultiProcessor_eb94::Process_TestTypeOf(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TestTypeOf(node),
                );
            }
            opcode::kToName => {
                return NodeMultiProcessor_eb94::Process_ToName(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ToName(node),
                );
            }
            opcode::kToNumberOrNumeric => {
                return NodeMultiProcessor_eb94::Process_ToNumberOrNumeric(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ToNumberOrNumeric(node),
                );
            }
            opcode::kToObject => {
                return NodeMultiProcessor_eb94::Process_ToObject(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ToObject(node),
                );
            }
            opcode::kToString => {
                return NodeMultiProcessor_eb94::Process_ToString(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ToString(node),
                );
            }
            opcode::kTransitionElementsKind => {
                return NodeMultiProcessor_eb94::Process_TransitionElementsKind(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TransitionElementsKind(node),
                );
            }
            opcode::kInt32ToString => {
                return NodeMultiProcessor_eb94::Process_Int32ToString(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32ToString(node),
                );
            }
            opcode::kFloat64ToString => {
                return NodeMultiProcessor_eb94::Process_Float64ToString(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64ToString(node),
                );
            }
            opcode::kSmiToString => {
                return NodeMultiProcessor_eb94::Process_SmiToString(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_SmiToString(node),
                );
            }
            opcode::kNumberToString => {
                return NodeMultiProcessor_eb94::Process_NumberToString(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_NumberToString(node),
                );
            }
            opcode::kUpdateJSArrayLength => {
                return NodeMultiProcessor_eb94::Process_UpdateJSArrayLength(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UpdateJSArrayLength(node),
                );
            }
            opcode::kVirtualObject => {
                return NodeMultiProcessor_eb94::Process_VirtualObject(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_VirtualObject(node),
                );
            }
            opcode::kGetContinuationPreservedEmbedderData => {
                return NodeMultiProcessor_eb94::Process_56b0(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_27d1(node),
                );
            }
            opcode::kReturnedValue => {
                return NodeMultiProcessor_eb94::Process_ReturnedValue(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ReturnedValue(node),
                );
            }
            opcode::kStringSlice => {
                return NodeMultiProcessor_eb94::Process_StringSlice(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StringSlice(node),
                );
            }
            opcode::kStringSubstring => {
                return NodeMultiProcessor_eb94::Process_StringSubstring(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_StringSubstring(node),
                );
            }
            opcode::kHeapConstant => {
                return NodeMultiProcessor_eb94::Process_HeapConstant(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_HeapConstant(node),
                );
            }
            opcode::kFloat64Constant => {
                return NodeMultiProcessor_eb94::Process_Float64Constant(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Constant(node),
                );
            }
            opcode::kHoleyFloat64Constant => {
                return NodeMultiProcessor_eb94::Process_HoleyFloat64Constant(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_HoleyFloat64Constant(node),
                );
            }
            opcode::kInt32Constant => {
                return NodeMultiProcessor_eb94::Process_Int32Constant(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32Constant(node),
                );
            }
            opcode::kUint32Constant => {
                return NodeMultiProcessor_eb94::Process_Uint32Constant(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Uint32Constant(node),
                );
            }
            opcode::kIntPtrConstant => {
                return NodeMultiProcessor_eb94::Process_IntPtrConstant(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_IntPtrConstant(node),
                );
            }
            opcode::kRootConstant => {
                return NodeMultiProcessor_eb94::Process_RootConstant(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_RootConstant(node),
                );
            }
            opcode::kSmiConstant => {
                return NodeMultiProcessor_eb94::Process_SmiConstant(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_SmiConstant(node),
                );
            }
            opcode::kTaggedIndexConstant => {
                return NodeMultiProcessor_eb94::Process_TaggedIndexConstant(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TaggedIndexConstant(node),
                );
            }
            opcode::kTrustedConstant => {
                return NodeMultiProcessor_eb94::Process_TrustedConstant(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_TrustedConstant(node),
                );
            }
            opcode::kChangeInt32ToFloat64 => {
                return NodeMultiProcessor_eb94::Process_ChangeInt32ToFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ChangeInt32ToFloat64(node),
                );
            }
            opcode::kChangeInt32ToHoleyFloat64 => {
                return NodeMultiProcessor_eb94::Process_ChangeInt32ToHoleyFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ChangeInt32ToHoleyFloat64(node),
                );
            }
            opcode::kChangeIntPtrToFloat64 => {
                return NodeMultiProcessor_eb94::Process_ChangeIntPtrToFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ChangeIntPtrToFloat64(node),
                );
            }
            opcode::kChangeUint32ToFloat64 => {
                return NodeMultiProcessor_eb94::Process_ChangeUint32ToFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ChangeUint32ToFloat64(node),
                );
            }
            opcode::kChangeUint32ToHoleyFloat64 => {
                return NodeMultiProcessor_eb94::Process_ChangeUint32ToHoleyFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ChangeUint32ToHoleyFloat64(node),
                );
            }
            opcode::kChangeFloat64ToHoleyFloat64 => {
                return NodeMultiProcessor_eb94::Process_ChangeFloat64ToHoleyFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ChangeFloat64ToHoleyFloat64(node),
                );
            }
            opcode::kCheckedFloat64ToInt32 => {
                return NodeMultiProcessor_eb94::Process_CheckedFloat64ToInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedFloat64ToInt32(node),
                );
            }
            opcode::kCheckedFloat64ToUint32 => {
                return NodeMultiProcessor_eb94::Process_CheckedFloat64ToUint32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedFloat64ToUint32(node),
                );
            }
            opcode::kCheckedFloat64ToSmiSizedInt32 => {
                return NodeMultiProcessor_eb94::Process_CheckedFloat64ToSmiSizedInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedFloat64ToSmiSizedInt32(node),
                );
            }
            opcode::kCheckedHoleyFloat64ToSmiSizedInt32 => {
                return NodeMultiProcessor_eb94::Process_e1a4(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_3490(node),
                );
            }
            opcode::kCheckedHoleyFloat64ToInt32 => {
                return NodeMultiProcessor_eb94::Process_CheckedHoleyFloat64ToInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedHoleyFloat64ToInt32(node),
                );
            }
            opcode::kCheckedHoleyFloat64ToUint32 => {
                return NodeMultiProcessor_eb94::Process_CheckedHoleyFloat64ToUint32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedHoleyFloat64ToUint32(node),
                );
            }
            opcode::kCheckedHoleyFloat64ToFloat64 => {
                return NodeMultiProcessor_eb94::Process_CheckedHoleyFloat64ToFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedHoleyFloat64ToFloat64(node),
                );
            }
            opcode::kCheckedInt32ToUint32 => {
                return NodeMultiProcessor_eb94::Process_CheckedInt32ToUint32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedInt32ToUint32(node),
                );
            }
            opcode::kCheckedIntPtrToInt32 => {
                return NodeMultiProcessor_eb94::Process_CheckedIntPtrToInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedIntPtrToInt32(node),
                );
            }
            opcode::kCheckedIntPtrToUint32 => {
                return NodeMultiProcessor_eb94::Process_CheckedIntPtrToUint32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedIntPtrToUint32(node),
                );
            }
            opcode::kCheckedObjectToIndex => {
                return NodeMultiProcessor_eb94::Process_CheckedObjectToIndex(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedObjectToIndex(node),
                );
            }
            opcode::kCheckedNumberToInt32 => {
                return NodeMultiProcessor_eb94::Process_CheckedNumberToInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedNumberToInt32(node),
                );
            }
            opcode::kCheckedNumberToFloat64 => {
                return NodeMultiProcessor_eb94::Process_CheckedNumberToFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedNumberToFloat64(node),
                );
            }
            opcode::kCheckedSmiSizedInt32 => {
                return NodeMultiProcessor_eb94::Process_CheckedSmiSizedInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedSmiSizedInt32(node),
                );
            }
            opcode::kCheckedSmiTagFloat64 => {
                return NodeMultiProcessor_eb94::Process_CheckedSmiTagFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedSmiTagFloat64(node),
                );
            }
            opcode::kCheckedSmiTagHoleyFloat64 => {
                return NodeMultiProcessor_eb94::Process_CheckedSmiTagHoleyFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedSmiTagHoleyFloat64(node),
                );
            }
            opcode::kCheckedSmiTagInt32 => {
                return NodeMultiProcessor_eb94::Process_CheckedSmiTagInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedSmiTagInt32(node),
                );
            }
            opcode::kCheckedSmiTagIntPtr => {
                return NodeMultiProcessor_eb94::Process_CheckedSmiTagIntPtr(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedSmiTagIntPtr(node),
                );
            }
            opcode::kCheckedSmiTagUint32 => {
                return NodeMultiProcessor_eb94::Process_CheckedSmiTagUint32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedSmiTagUint32(node),
                );
            }
            opcode::kCheckedSmiUntag => {
                return NodeMultiProcessor_eb94::Process_CheckedSmiUntag(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedSmiUntag(node),
                );
            }
            opcode::kCheckedUint32ToInt32 => {
                return NodeMultiProcessor_eb94::Process_CheckedUint32ToInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedUint32ToInt32(node),
                );
            }
            opcode::kFloat64ToTagged => {
                return NodeMultiProcessor_eb94::Process_Float64ToTagged(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64ToTagged(node),
                );
            }
            opcode::kHoleyFloat64ToTagged => {
                return NodeMultiProcessor_eb94::Process_HoleyFloat64ToTagged(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_HoleyFloat64ToTagged(node),
                );
            }
            opcode::kInt32ToNumber => {
                return NodeMultiProcessor_eb94::Process_Int32ToNumber(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32ToNumber(node),
                );
            }
            opcode::kIntPtrToNumber => {
                return NodeMultiProcessor_eb94::Process_IntPtrToNumber(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_IntPtrToNumber(node),
                );
            }
            opcode::kUint32ToNumber => {
                return NodeMultiProcessor_eb94::Process_Uint32ToNumber(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Uint32ToNumber(node),
                );
            }
            opcode::kUnsafeFloat64ToInt32 => {
                return NodeMultiProcessor_eb94::Process_UnsafeFloat64ToInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnsafeFloat64ToInt32(node),
                );
            }
            opcode::kUnsafeHoleyFloat64ToInt32 => {
                return NodeMultiProcessor_eb94::Process_UnsafeHoleyFloat64ToInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnsafeHoleyFloat64ToInt32(node),
                );
            }
            opcode::kUnsafeInt32ToUint32 => {
                return NodeMultiProcessor_eb94::Process_UnsafeInt32ToUint32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnsafeInt32ToUint32(node),
                );
            }
            opcode::kUnsafeNumberToFloat64 => {
                return NodeMultiProcessor_eb94::Process_UnsafeNumberToFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnsafeNumberToFloat64(node),
                );
            }
            opcode::kUnsafeSmiTagInt32 => {
                return NodeMultiProcessor_eb94::Process_UnsafeSmiTagInt32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnsafeSmiTagInt32(node),
                );
            }
            opcode::kUnsafeSmiTagFloat64 => {
                return NodeMultiProcessor_eb94::Process_UnsafeSmiTagFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnsafeSmiTagFloat64(node),
                );
            }
            opcode::kUnsafeSmiTagHoleyFloat64 => {
                return NodeMultiProcessor_eb94::Process_UnsafeSmiTagHoleyFloat64(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnsafeSmiTagHoleyFloat64(node),
                );
            }
            opcode::kUnsafeSmiTagIntPtr => {
                return NodeMultiProcessor_eb94::Process_UnsafeSmiTagIntPtr(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnsafeSmiTagIntPtr(node),
                );
            }
            opcode::kUnsafeSmiTagUint32 => {
                return NodeMultiProcessor_eb94::Process_UnsafeSmiTagUint32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnsafeSmiTagUint32(node),
                );
            }
            opcode::kUnsafeSmiUntag => {
                return NodeMultiProcessor_eb94::Process_UnsafeSmiUntag(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_UnsafeSmiUntag(node),
                );
            }
            opcode::kInt32BitwiseAnd => {
                return NodeMultiProcessor_eb94::Process_Int32BitwiseAnd(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32BitwiseAnd(node),
                );
            }
            opcode::kInt32BitwiseOr => {
                return NodeMultiProcessor_eb94::Process_Int32BitwiseOr(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32BitwiseOr(node),
                );
            }
            opcode::kInt32BitwiseXor => {
                return NodeMultiProcessor_eb94::Process_Int32BitwiseXor(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32BitwiseXor(node),
                );
            }
            opcode::kInt32ShiftLeft => {
                return NodeMultiProcessor_eb94::Process_Int32ShiftLeft(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32ShiftLeft(node),
                );
            }
            opcode::kInt32ShiftRight => {
                return NodeMultiProcessor_eb94::Process_Int32ShiftRight(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32ShiftRight(node),
                );
            }
            opcode::kInt32ShiftRightLogical => {
                return NodeMultiProcessor_eb94::Process_Int32ShiftRightLogical(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32ShiftRightLogical(node),
                );
            }
            opcode::kInt32AbsWithOverflow => {
                return NodeMultiProcessor_eb94::Process_Int32AbsWithOverflow(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32AbsWithOverflow(node),
                );
            }
            opcode::kInt32Add => {
                return NodeMultiProcessor_eb94::Process_Int32Add(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32Add(node),
                );
            }
            opcode::kInt32Subtract => {
                return NodeMultiProcessor_eb94::Process_Int32Subtract(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32Subtract(node),
                );
            }
            opcode::kInt32Multiply => {
                return NodeMultiProcessor_eb94::Process_Int32Multiply(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32Multiply(node),
                );
            }
            opcode::kInt32MultiplyOverflownBits => {
                return NodeMultiProcessor_eb94::Process_Int32MultiplyOverflownBits(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32MultiplyOverflownBits(node),
                );
            }
            opcode::kInt32Divide => {
                return NodeMultiProcessor_eb94::Process_Int32Divide(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32Divide(node),
                );
            }
            opcode::kInt32Increment => {
                return NodeMultiProcessor_eb94::Process_Int32Increment(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32Increment(node),
                );
            }
            opcode::kInt32Decrement => {
                return NodeMultiProcessor_eb94::Process_Int32Decrement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32Decrement(node),
                );
            }
            opcode::kInt32AddWithOverflow => {
                return NodeMultiProcessor_eb94::Process_Int32AddWithOverflow(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32AddWithOverflow(node),
                );
            }
            opcode::kInt32SubtractWithOverflow => {
                return NodeMultiProcessor_eb94::Process_Int32SubtractWithOverflow(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32SubtractWithOverflow(node),
                );
            }
            opcode::kInt32MultiplyWithOverflow => {
                return NodeMultiProcessor_eb94::Process_Int32MultiplyWithOverflow(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32MultiplyWithOverflow(node),
                );
            }
            opcode::kInt32DivideWithOverflow => {
                return NodeMultiProcessor_eb94::Process_Int32DivideWithOverflow(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32DivideWithOverflow(node),
                );
            }
            opcode::kInt32ModulusWithOverflow => {
                return NodeMultiProcessor_eb94::Process_Int32ModulusWithOverflow(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32ModulusWithOverflow(node),
                );
            }
            opcode::kInt32BitwiseNot => {
                return NodeMultiProcessor_eb94::Process_Int32BitwiseNot(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32BitwiseNot(node),
                );
            }
            opcode::kInt32NegateWithOverflow => {
                return NodeMultiProcessor_eb94::Process_Int32NegateWithOverflow(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32NegateWithOverflow(node),
                );
            }
            opcode::kInt32IncrementWithOverflow => {
                return NodeMultiProcessor_eb94::Process_Int32IncrementWithOverflow(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32IncrementWithOverflow(node),
                );
            }
            opcode::kInt32DecrementWithOverflow => {
                return NodeMultiProcessor_eb94::Process_Int32DecrementWithOverflow(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32DecrementWithOverflow(node),
                );
            }
            opcode::kInt32Compare => {
                return NodeMultiProcessor_eb94::Process_Int32Compare(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32Compare(node),
                );
            }
            opcode::kInt32ToBoolean => {
                return NodeMultiProcessor_eb94::Process_Int32ToBoolean(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Int32ToBoolean(node),
                );
            }
            opcode::kFloat64Abs => {
                return NodeMultiProcessor_eb94::Process_Float64Abs(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Abs(node),
                );
            }
            opcode::kFloat64Add => {
                return NodeMultiProcessor_eb94::Process_Float64Add(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Add(node),
                );
            }
            opcode::kFloat64SpeculateSafeAdd => {
                return NodeMultiProcessor_eb94::Process_Float64SpeculateSafeAdd(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64SpeculateSafeAdd(node),
                );
            }
            opcode::kFloat64Subtract => {
                return NodeMultiProcessor_eb94::Process_Float64Subtract(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Subtract(node),
                );
            }
            opcode::kFloat64Multiply => {
                return NodeMultiProcessor_eb94::Process_Float64Multiply(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Multiply(node),
                );
            }
            opcode::kFloat64Divide => {
                return NodeMultiProcessor_eb94::Process_Float64Divide(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Divide(node),
                );
            }
            opcode::kFloat64Exponentiate => {
                return NodeMultiProcessor_eb94::Process_Float64Exponentiate(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Exponentiate(node),
                );
            }
            opcode::kFloat64Modulus => {
                return NodeMultiProcessor_eb94::Process_Float64Modulus(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Modulus(node),
                );
            }
            opcode::kFloat64Negate => {
                return NodeMultiProcessor_eb94::Process_Float64Negate(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Negate(node),
                );
            }
            opcode::kFloat64Max => {
                return NodeMultiProcessor_eb94::Process_Float64Max(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Max(node),
                );
            }
            opcode::kFloat64Min => {
                return NodeMultiProcessor_eb94::Process_Float64Min(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Min(node),
                );
            }
            opcode::kFloat64RoundToFloat32 => {
                return NodeMultiProcessor_eb94::Process_Float64RoundToFloat32(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64RoundToFloat32(node),
                );
            }
            opcode::kFloat64Round => {
                return NodeMultiProcessor_eb94::Process_Float64Round(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Round(node),
                );
            }
            opcode::kFloat64Compare => {
                return NodeMultiProcessor_eb94::Process_Float64Compare(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Compare(node),
                );
            }
            opcode::kFloat64SameValue => {
                return NodeMultiProcessor_eb94::Process_Float64SameValue(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64SameValue(node),
                );
            }
            opcode::kFloat64ToBoolean => {
                return NodeMultiProcessor_eb94::Process_Float64ToBoolean(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64ToBoolean(node),
                );
            }
            opcode::kFloat64Ieee754Unary => {
                return NodeMultiProcessor_eb94::Process_Float64Ieee754Unary(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Ieee754Unary(node),
                );
            }
            opcode::kFloat64Ieee754Binary => {
                return NodeMultiProcessor_eb94::Process_Float64Ieee754Binary(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Ieee754Binary(node),
                );
            }
            opcode::kFloat64Sqrt => {
                return NodeMultiProcessor_eb94::Process_Float64Sqrt(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Float64Sqrt(node),
                );
            }
            opcode::kCheckedSmiIncrement => {
                return NodeMultiProcessor_eb94::Process_CheckedSmiIncrement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedSmiIncrement(node),
                );
            }
            opcode::kCheckedSmiDecrement => {
                return NodeMultiProcessor_eb94::Process_CheckedSmiDecrement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckedSmiDecrement(node),
                );
            }
            opcode::kGenericAdd => {
                return NodeMultiProcessor_eb94::Process_GenericAdd(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericAdd(node),
                );
            }
            opcode::kGenericSubtract => {
                return NodeMultiProcessor_eb94::Process_GenericSubtract(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericSubtract(node),
                );
            }
            opcode::kGenericMultiply => {
                return NodeMultiProcessor_eb94::Process_GenericMultiply(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericMultiply(node),
                );
            }
            opcode::kGenericDivide => {
                return NodeMultiProcessor_eb94::Process_GenericDivide(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericDivide(node),
                );
            }
            opcode::kGenericModulus => {
                return NodeMultiProcessor_eb94::Process_GenericModulus(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericModulus(node),
                );
            }
            opcode::kGenericExponentiate => {
                return NodeMultiProcessor_eb94::Process_GenericExponentiate(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericExponentiate(node),
                );
            }
            opcode::kGenericBitwiseAnd => {
                return NodeMultiProcessor_eb94::Process_GenericBitwiseAnd(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericBitwiseAnd(node),
                );
            }
            opcode::kGenericBitwiseOr => {
                return NodeMultiProcessor_eb94::Process_GenericBitwiseOr(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericBitwiseOr(node),
                );
            }
            opcode::kGenericBitwiseXor => {
                return NodeMultiProcessor_eb94::Process_GenericBitwiseXor(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericBitwiseXor(node),
                );
            }
            opcode::kGenericShiftLeft => {
                return NodeMultiProcessor_eb94::Process_GenericShiftLeft(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericShiftLeft(node),
                );
            }
            opcode::kGenericShiftRight => {
                return NodeMultiProcessor_eb94::Process_GenericShiftRight(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericShiftRight(node),
                );
            }
            opcode::kGenericShiftRightLogical => {
                return NodeMultiProcessor_eb94::Process_GenericShiftRightLogical(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericShiftRightLogical(node),
                );
            }
            opcode::kGenericBitwiseNot => {
                return NodeMultiProcessor_eb94::Process_GenericBitwiseNot(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericBitwiseNot(node),
                );
            }
            opcode::kGenericNegate => {
                return NodeMultiProcessor_eb94::Process_GenericNegate(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericNegate(node),
                );
            }
            opcode::kGenericIncrement => {
                return NodeMultiProcessor_eb94::Process_GenericIncrement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericIncrement(node),
                );
            }
            opcode::kGenericDecrement => {
                return NodeMultiProcessor_eb94::Process_GenericDecrement(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericDecrement(node),
                );
            }
            opcode::kGenericEqual => {
                return NodeMultiProcessor_eb94::Process_GenericEqual(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericEqual(node),
                );
            }
            opcode::kGenericStrictEqual => {
                return NodeMultiProcessor_eb94::Process_GenericStrictEqual(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericStrictEqual(node),
                );
            }
            opcode::kGenericLessThan => {
                return NodeMultiProcessor_eb94::Process_GenericLessThan(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericLessThan(node),
                );
            }
            opcode::kGenericLessThanOrEqual => {
                return NodeMultiProcessor_eb94::Process_GenericLessThanOrEqual(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericLessThanOrEqual(node),
                );
            }
            opcode::kGenericGreaterThan => {
                return NodeMultiProcessor_eb94::Process_GenericGreaterThan(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericGreaterThan(node),
                );
            }
            opcode::kGenericGreaterThanOrEqual => {
                return NodeMultiProcessor_eb94::Process_GenericGreaterThanOrEqual(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_GenericGreaterThanOrEqual(node),
                );
            }
            opcode::kBigIntBinaryOperation => {
                return NodeMultiProcessor_eb94::Process_BigIntBinaryOperation(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BigIntBinaryOperation(node),
                );
            }
            opcode::kBigIntCompare => {
                return NodeMultiProcessor_eb94::Process_BigIntCompare(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BigIntCompare(node),
                );
            }
            opcode::kBigIntNegate => {
                return NodeMultiProcessor_eb94::Process_BigIntNegate(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BigIntNegate(node),
                );
            }
            opcode::kBuiltinStringFromCharCode => {
                return NodeMultiProcessor_eb94::Process_BuiltinStringFromCharCode(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BuiltinStringFromCharCode(node),
                );
            }
            opcode::kBuiltinStringPrototypeCharCodeOrCodePointAt => {
                return NodeMultiProcessor_eb94::Process_e3a7(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_9129(node),
                );
            }
            opcode::kCreateFastArrayElements => {
                return NodeMultiProcessor_eb94::Process_CreateFastArrayElements(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CreateFastArrayElements(node),
                );
            }
            opcode::kNewConsString => {
                return NodeMultiProcessor_eb94::Process_NewConsString(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_NewConsString(node),
                );
            }
            opcode::kMapPrototypeGet => {
                return NodeMultiProcessor_eb94::Process_MapPrototypeGet(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_MapPrototypeGet(node),
                );
            }
            opcode::kMapPrototypeGetInt32Key => {
                return NodeMultiProcessor_eb94::Process_MapPrototypeGetInt32Key(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_MapPrototypeGetInt32Key(node),
                );
            }
            opcode::kSetPrototypeHas => {
                return NodeMultiProcessor_eb94::Process_SetPrototypeHas(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_SetPrototypeHas(node),
                );
            }
            opcode::kWeakMapPrototypeGet => {
                return NodeMultiProcessor_eb94::Process_WeakMapPrototypeGet(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_WeakMapPrototypeGet(node),
                );
            }
            opcode::kObjectIsArray => {
                return NodeMultiProcessor_eb94::Process_ObjectIsArray(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ObjectIsArray(node),
                );
            }
            opcode::kProcessWasmArgument => {
                return NodeMultiProcessor_eb94::Process_ProcessWasmArgument(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_ProcessWasmArgument(node),
                );
            }
            opcode::kAbort => {
                return NodeMultiProcessor_eb94::Process_Abort(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Abort(node),
                );
            }
            opcode::kReturn => {
                return NodeMultiProcessor_eb94::Process_Return(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Return(node),
                );
            }
            opcode::kDeopt => {
                return NodeMultiProcessor_eb94::Process_Deopt(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Deopt(node),
                );
            }
            opcode::kThrow => {
                return NodeMultiProcessor_eb94::Process_Throw(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Throw(node),
                );
            }
            opcode::kSwitch => {
                return NodeMultiProcessor_eb94::Process_Switch(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Switch(node),
                );
            }
            opcode::kBranchIfSmi => {
                return NodeMultiProcessor_eb94::Process_BranchIfSmi(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfSmi(node),
                );
            }
            opcode::kBranchIfRootConstant => {
                return NodeMultiProcessor_eb94::Process_BranchIfRootConstant(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfRootConstant(node),
                );
            }
            opcode::kBranchIfToBooleanTrue => {
                return NodeMultiProcessor_eb94::Process_BranchIfToBooleanTrue(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfToBooleanTrue(node),
                );
            }
            opcode::kBranchIfInt32ToBooleanTrue => {
                return NodeMultiProcessor_eb94::Process_BranchIfInt32ToBooleanTrue(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfInt32ToBooleanTrue(node),
                );
            }
            opcode::kBranchIfInt32BitwiseAndNonZero => {
                return NodeMultiProcessor_eb94::Process_BranchIfInt32BitwiseAndNonZero(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfInt32BitwiseAndNonZero(node),
                );
            }
            opcode::kBranchIfIntPtrToBooleanTrue => {
                return NodeMultiProcessor_eb94::Process_BranchIfIntPtrToBooleanTrue(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfIntPtrToBooleanTrue(node),
                );
            }
            opcode::kBranchIfFloat64ToBooleanTrue => {
                return NodeMultiProcessor_eb94::Process_BranchIfFloat64ToBooleanTrue(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfFloat64ToBooleanTrue(node),
                );
            }
            opcode::kBranchIfHoleyFloat64ToBooleanTrue => {
                return NodeMultiProcessor_eb94::Process_c83b(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_fbe2(node),
                );
            }
            opcode::kBranchIfFloat64IsHole => {
                return NodeMultiProcessor_eb94::Process_BranchIfFloat64IsHole(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfFloat64IsHole(node),
                );
            }
            opcode::kBranchIfFloat64IsUndefinedOrHole => {
                return NodeMultiProcessor_eb94::Process_BranchIfFloat64IsUndefinedOrHole(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfFloat64IsUndefinedOrHole(node),
                );
            }
            opcode::kBranchIfReferenceEqual => {
                return NodeMultiProcessor_eb94::Process_BranchIfReferenceEqual(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfReferenceEqual(node),
                );
            }
            opcode::kBranchIfInt32Compare => {
                return NodeMultiProcessor_eb94::Process_BranchIfInt32Compare(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfInt32Compare(node),
                );
            }
            opcode::kBranchIfUint32Compare => {
                return NodeMultiProcessor_eb94::Process_BranchIfUint32Compare(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfUint32Compare(node),
                );
            }
            opcode::kBranchIfFloat64Compare => {
                return NodeMultiProcessor_eb94::Process_BranchIfFloat64Compare(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfFloat64Compare(node),
                );
            }
            opcode::kBranchIfUndefinedOrNull => {
                return NodeMultiProcessor_eb94::Process_BranchIfUndefinedOrNull(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfUndefinedOrNull(node),
                );
            }
            opcode::kBranchIfUndetectable => {
                return NodeMultiProcessor_eb94::Process_BranchIfUndetectable(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfUndetectable(node),
                );
            }
            opcode::kBranchIfJSReceiver => {
                return NodeMultiProcessor_eb94::Process_BranchIfJSReceiver(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfJSReceiver(node),
                );
            }
            opcode::kBranchIfTypedArrayBounds => {
                return NodeMultiProcessor_eb94::Process_BranchIfTypedArrayBounds(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_BranchIfTypedArrayBounds(node),
                );
            }
            opcode::kJump => {
                return NodeMultiProcessor_eb94::Process_Jump(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_Jump(node),
                );
            }
            opcode::kCheckpointedJump => {
                return NodeMultiProcessor_eb94::Process_CheckpointedJump(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_CheckpointedJump(node),
                );
            }
            opcode::kJumpLoop => {
                return NodeMultiProcessor_eb94::Process_JumpLoop(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast_JumpLoop(node),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl NodeMultiProcessor {
    #[inline(always)]
    pub unsafe fn Process(this: *mut Self, node: *mut NodeBase) -> ProcessResult { process_result::kContinue }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMultiProcessor_eb94 {
    pub base: NodeMultiProcessor_SecondBackwardProcessor,
    pub processor_: FirstBackwardProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMultiProcessor_SecondBackwardProcessor {
    pub processor_: SecondBackwardProcessor,
}

impl NodeMultiProcessor_eb94 {
    #[inline]
    pub unsafe fn new_SecondBackwardProcessor(
        processor: FirstBackwardProcessor,
        processors: SecondBackwardProcessor,
    ) -> Self {
        Self { base: NodeMultiProcessor_SecondBackwardProcessor::new(processors), processor_: processor }
    }
}

impl NodeMultiProcessor_SecondBackwardProcessor {
    #[inline]
    pub unsafe fn new(processor: SecondBackwardProcessor) -> Self { Self { processor_: processor } }
}

impl NodeMultiProcessor_eb94 {
    // Forwards Process calls to each processor in the chain.
    // Forward processors receive (Node* node, const ProcessingState& state),
    // whereas backward processors receive only (Node* node).
    #[inline]
    pub unsafe fn Process_Abort(this: *mut Self, node: *mut Abort) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Abort(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Abort(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AllocateElementsArray(this: *mut Self, node: *mut AllocateElementsArray) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_AllocateElementsArray(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_AllocateElementsArray(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AllocationBlock(this: *mut Self, node: *mut AllocationBlock) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_AllocationBlock(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_AllocationBlock(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ArgumentsElements(this: *mut Self, node: *mut ArgumentsElements) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ArgumentsElements(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ArgumentsElements(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ArgumentsLength(this: *mut Self, node: *mut ArgumentsLength) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ArgumentsLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ArgumentsLength(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssertEscapeAnalysisElided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_AssertEscapeAnalysisElided(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_AssertEscapeAnalysisElided(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssertInt32(this: *mut Self, node: *mut AssertInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_AssertInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_AssertInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssertPeeled(this: *mut Self, node: *mut AssertPeeled) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_AssertPeeled(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_AssertPeeled(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssertRangeFloat64(this: *mut Self, node: *mut AssertRangeFloat64) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_AssertRangeFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_AssertRangeFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssertRangeInt32(this: *mut Self, node: *mut AssertRangeInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_AssertRangeInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_AssertRangeInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssumeMap(this: *mut Self, node: *mut AssumeMap) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_AssumeMap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_AssumeMap(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssumeType(this: *mut Self, node: *mut AssumeType) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_AssumeType(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_AssumeType(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation(this: *mut Self, node: *mut BigIntBinaryOperation) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BigIntBinaryOperation(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BigIntBinaryOperation(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare(this: *mut Self, node: *mut BigIntCompare) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BigIntCompare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BigIntCompare(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BigIntNegate(this: *mut Self, node: *mut BigIntNegate) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BigIntNegate(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BigIntNegate(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64Compare(this: *mut Self, node: *mut BranchIfFloat64Compare) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfFloat64Compare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfFloat64Compare(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsHole(this: *mut Self, node: *mut BranchIfFloat64IsHole) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfFloat64IsHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfFloat64IsHole(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfFloat64IsUndefinedOrHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfFloat64IsUndefinedOrHole(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfFloat64ToBooleanTrue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfFloat64ToBooleanTrue(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_c83b(this: *mut Self, node: *mut BranchIfHoleyFloat64ToBooleanTrue) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_a95d(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_1a1a(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32BitwiseAndNonZero(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfInt32BitwiseAndNonZero(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfInt32BitwiseAndNonZero(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32Compare(this: *mut Self, node: *mut BranchIfInt32Compare) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfInt32Compare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfInt32Compare(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfInt32ToBooleanTrue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfInt32ToBooleanTrue(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfIntPtrToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfIntPtrToBooleanTrue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfIntPtrToBooleanTrue(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfJSReceiver(this: *mut Self, node: *mut BranchIfJSReceiver) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfJSReceiver(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfJSReceiver(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfReferenceEqual(this: *mut Self, node: *mut BranchIfReferenceEqual) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfReferenceEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfReferenceEqual(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfRootConstant(this: *mut Self, node: *mut BranchIfRootConstant) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfRootConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfRootConstant(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfSmi(this: *mut Self, node: *mut BranchIfSmi) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfSmi(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfToBooleanTrue(this: *mut Self, node: *mut BranchIfToBooleanTrue) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfToBooleanTrue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfToBooleanTrue(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfTypedArrayBounds(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfTypedArrayBounds(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfTypedArrayBounds(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfUint32Compare(this: *mut Self, node: *mut BranchIfUint32Compare) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfUint32Compare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfUint32Compare(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndefinedOrNull(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfUndefinedOrNull(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfUndefinedOrNull(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndetectable(this: *mut Self, node: *mut BranchIfUndetectable) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BranchIfUndetectable(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BranchIfUndetectable(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_BuiltinStringFromCharCode(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_BuiltinStringFromCharCode(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_e3a7(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_1cf3(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_922d(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Call(this: *mut Self, node: *mut Call) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Call(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Call(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin(this: *mut Self, node: *mut CallBuiltin) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CallBuiltin(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CallBuiltin(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallForwardVarargs(this: *mut Self, node: *mut CallForwardVarargs) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CallForwardVarargs(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CallForwardVarargs(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallKnownApiFunction(this: *mut Self, node: *mut CallKnownApiFunction) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CallKnownApiFunction(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CallKnownApiFunction(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallKnownBuiltin(this: *mut Self, node: *mut CallKnownBuiltin) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CallKnownBuiltin(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CallKnownBuiltin(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallKnownJSFunction(this: *mut Self, node: *mut CallKnownJSFunction) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CallKnownJSFunction(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CallKnownJSFunction(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallRuntime(this: *mut Self, node: *mut CallRuntime) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CallRuntime(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CallRuntime(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallSelf(this: *mut Self, node: *mut CallSelf) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CallSelf(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CallSelf(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallWithArrayLike(this: *mut Self, node: *mut CallWithArrayLike) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CallWithArrayLike(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CallWithArrayLike(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallWithSpread(this: *mut Self, node: *mut CallWithSpread) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CallWithSpread(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CallWithSpread(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ChangeFloat64ToHoleyFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ChangeFloat64ToHoleyFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64(this: *mut Self, node: *mut ChangeInt32ToFloat64) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ChangeInt32ToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ChangeInt32ToFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ChangeInt32ToHoleyFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ChangeInt32ToHoleyFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ChangeIntPtrToFloat64(this: *mut Self, node: *mut ChangeIntPtrToFloat64) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ChangeIntPtrToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ChangeIntPtrToFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToFloat64(this: *mut Self, node: *mut ChangeUint32ToFloat64) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ChangeUint32ToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ChangeUint32ToFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ChangeUint32ToHoleyFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ChangeUint32ToHoleyFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckCacheIndicesNotCleared(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckCacheIndicesNotCleared(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckConstructResult(this: *mut Self, node: *mut CheckConstructResult) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckConstructResult(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckConstructResult(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckDerivedConstructResult(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckDerivedConstructResult(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckDerivedConstructResult(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckDetectableCallable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckDetectableCallable(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckDetectableCallable(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckDynamicValue(this: *mut Self, node: *mut CheckDynamicValue) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckDynamicValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckDynamicValue(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64IsSmi(this: *mut Self, node: *mut CheckFloat64IsSmi) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckFloat64IsSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckFloat64IsSmi(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64SameValue(this: *mut Self, node: *mut CheckFloat64SameValue) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckFloat64SameValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckFloat64SameValue(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckHeapObject(this: *mut Self, node: *mut CheckHeapObject) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckHeapObject(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckHeapObject(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64IsSmi(this: *mut Self, node: *mut CheckHoleyFloat64IsSmi) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckHoleyFloat64IsSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckHoleyFloat64IsSmi(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_5741(this: *mut Self, node: *mut CheckHoleyFloat64NotHoleOrUndefined) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_8097(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_598a(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckHomomorphicMap(this: *mut Self, node: *mut CheckHomomorphicMap) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckHomomorphicMap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckHomomorphicMap(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckInstanceType(this: *mut Self, node: *mut CheckInstanceType) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckInstanceType(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckInstanceType(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition(this: *mut Self, node: *mut CheckInt32Condition) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckInt32Condition(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckInt32Condition(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckInt32IsSmi(this: *mut Self, node: *mut CheckInt32IsSmi) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckInt32IsSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckInt32IsSmi(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckIntPtrIsSmi(this: *mut Self, node: *mut CheckIntPtrIsSmi) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckIntPtrIsSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckIntPtrIsSmi(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckJSDataViewBounds(this: *mut Self, node: *mut CheckJSDataViewBounds) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckJSDataViewBounds(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckJSDataViewBounds(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckJSReceiverOrNullOrUndefined(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckJSReceiverOrNullOrUndefined(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckMaglevType(this: *mut Self, node: *mut CheckMaglevType) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckMaglevType(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckMaglevType(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckMaps(this: *mut Self, node: *mut CheckMaps) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckMaps(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckMaps(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckMapsWithAlreadyLoadedMap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckMapsWithAlreadyLoadedMap(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration(this: *mut Self, node: *mut CheckMapsWithMigration) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckMapsWithMigration(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckMapsWithMigration(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckMapsWithMigrationAndDeopt(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckMapsWithMigrationAndDeopt(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckNotHole(this: *mut Self, node: *mut CheckNotHole) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckNotHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckNotHole(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckNotUndefined(this: *mut Self, node: *mut CheckNotUndefined) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckNotUndefined(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckNotUndefined(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckNumber(this: *mut Self, node: *mut CheckNumber) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckNumber(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckNumber(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckSmi(this: *mut Self, node: *mut CheckSmi) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckSmi(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckString(this: *mut Self, node: *mut CheckString) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckString(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball(this: *mut Self, node: *mut CheckStringOrOddball) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckStringOrOddball(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckStringOrOddball(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckStringOrStringWrapper(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckStringOrStringWrapper(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol(this: *mut Self, node: *mut CheckSymbol) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckSymbol(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckSymbol(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayBounds(this: *mut Self, node: *mut CheckTypedArrayBounds) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckTypedArrayBounds(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckTypedArrayBounds(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayValid(this: *mut Self, node: *mut CheckTypedArrayValid) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckTypedArrayValid(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckTypedArrayValid(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckUint32IsSmi(this: *mut Self, node: *mut CheckUint32IsSmi) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckUint32IsSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckUint32IsSmi(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckValue(this: *mut Self, node: *mut CheckValue) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckValue(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsInt32(this: *mut Self, node: *mut CheckValueEqualsInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckValueEqualsInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckValueEqualsInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString(this: *mut Self, node: *mut CheckValueEqualsString) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckValueEqualsString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckValueEqualsString(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToInt32(this: *mut Self, node: *mut CheckedFloat64ToInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedFloat64ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedFloat64ToInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedFloat64ToSmiSizedInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedFloat64ToSmiSizedInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToUint32(this: *mut Self, node: *mut CheckedFloat64ToUint32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedFloat64ToUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedFloat64ToUint32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedHoleyFloat64ToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedHoleyFloat64ToFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedHoleyFloat64ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedHoleyFloat64ToInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_e1a4(this: *mut Self, node: *mut CheckedHoleyFloat64ToSmiSizedInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_9102(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_a054(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedHoleyFloat64ToUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedHoleyFloat64ToUint32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedInt32ToUint32(this: *mut Self, node: *mut CheckedInt32ToUint32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedInt32ToUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedInt32ToUint32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToInt32(this: *mut Self, node: *mut CheckedIntPtrToInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedIntPtrToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedIntPtrToInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToUint32(this: *mut Self, node: *mut CheckedIntPtrToUint32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedIntPtrToUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedIntPtrToUint32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedInternalizedString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedInternalizedString(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedNumberOrOddballToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedNumberOrOddballToFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_f02f(this: *mut Self, node: *mut CheckedNumberOrOddballToHoleyFloat64) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_6672(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_a8a2(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_15d9(this: *mut Self, node: *mut CheckedNumberOrOddballToUint8Clamped) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ed71(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_3d10(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToFloat64(this: *mut Self, node: *mut CheckedNumberToFloat64) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedNumberToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedNumberToFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToInt32(this: *mut Self, node: *mut CheckedNumberToInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedNumberToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedNumberToInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex(this: *mut Self, node: *mut CheckedObjectToIndex) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedObjectToIndex(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedObjectToIndex(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiDecrement(this: *mut Self, node: *mut CheckedSmiDecrement) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedSmiDecrement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedSmiDecrement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiIncrement(this: *mut Self, node: *mut CheckedSmiIncrement) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedSmiIncrement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedSmiIncrement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32(this: *mut Self, node: *mut CheckedSmiSizedInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedSmiSizedInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedSmiSizedInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagFloat64(this: *mut Self, node: *mut CheckedSmiTagFloat64) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedSmiTagFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedSmiTagFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedSmiTagHoleyFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedSmiTagHoleyFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagInt32(this: *mut Self, node: *mut CheckedSmiTagInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedSmiTagInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedSmiTagInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagIntPtr(this: *mut Self, node: *mut CheckedSmiTagIntPtr) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedSmiTagIntPtr(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedSmiTagIntPtr(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagUint32(this: *mut Self, node: *mut CheckedSmiTagUint32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedSmiTagUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedSmiTagUint32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiUntag(this: *mut Self, node: *mut CheckedSmiUntag) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedSmiUntag(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedSmiUntag(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedUint32ToInt32(this: *mut Self, node: *mut CheckedUint32ToInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckedUint32ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckedUint32ToInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckpointedJump(this: *mut Self, node: *mut CheckpointedJump) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CheckpointedJump(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CheckpointedJump(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ConsStringMap(this: *mut Self, node: *mut ConsStringMap) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ConsStringMap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ConsStringMap(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ConstantGapMove(this: *mut Self, node: *mut ConstantGapMove) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ConstantGapMove(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ConstantGapMove(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Construct(this: *mut Self, node: *mut Construct) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Construct(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Construct(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ConstructForwardVarargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ConstructForwardVarargs(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ConstructForwardVarargs(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ConstructWithSpread(this: *mut Self, node: *mut ConstructWithSpread) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ConstructWithSpread(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ConstructWithSpread(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ConvertHoleToUndefined(this: *mut Self, node: *mut ConvertHoleToUndefined) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ConvertHoleToUndefined(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ConvertHoleToUndefined(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ConvertReceiver(this: *mut Self, node: *mut ConvertReceiver) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ConvertReceiver(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ConvertReceiver(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateArrayLiteral(this: *mut Self, node: *mut CreateArrayLiteral) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CreateArrayLiteral(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CreateArrayLiteral(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateClosure(this: *mut Self, node: *mut CreateClosure) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CreateClosure(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CreateClosure(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateFastArrayElements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CreateFastArrayElements(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CreateFastArrayElements(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateFunctionContext(this: *mut Self, node: *mut CreateFunctionContext) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CreateFunctionContext(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CreateFunctionContext(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateObjectLiteral(this: *mut Self, node: *mut CreateObjectLiteral) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CreateObjectLiteral(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CreateObjectLiteral(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateRegExpLiteral(this: *mut Self, node: *mut CreateRegExpLiteral) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CreateRegExpLiteral(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CreateRegExpLiteral(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateShallowArrayLiteral(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CreateShallowArrayLiteral(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CreateShallowArrayLiteral(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateShallowObjectLiteral(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_CreateShallowObjectLiteral(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_CreateShallowObjectLiteral(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Dead(this: *mut Self, node: *mut Dead) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Dead(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Dead(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_DeadValue(this: *mut Self, node: *mut DeadValue) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_DeadValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_DeadValue(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_DebugBreak(this: *mut Self, node: *mut DebugBreak) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_DebugBreak(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_DebugBreak(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_DefineKeyedOwnGeneric(this: *mut Self, node: *mut DefineKeyedOwnGeneric) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_DefineKeyedOwnGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_DefineKeyedOwnGeneric(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_DefineNamedOwnGeneric(this: *mut Self, node: *mut DefineNamedOwnGeneric) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_DefineNamedOwnGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_DefineNamedOwnGeneric(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_DeleteProperty(this: *mut Self, node: *mut DeleteProperty) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_DeleteProperty(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_DeleteProperty(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Deopt(this: *mut Self, node: *mut Deopt) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Deopt(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Deopt(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_EnsureWritableFastElements(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_EnsureWritableFastElements(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ExtendPropertiesBackingStore(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ExtendPropertiesBackingStore(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ExtendPropertiesBackingStore(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_FastCreateClosure(this: *mut Self, node: *mut FastCreateClosure) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_FastCreateClosure(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_FastCreateClosure(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Abs(this: *mut Self, node: *mut Float64Abs) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Abs(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Abs(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Add(this: *mut Self, node: *mut Float64Add) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Add(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Add(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Compare(this: *mut Self, node: *mut Float64Compare) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Compare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Compare(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Constant(this: *mut Self, node: *mut Float64Constant) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Constant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Constant(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64CountLeadingZeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64CountLeadingZeros(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64CountLeadingZeros(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Divide(this: *mut Self, node: *mut Float64Divide) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Divide(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Divide(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Exponentiate(this: *mut Self, node: *mut Float64Exponentiate) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Exponentiate(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Exponentiate(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary(this: *mut Self, node: *mut Float64Ieee754Binary) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Ieee754Binary(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Ieee754Binary(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary(this: *mut Self, node: *mut Float64Ieee754Unary) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Ieee754Unary(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Ieee754Unary(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Max(this: *mut Self, node: *mut Float64Max) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Max(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Max(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Min(this: *mut Self, node: *mut Float64Min) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Min(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Min(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Modulus(this: *mut Self, node: *mut Float64Modulus) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Modulus(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Modulus(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply(this: *mut Self, node: *mut Float64Multiply) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Multiply(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Multiply(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Negate(this: *mut Self, node: *mut Float64Negate) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Negate(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Negate(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Round(this: *mut Self, node: *mut Float64Round) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Round(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Round(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64RoundToFloat32(this: *mut Self, node: *mut Float64RoundToFloat32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64RoundToFloat32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64RoundToFloat32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64SameValue(this: *mut Self, node: *mut Float64SameValue) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64SameValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64SameValue(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64SpeculateSafeAdd(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64SpeculateSafeAdd(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Sqrt(this: *mut Self, node: *mut Float64Sqrt) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Sqrt(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Sqrt(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract(this: *mut Self, node: *mut Float64Subtract) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64Subtract(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64Subtract(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64ToBoolean(this: *mut Self, node: *mut Float64ToBoolean) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64ToBoolean(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64ToBoolean(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64ToSilencedFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64ToSilencedFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64ToString(this: *mut Self, node: *mut Float64ToString) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64ToString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64ToString(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged(this: *mut Self, node: *mut Float64ToTagged) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64ToTagged(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64ToTagged(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64ToUint8Clamped(this: *mut Self, node: *mut Float64ToUint8Clamped) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Float64ToUint8Clamped(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Float64ToUint8Clamped(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ForInNext(this: *mut Self, node: *mut ForInNext) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ForInNext(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ForInNext(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ForInPrepare(this: *mut Self, node: *mut ForInPrepare) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ForInPrepare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ForInPrepare(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_FulfillPromise(this: *mut Self, node: *mut FulfillPromise) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_FulfillPromise(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_FulfillPromise(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_FunctionEntryStackCheck(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_FunctionEntryStackCheck(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_FunctionEntryStackCheck(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GapMove(this: *mut Self, node: *mut GapMove) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GapMove(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GapMove(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GeneratorRestoreRegister(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GeneratorRestoreRegister(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GeneratorRestoreRegister(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GeneratorStore(this: *mut Self, node: *mut GeneratorStore) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GeneratorStore(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GeneratorStore(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericAdd(this: *mut Self, node: *mut GenericAdd) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericAdd(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericAdd(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseAnd(this: *mut Self, node: *mut GenericBitwiseAnd) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericBitwiseAnd(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericBitwiseAnd(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseNot(this: *mut Self, node: *mut GenericBitwiseNot) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericBitwiseNot(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericBitwiseNot(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseOr(this: *mut Self, node: *mut GenericBitwiseOr) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericBitwiseOr(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericBitwiseOr(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseXor(this: *mut Self, node: *mut GenericBitwiseXor) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericBitwiseXor(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericBitwiseXor(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericDecrement(this: *mut Self, node: *mut GenericDecrement) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericDecrement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericDecrement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericDivide(this: *mut Self, node: *mut GenericDivide) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericDivide(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericDivide(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericEqual(this: *mut Self, node: *mut GenericEqual) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericEqual(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericExponentiate(this: *mut Self, node: *mut GenericExponentiate) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericExponentiate(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericExponentiate(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThan(this: *mut Self, node: *mut GenericGreaterThan) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericGreaterThan(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericGreaterThan(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThanOrEqual(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericGreaterThanOrEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericGreaterThanOrEqual(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericIncrement(this: *mut Self, node: *mut GenericIncrement) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericIncrement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericIncrement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericLessThan(this: *mut Self, node: *mut GenericLessThan) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericLessThan(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericLessThan(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericLessThanOrEqual(this: *mut Self, node: *mut GenericLessThanOrEqual) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericLessThanOrEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericLessThanOrEqual(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericModulus(this: *mut Self, node: *mut GenericModulus) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericModulus(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericModulus(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericMultiply(this: *mut Self, node: *mut GenericMultiply) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericMultiply(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericMultiply(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericNegate(this: *mut Self, node: *mut GenericNegate) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericNegate(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericNegate(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericShiftLeft(this: *mut Self, node: *mut GenericShiftLeft) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericShiftLeft(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericShiftLeft(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRight(this: *mut Self, node: *mut GenericShiftRight) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericShiftRight(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericShiftRight(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRightLogical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericShiftRightLogical(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericShiftRightLogical(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericStrictEqual(this: *mut Self, node: *mut GenericStrictEqual) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericStrictEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericStrictEqual(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericSubtract(this: *mut Self, node: *mut GenericSubtract) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GenericSubtract(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GenericSubtract(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_56b0(this: *mut Self, node: *mut GetContinuationPreservedEmbedderData) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_d2b3(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_2d67(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GetIterator(this: *mut Self, node: *mut GetIterator) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GetIterator(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GetIterator(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GetKeyedGeneric(this: *mut Self, node: *mut GetKeyedGeneric) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GetKeyedGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GetKeyedGeneric(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GetSecondReturnedValue(this: *mut Self, node: *mut GetSecondReturnedValue) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GetSecondReturnedValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GetSecondReturnedValue(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GetTemplateObject(this: *mut Self, node: *mut GetTemplateObject) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_GetTemplateObject(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_GetTemplateObject(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_HandleNoHeapWritesInterrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_HandleNoHeapWritesInterrupt(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_HandleNoHeapWritesInterrupt(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_HasInPrototypeChain(this: *mut Self, node: *mut HasInPrototypeChain) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_HasInPrototypeChain(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_HasInPrototypeChain(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_HeapConstant(this: *mut Self, node: *mut HeapConstant) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_HeapConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_HeapConstant(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64Constant(this: *mut Self, node: *mut HoleyFloat64Constant) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_HoleyFloat64Constant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_HoleyFloat64Constant(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_HoleyFloat64IsUndefinedOrHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_HoleyFloat64IsUndefinedOrHole(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged(this: *mut Self, node: *mut HoleyFloat64ToTagged) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_HoleyFloat64ToTagged(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_HoleyFloat64ToTagged(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Identity(this: *mut Self, node: *mut Identity) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Identity(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Identity(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_InitialValue(this: *mut Self, node: *mut InitialValue) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_InitialValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_InitialValue(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_InlinedAllocation(this: *mut Self, node: *mut InlinedAllocation) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_InlinedAllocation(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_InlinedAllocation(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32AbsWithOverflow(this: *mut Self, node: *mut Int32AbsWithOverflow) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32AbsWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32AbsWithOverflow(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Add(this: *mut Self, node: *mut Int32Add) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32Add(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32Add(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow(this: *mut Self, node: *mut Int32AddWithOverflow) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32AddWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32AddWithOverflow(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd(this: *mut Self, node: *mut Int32BitwiseAnd) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32BitwiseAnd(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32BitwiseAnd(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseNot(this: *mut Self, node: *mut Int32BitwiseNot) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32BitwiseNot(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32BitwiseNot(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr(this: *mut Self, node: *mut Int32BitwiseOr) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32BitwiseOr(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32BitwiseOr(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor(this: *mut Self, node: *mut Int32BitwiseXor) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32BitwiseXor(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32BitwiseXor(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Compare(this: *mut Self, node: *mut Int32Compare) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32Compare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32Compare(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Constant(this: *mut Self, node: *mut Int32Constant) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32Constant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32Constant(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32CountLeadingZeros(this: *mut Self, node: *mut Int32CountLeadingZeros) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32CountLeadingZeros(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32CountLeadingZeros(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Decrement(this: *mut Self, node: *mut Int32Decrement) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32Decrement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32Decrement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32DecrementWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32DecrementWithOverflow(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Divide(this: *mut Self, node: *mut Int32Divide) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32Divide(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32Divide(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32DivideWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32DivideWithOverflow(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Increment(this: *mut Self, node: *mut Int32Increment) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32Increment(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32Increment(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32IncrementWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32IncrementWithOverflow(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32ModulusWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32ModulusWithOverflow(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Multiply(this: *mut Self, node: *mut Int32Multiply) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32Multiply(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32Multiply(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyOverflownBits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32MultiplyOverflownBits(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32MultiplyOverflownBits(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32MultiplyWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32MultiplyWithOverflow(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32NegateWithOverflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32NegateWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32NegateWithOverflow(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft(this: *mut Self, node: *mut Int32ShiftLeft) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32ShiftLeft(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32ShiftLeft(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight(this: *mut Self, node: *mut Int32ShiftRight) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32ShiftRight(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32ShiftRight(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical(this: *mut Self, node: *mut Int32ShiftRightLogical) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32ShiftRightLogical(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32ShiftRightLogical(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Subtract(this: *mut Self, node: *mut Int32Subtract) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32Subtract(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32Subtract(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32SubtractWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32SubtractWithOverflow(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ToBoolean(this: *mut Self, node: *mut Int32ToBoolean) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32ToBoolean(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32ToBoolean(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber(this: *mut Self, node: *mut Int32ToNumber) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32ToNumber(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32ToNumber(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ToString(this: *mut Self, node: *mut Int32ToString) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32ToString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32ToString(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ToUint8Clamped(this: *mut Self, node: *mut Int32ToUint8Clamped) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Int32ToUint8Clamped(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Int32ToUint8Clamped(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_IntPtrConstant(this: *mut Self, node: *mut IntPtrConstant) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_IntPtrConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_IntPtrConstant(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_IntPtrToBoolean(this: *mut Self, node: *mut IntPtrToBoolean) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_IntPtrToBoolean(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_IntPtrToBoolean(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_IntPtrToNumber(this: *mut Self, node: *mut IntPtrToNumber) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_IntPtrToNumber(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_IntPtrToNumber(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Jump(this: *mut Self, node: *mut Jump) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Jump(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Jump(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_JumpLoop(this: *mut Self, node: *mut JumpLoop) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_JumpLoop(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_JumpLoop(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot(this: *mut Self, node: *mut LoadContextSlot) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadContextSlot(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadContextSlot(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlotNoCells(this: *mut Self, node: *mut LoadContextSlotNoCells) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadContextSlotNoCells(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadContextSlotNoCells(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewByteLength(this: *mut Self, node: *mut LoadDataViewByteLength) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadDataViewByteLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadDataViewByteLength(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewDataPointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadDataViewDataPointer(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadDataViewDataPointer(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadDictionaryField(this: *mut Self, node: *mut LoadDictionaryField) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadDictionaryField(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadDictionaryField(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_75fe(this: *mut Self, node: *mut LoadDoubleConstantTypedArrayElement) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_b5b6(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_8c94(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleDataViewElement(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadDoubleDataViewElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadDoubleDataViewElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadDoubleTypedArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadDoubleTypedArrayElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadEnumCacheLength(this: *mut Self, node: *mut LoadEnumCacheLength) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadEnumCacheLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadEnumCacheLength(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement(this: *mut Self, node: *mut LoadFixedArrayElement) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadFixedArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadFixedArrayElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadFixedDoubleArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadFixedDoubleArrayElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadFloat64(this: *mut Self, node: *mut LoadFloat64) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadGlobal(this: *mut Self, node: *mut LoadGlobal) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadGlobal(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadGlobal(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadHoleyFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadHoleyFixedDoubleArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadHoleyFixedDoubleArrayElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadInt32(this: *mut Self, node: *mut LoadInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadInt32DataViewElement(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadInt32DataViewElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadInt32DataViewElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadNamedFromSuperGeneric(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadNamedFromSuperGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadNamedFromSuperGeneric(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadNamedGeneric(this: *mut Self, node: *mut LoadNamedGeneric) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadNamedGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadNamedGeneric(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_bc21(this: *mut Self, node: *mut LoadSignedIntConstantTypedArrayElement) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_37f2(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_99f9(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadSignedIntTypedArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadSignedIntTypedArrayElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField(this: *mut Self, node: *mut LoadTaggedField) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadTaggedField(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadTaggedField(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedFieldByFieldIndex(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadTaggedFieldByFieldIndex(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadTaggedFieldByFieldIndex(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadTypedArrayLength(this: *mut Self, node: *mut LoadTypedArrayLength) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadTypedArrayLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadTypedArrayLength(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadUint32DataViewElement(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadUint32DataViewElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadUint32DataViewElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_4eda(this: *mut Self, node: *mut LoadUnsignedIntConstantTypedArrayElement) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_22d0(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_394e(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LoadUnsignedIntTypedArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LoadUnsignedIntTypedArrayElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LogicalNot(this: *mut Self, node: *mut LogicalNot) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_LogicalNot(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_LogicalNot(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_MajorGCForCompilerTesting(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_MajorGCForCompilerTesting(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_MajorGCForCompilerTesting(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGet(this: *mut Self, node: *mut MapPrototypeGet) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_MapPrototypeGet(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_MapPrototypeGet(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGetInt32Key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_MapPrototypeGetInt32Key(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_MapPrototypeGetInt32Key(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements(this: *mut Self, node: *mut MaybeGrowFastElements) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_MaybeGrowFastElements(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_MaybeGrowFastElements(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded(this: *mut Self, node: *mut MigrateMapIfNeeded) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_MigrateMapIfNeeded(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_MigrateMapIfNeeded(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_NewConsString(this: *mut Self, node: *mut NewConsString) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_NewConsString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_NewConsString(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_NumberToString(this: *mut Self, node: *mut NumberToString) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_NumberToString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_NumberToString(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ObjectIsArray(this: *mut Self, node: *mut ObjectIsArray) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ObjectIsArray(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ObjectIsArray(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Phi(this: *mut Self, node: *mut Phi) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Phi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Phi(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ProcessWasmArgument(this: *mut Self, node: *mut ProcessWasmArgument) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ProcessWasmArgument(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ProcessWasmArgument(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ReduceInterruptBudgetForLoop(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ReduceInterruptBudgetForLoop(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForReturn(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ReduceInterruptBudgetForReturn(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ReduceInterruptBudgetForReturn(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_RegisterInput(this: *mut Self, node: *mut RegisterInput) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_RegisterInput(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_RegisterInput(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_RestLength(this: *mut Self, node: *mut RestLength) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_RestLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_RestLength(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Retain(this: *mut Self, node: *mut Retain) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Retain(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Retain(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Return(this: *mut Self, node: *mut Return) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Return(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Return(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue(this: *mut Self, node: *mut ReturnedValue) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ReturnedValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ReturnedValue(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_RootConstant(this: *mut Self, node: *mut RootConstant) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_RootConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_RootConstant(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_542e(this: *mut Self, node: *mut SetContinuationPreservedEmbedderData) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_104a(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_7471(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_SetKeyedGeneric(this: *mut Self, node: *mut SetKeyedGeneric) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_SetKeyedGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_SetKeyedGeneric(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_SetNamedGeneric(this: *mut Self, node: *mut SetNamedGeneric) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_SetNamedGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_SetNamedGeneric(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_SetPendingMessage(this: *mut Self, node: *mut SetPendingMessage) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_SetPendingMessage(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_SetPendingMessage(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_SetPrototypeHas(this: *mut Self, node: *mut SetPrototypeHas) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_SetPrototypeHas(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_SetPrototypeHas(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_SmiConstant(this: *mut Self, node: *mut SmiConstant) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_SmiConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_SmiConstant(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_SmiToString(this: *mut Self, node: *mut SmiToString) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_SmiToString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_SmiToString(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreContextSlotWithWriteBarrier(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreContextSlotWithWriteBarrier(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_5543(this: *mut Self, node: *mut StoreDoubleConstantTypedArrayElement) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_eea6(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_34cb(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleDataViewElement(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreDoubleDataViewElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreDoubleDataViewElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreDoubleTypedArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreDoubleTypedArrayElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_20f4(this: *mut Self, node: *mut StoreFixedArrayElementNoWriteBarrier) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_4c30(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_d21b(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_6d99(this: *mut Self, node: *mut StoreFixedArrayElementWithWriteBarrier) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_c2d8(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_8e35(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreFixedDoubleArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreFixedDoubleArrayElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayHole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreFixedDoubleArrayHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreFixedDoubleArrayHole(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_29d5(this: *mut Self, node: *mut StoreFixedHoleyDoubleArrayElement) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_97f9(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_d4e2(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64(this: *mut Self, node: *mut StoreFloat64) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64ContextCell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreFloat64ContextCell(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreFloat64ContextCell(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreGlobal(this: *mut Self, node: *mut StoreGlobal) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreGlobal(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreGlobal(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreInArrayLiteralGeneric(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreInArrayLiteralGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreInArrayLiteralGeneric(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreInt32(this: *mut Self, node: *mut StoreInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreInt32ContextCell(this: *mut Self, node: *mut StoreInt32ContextCell) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreInt32ContextCell(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreInt32ContextCell(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreInt32DataViewElement(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreInt32DataViewElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreInt32DataViewElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_78d6(this: *mut Self, node: *mut StoreIntConstantTypedArrayElement) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_487a(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_0b86(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreIntTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreIntTypedArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreIntTypedArrayElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreMap(this: *mut Self, node: *mut StoreMap) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreMap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreMap(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell(this: *mut Self, node: *mut StoreSmiContextCell) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreSmiContextCell(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreSmiContextCell(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreTaggedFieldNoWriteBarrier(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreTaggedFieldNoWriteBarrier(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StoreTaggedFieldWithWriteBarrier(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StoreTaggedFieldWithWriteBarrier(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_beec(this: *mut Self, node: *mut StoreTrustedPointerFieldWithWriteBarrier) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_cf56(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_3d9a(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringAt(this: *mut Self, node: *mut StringAt) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StringAt(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StringAt(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringConcat(this: *mut Self, node: *mut StringConcat) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StringConcat(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StringConcat(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringEqual(this: *mut Self, node: *mut StringEqual) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StringEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StringEqual(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringIndexOf(this: *mut Self, node: *mut StringIndexOf) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StringIndexOf(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StringIndexOf(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringLength(this: *mut Self, node: *mut StringLength) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StringLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StringLength(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringLocaleCompareIntl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StringLocaleCompareIntl(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StringLocaleCompareIntl(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringSlice(this: *mut Self, node: *mut StringSlice) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StringSlice(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StringSlice(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringSubstring(this: *mut Self, node: *mut StringSubstring) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_StringSubstring(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_StringSubstring(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Switch(this: *mut Self, node: *mut Switch) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Switch(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Switch(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TaggedCountLeadingZeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TaggedCountLeadingZeros(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TaggedCountLeadingZeros(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TaggedEqual(this: *mut Self, node: *mut TaggedEqual) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TaggedEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TaggedEqual(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TaggedIndexConstant(this: *mut Self, node: *mut TaggedIndexConstant) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TaggedIndexConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TaggedIndexConstant(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TaggedNotEqual(this: *mut Self, node: *mut TaggedNotEqual) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TaggedNotEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TaggedNotEqual(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TestInstanceOf(this: *mut Self, node: *mut TestInstanceOf) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TestInstanceOf(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TestInstanceOf(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TestTypeOf(this: *mut Self, node: *mut TestTypeOf) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TestTypeOf(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TestTypeOf(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TestUndetectable(this: *mut Self, node: *mut TestUndetectable) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TestUndetectable(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TestUndetectable(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Throw(this: *mut Self, node: *mut Throw) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Throw(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Throw(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotCallable(this: *mut Self, node: *mut ThrowIfNotCallable) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ThrowIfNotCallable(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ThrowIfNotCallable(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotSuperConstructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ThrowIfNotSuperConstructor(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ThrowIfNotSuperConstructor(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ThrowReferenceErrorIfTdzHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ThrowReferenceErrorIfTdzHole(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_2c78(this: *mut Self, node: *mut ThrowSuperAlreadyCalledIfNotTdzHole) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_2577(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ff6e(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperNotCalledIfTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ThrowSuperNotCalledIfTdzHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ThrowSuperNotCalledIfTdzHole(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ToBoolean(this: *mut Self, node: *mut ToBoolean) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ToBoolean(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ToBoolean(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ToBooleanLogicalNot(this: *mut Self, node: *mut ToBooleanLogicalNot) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ToBooleanLogicalNot(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ToBooleanLogicalNot(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ToName(this: *mut Self, node: *mut ToName) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ToName(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ToName(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ToNumberOrNumeric(this: *mut Self, node: *mut ToNumberOrNumeric) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ToNumberOrNumeric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ToNumberOrNumeric(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ToObject(this: *mut Self, node: *mut ToObject) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ToObject(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ToObject(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ToString(this: *mut Self, node: *mut ToString) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_ToString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_ToString(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TransitionAndStoreArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TransitionAndStoreArrayElement(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind(this: *mut Self, node: *mut TransitionElementsKind) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TransitionElementsKind(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TransitionElementsKind(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TransitionElementsKindOrCheckMap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TransitionElementsKindOrCheckMap(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Trap(this: *mut Self, node: *mut Trap) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Trap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Trap(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_4562(this: *mut Self, node: *mut TruncateCheckedNumberAsSafeIntToInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_fbf0(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_7222(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_03c8(this: *mut Self, node: *mut TruncateCheckedNumberOrOddballToInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_790d(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_7672(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TruncateFloat64AsSafeIntToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TruncateFloat64AsSafeIntToInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32(this: *mut Self, node: *mut TruncateFloat64ToInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TruncateFloat64ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TruncateFloat64ToInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ae78(this: *mut Self, node: *mut TruncateHoleyFloat64AsSafeIntToInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_4d84(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_2ede(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TruncateHoleyFloat64ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TruncateHoleyFloat64ToInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TruncateUint32ToInt32(this: *mut Self, node: *mut TruncateUint32ToInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TruncateUint32ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TruncateUint32ToInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_560b(this: *mut Self, node: *mut TruncateUnsafeNumberAsSafeIntToInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_2456(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_becc(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_e26b(this: *mut Self, node: *mut TruncateUnsafeNumberOrOddballToInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_b88b(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_46ec(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TrustedConstant(this: *mut Self, node: *mut TrustedConstant) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TrustedConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TrustedConstant(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TurbofanStaticAssert(this: *mut Self, node: *mut TurbofanStaticAssert) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_TurbofanStaticAssert(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_TurbofanStaticAssert(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Uint32Constant(this: *mut Self, node: *mut Uint32Constant) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Uint32Constant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Uint32Constant(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Uint32ToNumber(this: *mut Self, node: *mut Uint32ToNumber) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Uint32ToNumber(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Uint32ToNumber(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Uint32ToUint8Clamped(this: *mut Self, node: *mut Uint32ToUint8Clamped) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_Uint32ToUint8Clamped(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_Uint32ToUint8Clamped(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnsafeFloat64ToHoleyFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnsafeFloat64ToHoleyFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32(this: *mut Self, node: *mut UnsafeFloat64ToInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnsafeFloat64ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnsafeFloat64ToInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnsafeHoleyFloat64ToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnsafeHoleyFloat64ToFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnsafeHoleyFloat64ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnsafeHoleyFloat64ToInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeInt32ToUint32(this: *mut Self, node: *mut UnsafeInt32ToUint32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnsafeInt32ToUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnsafeInt32ToUint32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnsafeNumberOrOddballToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnsafeNumberOrOddballToFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_9811(this: *mut Self, node: *mut UnsafeNumberOrOddballToHoleyFloat64) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_dabc(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_1fd1(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberToFloat64(this: *mut Self, node: *mut UnsafeNumberToFloat64) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnsafeNumberToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnsafeNumberToFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagFloat64(this: *mut Self, node: *mut UnsafeSmiTagFloat64) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnsafeSmiTagFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnsafeSmiTagFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
    ) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnsafeSmiTagHoleyFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnsafeSmiTagHoleyFloat64(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagInt32(this: *mut Self, node: *mut UnsafeSmiTagInt32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnsafeSmiTagInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnsafeSmiTagInt32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagIntPtr(this: *mut Self, node: *mut UnsafeSmiTagIntPtr) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnsafeSmiTagIntPtr(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnsafeSmiTagIntPtr(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagUint32(this: *mut Self, node: *mut UnsafeSmiTagUint32) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnsafeSmiTagUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnsafeSmiTagUint32(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiUntag(this: *mut Self, node: *mut UnsafeSmiUntag) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnsafeSmiUntag(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnsafeSmiUntag(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnwrapStringWrapper(this: *mut Self, node: *mut UnwrapStringWrapper) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UnwrapStringWrapper(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UnwrapStringWrapper(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UpdateJSArrayLength(this: *mut Self, node: *mut UpdateJSArrayLength) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_UpdateJSArrayLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_UpdateJSArrayLength(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_VirtualObject(this: *mut Self, node: *mut VirtualObject) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_VirtualObject(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_VirtualObject(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_WeakMapPrototypeGet(this: *mut Self, node: *mut WeakMapPrototypeGet) -> ProcessResult {
        let res = FirstBackwardProcessor::Process_WeakMapPrototypeGet(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::Process_WeakMapPrototypeGet(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    node,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl NodeMultiProcessor_SecondBackwardProcessor {
    #[inline]
    pub unsafe fn Process_Abort(this: *mut Self, node: *mut Abort) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Abort(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AllocateElementsArray(this: *mut Self, node: *mut AllocateElementsArray) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_AllocateElementsArray(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AllocationBlock(this: *mut Self, node: *mut AllocationBlock) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_AllocationBlock(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ArgumentsElements(this: *mut Self, node: *mut ArgumentsElements) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ArgumentsElements(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ArgumentsLength(this: *mut Self, node: *mut ArgumentsLength) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ArgumentsLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssertEscapeAnalysisElided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_AssertEscapeAnalysisElided(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssertInt32(this: *mut Self, node: *mut AssertInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_AssertInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssertPeeled(this: *mut Self, node: *mut AssertPeeled) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_AssertPeeled(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssertRangeFloat64(this: *mut Self, node: *mut AssertRangeFloat64) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_AssertRangeFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssertRangeInt32(this: *mut Self, node: *mut AssertRangeInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_AssertRangeInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssumeMap(this: *mut Self, node: *mut AssumeMap) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_AssumeMap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_AssumeType(this: *mut Self, node: *mut AssumeType) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_AssumeType(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation(this: *mut Self, node: *mut BigIntBinaryOperation) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BigIntBinaryOperation(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare(this: *mut Self, node: *mut BigIntCompare) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BigIntCompare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BigIntNegate(this: *mut Self, node: *mut BigIntNegate) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BigIntNegate(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64Compare(this: *mut Self, node: *mut BranchIfFloat64Compare) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfFloat64Compare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsHole(this: *mut Self, node: *mut BranchIfFloat64IsHole) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfFloat64IsHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfFloat64IsUndefinedOrHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfFloat64ToBooleanTrue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_1a1a(this: *mut Self, node: *mut BranchIfHoleyFloat64ToBooleanTrue) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_a339(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32BitwiseAndNonZero(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfInt32BitwiseAndNonZero(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32Compare(this: *mut Self, node: *mut BranchIfInt32Compare) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfInt32Compare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfInt32ToBooleanTrue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfIntPtrToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfIntPtrToBooleanTrue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfJSReceiver(this: *mut Self, node: *mut BranchIfJSReceiver) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfJSReceiver(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfReferenceEqual(this: *mut Self, node: *mut BranchIfReferenceEqual) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfReferenceEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfRootConstant(this: *mut Self, node: *mut BranchIfRootConstant) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfRootConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfSmi(this: *mut Self, node: *mut BranchIfSmi) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfToBooleanTrue(this: *mut Self, node: *mut BranchIfToBooleanTrue) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfToBooleanTrue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfTypedArrayBounds(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfTypedArrayBounds(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfUint32Compare(this: *mut Self, node: *mut BranchIfUint32Compare) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfUint32Compare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndefinedOrNull(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfUndefinedOrNull(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndetectable(this: *mut Self, node: *mut BranchIfUndetectable) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BranchIfUndetectable(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_BuiltinStringFromCharCode(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_922d(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_0aba(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Call(this: *mut Self, node: *mut Call) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Call(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin(this: *mut Self, node: *mut CallBuiltin) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CallBuiltin(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallForwardVarargs(this: *mut Self, node: *mut CallForwardVarargs) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CallForwardVarargs(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallKnownApiFunction(this: *mut Self, node: *mut CallKnownApiFunction) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CallKnownApiFunction(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallKnownBuiltin(this: *mut Self, node: *mut CallKnownBuiltin) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CallKnownBuiltin(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallKnownJSFunction(this: *mut Self, node: *mut CallKnownJSFunction) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CallKnownJSFunction(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallRuntime(this: *mut Self, node: *mut CallRuntime) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CallRuntime(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallSelf(this: *mut Self, node: *mut CallSelf) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CallSelf(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallWithArrayLike(this: *mut Self, node: *mut CallWithArrayLike) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CallWithArrayLike(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CallWithSpread(this: *mut Self, node: *mut CallWithSpread) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CallWithSpread(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ChangeFloat64ToHoleyFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64(this: *mut Self, node: *mut ChangeInt32ToFloat64) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ChangeInt32ToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ChangeInt32ToHoleyFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ChangeIntPtrToFloat64(this: *mut Self, node: *mut ChangeIntPtrToFloat64) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ChangeIntPtrToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToFloat64(this: *mut Self, node: *mut ChangeUint32ToFloat64) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ChangeUint32ToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ChangeUint32ToHoleyFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckCacheIndicesNotCleared(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckConstructResult(this: *mut Self, node: *mut CheckConstructResult) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckConstructResult(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckDerivedConstructResult(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckDerivedConstructResult(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckDetectableCallable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckDetectableCallable(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckDynamicValue(this: *mut Self, node: *mut CheckDynamicValue) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckDynamicValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64IsSmi(this: *mut Self, node: *mut CheckFloat64IsSmi) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckFloat64IsSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64SameValue(this: *mut Self, node: *mut CheckFloat64SameValue) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckFloat64SameValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckHeapObject(this: *mut Self, node: *mut CheckHeapObject) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckHeapObject(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64IsSmi(this: *mut Self, node: *mut CheckHoleyFloat64IsSmi) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckHoleyFloat64IsSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_598a(this: *mut Self, node: *mut CheckHoleyFloat64NotHoleOrUndefined) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_f06f(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckHomomorphicMap(this: *mut Self, node: *mut CheckHomomorphicMap) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckHomomorphicMap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckInstanceType(this: *mut Self, node: *mut CheckInstanceType) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckInstanceType(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition(this: *mut Self, node: *mut CheckInt32Condition) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckInt32Condition(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckInt32IsSmi(this: *mut Self, node: *mut CheckInt32IsSmi) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckInt32IsSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckIntPtrIsSmi(this: *mut Self, node: *mut CheckIntPtrIsSmi) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckIntPtrIsSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckJSDataViewBounds(this: *mut Self, node: *mut CheckJSDataViewBounds) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckJSDataViewBounds(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckJSReceiverOrNullOrUndefined(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckMaglevType(this: *mut Self, node: *mut CheckMaglevType) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckMaglevType(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckMaps(this: *mut Self, node: *mut CheckMaps) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckMaps(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckMapsWithAlreadyLoadedMap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration(this: *mut Self, node: *mut CheckMapsWithMigration) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckMapsWithMigration(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckMapsWithMigrationAndDeopt(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckNotHole(this: *mut Self, node: *mut CheckNotHole) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckNotHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckNotUndefined(this: *mut Self, node: *mut CheckNotUndefined) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckNotUndefined(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckNumber(this: *mut Self, node: *mut CheckNumber) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckNumber(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckSmi(this: *mut Self, node: *mut CheckSmi) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckString(this: *mut Self, node: *mut CheckString) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball(this: *mut Self, node: *mut CheckStringOrOddball) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckStringOrOddball(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckStringOrStringWrapper(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol(this: *mut Self, node: *mut CheckSymbol) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckSymbol(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayBounds(this: *mut Self, node: *mut CheckTypedArrayBounds) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckTypedArrayBounds(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayValid(this: *mut Self, node: *mut CheckTypedArrayValid) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckTypedArrayValid(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckUint32IsSmi(this: *mut Self, node: *mut CheckUint32IsSmi) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckUint32IsSmi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckValue(this: *mut Self, node: *mut CheckValue) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsInt32(this: *mut Self, node: *mut CheckValueEqualsInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckValueEqualsInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString(this: *mut Self, node: *mut CheckValueEqualsString) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckValueEqualsString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToInt32(this: *mut Self, node: *mut CheckedFloat64ToInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedFloat64ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedFloat64ToSmiSizedInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToUint32(this: *mut Self, node: *mut CheckedFloat64ToUint32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedFloat64ToUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedHoleyFloat64ToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedHoleyFloat64ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_a054(this: *mut Self, node: *mut CheckedHoleyFloat64ToSmiSizedInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_b060(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedHoleyFloat64ToUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedInt32ToUint32(this: *mut Self, node: *mut CheckedInt32ToUint32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedInt32ToUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToInt32(this: *mut Self, node: *mut CheckedIntPtrToInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedIntPtrToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToUint32(this: *mut Self, node: *mut CheckedIntPtrToUint32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedIntPtrToUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedInternalizedString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedNumberOrOddballToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_a8a2(this: *mut Self, node: *mut CheckedNumberOrOddballToHoleyFloat64) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_e2ab(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_3d10(this: *mut Self, node: *mut CheckedNumberOrOddballToUint8Clamped) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_7b4c(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToFloat64(this: *mut Self, node: *mut CheckedNumberToFloat64) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedNumberToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToInt32(this: *mut Self, node: *mut CheckedNumberToInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedNumberToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex(this: *mut Self, node: *mut CheckedObjectToIndex) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedObjectToIndex(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiDecrement(this: *mut Self, node: *mut CheckedSmiDecrement) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedSmiDecrement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiIncrement(this: *mut Self, node: *mut CheckedSmiIncrement) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedSmiIncrement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32(this: *mut Self, node: *mut CheckedSmiSizedInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedSmiSizedInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagFloat64(this: *mut Self, node: *mut CheckedSmiTagFloat64) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedSmiTagFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedSmiTagHoleyFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagInt32(this: *mut Self, node: *mut CheckedSmiTagInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedSmiTagInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagIntPtr(this: *mut Self, node: *mut CheckedSmiTagIntPtr) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedSmiTagIntPtr(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagUint32(this: *mut Self, node: *mut CheckedSmiTagUint32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedSmiTagUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiUntag(this: *mut Self, node: *mut CheckedSmiUntag) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedSmiUntag(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckedUint32ToInt32(this: *mut Self, node: *mut CheckedUint32ToInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckedUint32ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CheckpointedJump(this: *mut Self, node: *mut CheckpointedJump) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CheckpointedJump(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ConsStringMap(this: *mut Self, node: *mut ConsStringMap) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ConsStringMap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ConstantGapMove(this: *mut Self, node: *mut ConstantGapMove) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ConstantGapMove(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Construct(this: *mut Self, node: *mut Construct) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Construct(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ConstructForwardVarargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ConstructForwardVarargs(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ConstructWithSpread(this: *mut Self, node: *mut ConstructWithSpread) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ConstructWithSpread(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ConvertHoleToUndefined(this: *mut Self, node: *mut ConvertHoleToUndefined) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ConvertHoleToUndefined(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ConvertReceiver(this: *mut Self, node: *mut ConvertReceiver) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ConvertReceiver(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateArrayLiteral(this: *mut Self, node: *mut CreateArrayLiteral) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CreateArrayLiteral(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateClosure(this: *mut Self, node: *mut CreateClosure) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CreateClosure(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateFastArrayElements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CreateFastArrayElements(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateFunctionContext(this: *mut Self, node: *mut CreateFunctionContext) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CreateFunctionContext(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateObjectLiteral(this: *mut Self, node: *mut CreateObjectLiteral) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CreateObjectLiteral(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateRegExpLiteral(this: *mut Self, node: *mut CreateRegExpLiteral) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CreateRegExpLiteral(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateShallowArrayLiteral(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CreateShallowArrayLiteral(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_CreateShallowObjectLiteral(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_CreateShallowObjectLiteral(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Dead(this: *mut Self, node: *mut Dead) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Dead(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_DeadValue(this: *mut Self, node: *mut DeadValue) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_DeadValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_DebugBreak(this: *mut Self, node: *mut DebugBreak) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_DebugBreak(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_DefineKeyedOwnGeneric(this: *mut Self, node: *mut DefineKeyedOwnGeneric) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_DefineKeyedOwnGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_DefineNamedOwnGeneric(this: *mut Self, node: *mut DefineNamedOwnGeneric) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_DefineNamedOwnGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_DeleteProperty(this: *mut Self, node: *mut DeleteProperty) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_DeleteProperty(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Deopt(this: *mut Self, node: *mut Deopt) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Deopt(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_EnsureWritableFastElements(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ExtendPropertiesBackingStore(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ExtendPropertiesBackingStore(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_FastCreateClosure(this: *mut Self, node: *mut FastCreateClosure) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_FastCreateClosure(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Abs(this: *mut Self, node: *mut Float64Abs) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Abs(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Add(this: *mut Self, node: *mut Float64Add) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Add(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Compare(this: *mut Self, node: *mut Float64Compare) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Compare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Constant(this: *mut Self, node: *mut Float64Constant) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Constant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64CountLeadingZeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64CountLeadingZeros(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Divide(this: *mut Self, node: *mut Float64Divide) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Divide(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Exponentiate(this: *mut Self, node: *mut Float64Exponentiate) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Exponentiate(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary(this: *mut Self, node: *mut Float64Ieee754Binary) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Ieee754Binary(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary(this: *mut Self, node: *mut Float64Ieee754Unary) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Ieee754Unary(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Max(this: *mut Self, node: *mut Float64Max) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Max(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Min(this: *mut Self, node: *mut Float64Min) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Min(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Modulus(this: *mut Self, node: *mut Float64Modulus) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Modulus(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply(this: *mut Self, node: *mut Float64Multiply) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Multiply(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Negate(this: *mut Self, node: *mut Float64Negate) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Negate(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Round(this: *mut Self, node: *mut Float64Round) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Round(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64RoundToFloat32(this: *mut Self, node: *mut Float64RoundToFloat32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64RoundToFloat32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64SameValue(this: *mut Self, node: *mut Float64SameValue) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64SameValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64SpeculateSafeAdd(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Sqrt(this: *mut Self, node: *mut Float64Sqrt) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Sqrt(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract(this: *mut Self, node: *mut Float64Subtract) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64Subtract(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64ToBoolean(this: *mut Self, node: *mut Float64ToBoolean) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64ToBoolean(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64ToSilencedFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64ToString(this: *mut Self, node: *mut Float64ToString) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64ToString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged(this: *mut Self, node: *mut Float64ToTagged) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64ToTagged(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Float64ToUint8Clamped(this: *mut Self, node: *mut Float64ToUint8Clamped) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Float64ToUint8Clamped(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ForInNext(this: *mut Self, node: *mut ForInNext) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ForInNext(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ForInPrepare(this: *mut Self, node: *mut ForInPrepare) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ForInPrepare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_FulfillPromise(this: *mut Self, node: *mut FulfillPromise) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_FulfillPromise(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_FunctionEntryStackCheck(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_FunctionEntryStackCheck(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GapMove(this: *mut Self, node: *mut GapMove) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GapMove(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GeneratorRestoreRegister(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GeneratorRestoreRegister(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GeneratorStore(this: *mut Self, node: *mut GeneratorStore) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GeneratorStore(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericAdd(this: *mut Self, node: *mut GenericAdd) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericAdd(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseAnd(this: *mut Self, node: *mut GenericBitwiseAnd) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericBitwiseAnd(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseNot(this: *mut Self, node: *mut GenericBitwiseNot) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericBitwiseNot(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseOr(this: *mut Self, node: *mut GenericBitwiseOr) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericBitwiseOr(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseXor(this: *mut Self, node: *mut GenericBitwiseXor) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericBitwiseXor(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericDecrement(this: *mut Self, node: *mut GenericDecrement) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericDecrement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericDivide(this: *mut Self, node: *mut GenericDivide) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericDivide(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericEqual(this: *mut Self, node: *mut GenericEqual) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericExponentiate(this: *mut Self, node: *mut GenericExponentiate) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericExponentiate(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThan(this: *mut Self, node: *mut GenericGreaterThan) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericGreaterThan(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThanOrEqual(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericGreaterThanOrEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericIncrement(this: *mut Self, node: *mut GenericIncrement) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericIncrement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericLessThan(this: *mut Self, node: *mut GenericLessThan) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericLessThan(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericLessThanOrEqual(this: *mut Self, node: *mut GenericLessThanOrEqual) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericLessThanOrEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericModulus(this: *mut Self, node: *mut GenericModulus) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericModulus(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericMultiply(this: *mut Self, node: *mut GenericMultiply) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericMultiply(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericNegate(this: *mut Self, node: *mut GenericNegate) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericNegate(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericShiftLeft(this: *mut Self, node: *mut GenericShiftLeft) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericShiftLeft(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRight(this: *mut Self, node: *mut GenericShiftRight) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericShiftRight(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRightLogical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericShiftRightLogical(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericStrictEqual(this: *mut Self, node: *mut GenericStrictEqual) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericStrictEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GenericSubtract(this: *mut Self, node: *mut GenericSubtract) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GenericSubtract(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_2d67(this: *mut Self, node: *mut GetContinuationPreservedEmbedderData) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_929f(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GetIterator(this: *mut Self, node: *mut GetIterator) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GetIterator(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GetKeyedGeneric(this: *mut Self, node: *mut GetKeyedGeneric) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GetKeyedGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GetSecondReturnedValue(this: *mut Self, node: *mut GetSecondReturnedValue) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GetSecondReturnedValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_GetTemplateObject(this: *mut Self, node: *mut GetTemplateObject) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_GetTemplateObject(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_HandleNoHeapWritesInterrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_HandleNoHeapWritesInterrupt(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_HasInPrototypeChain(this: *mut Self, node: *mut HasInPrototypeChain) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_HasInPrototypeChain(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_HeapConstant(this: *mut Self, node: *mut HeapConstant) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_HeapConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64Constant(this: *mut Self, node: *mut HoleyFloat64Constant) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_HoleyFloat64Constant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_HoleyFloat64IsUndefinedOrHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged(this: *mut Self, node: *mut HoleyFloat64ToTagged) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_HoleyFloat64ToTagged(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Identity(this: *mut Self, node: *mut Identity) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Identity(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_InitialValue(this: *mut Self, node: *mut InitialValue) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_InitialValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_InlinedAllocation(this: *mut Self, node: *mut InlinedAllocation) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_InlinedAllocation(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32AbsWithOverflow(this: *mut Self, node: *mut Int32AbsWithOverflow) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32AbsWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Add(this: *mut Self, node: *mut Int32Add) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32Add(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow(this: *mut Self, node: *mut Int32AddWithOverflow) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32AddWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd(this: *mut Self, node: *mut Int32BitwiseAnd) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32BitwiseAnd(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseNot(this: *mut Self, node: *mut Int32BitwiseNot) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32BitwiseNot(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr(this: *mut Self, node: *mut Int32BitwiseOr) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32BitwiseOr(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor(this: *mut Self, node: *mut Int32BitwiseXor) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32BitwiseXor(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Compare(this: *mut Self, node: *mut Int32Compare) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32Compare(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Constant(this: *mut Self, node: *mut Int32Constant) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32Constant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32CountLeadingZeros(this: *mut Self, node: *mut Int32CountLeadingZeros) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32CountLeadingZeros(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Decrement(this: *mut Self, node: *mut Int32Decrement) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32Decrement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32DecrementWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Divide(this: *mut Self, node: *mut Int32Divide) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32Divide(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32DivideWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Increment(this: *mut Self, node: *mut Int32Increment) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32Increment(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32IncrementWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32ModulusWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Multiply(this: *mut Self, node: *mut Int32Multiply) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32Multiply(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyOverflownBits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32MultiplyOverflownBits(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32MultiplyWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32NegateWithOverflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32NegateWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft(this: *mut Self, node: *mut Int32ShiftLeft) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32ShiftLeft(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight(this: *mut Self, node: *mut Int32ShiftRight) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32ShiftRight(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical(this: *mut Self, node: *mut Int32ShiftRightLogical) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32ShiftRightLogical(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32Subtract(this: *mut Self, node: *mut Int32Subtract) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32Subtract(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32SubtractWithOverflow(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ToBoolean(this: *mut Self, node: *mut Int32ToBoolean) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32ToBoolean(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber(this: *mut Self, node: *mut Int32ToNumber) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32ToNumber(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ToString(this: *mut Self, node: *mut Int32ToString) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32ToString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Int32ToUint8Clamped(this: *mut Self, node: *mut Int32ToUint8Clamped) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Int32ToUint8Clamped(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_IntPtrConstant(this: *mut Self, node: *mut IntPtrConstant) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_IntPtrConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_IntPtrToBoolean(this: *mut Self, node: *mut IntPtrToBoolean) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_IntPtrToBoolean(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_IntPtrToNumber(this: *mut Self, node: *mut IntPtrToNumber) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_IntPtrToNumber(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Jump(this: *mut Self, node: *mut Jump) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Jump(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_JumpLoop(this: *mut Self, node: *mut JumpLoop) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_JumpLoop(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot(this: *mut Self, node: *mut LoadContextSlot) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadContextSlot(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlotNoCells(this: *mut Self, node: *mut LoadContextSlotNoCells) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadContextSlotNoCells(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewByteLength(this: *mut Self, node: *mut LoadDataViewByteLength) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadDataViewByteLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewDataPointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadDataViewDataPointer(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadDictionaryField(this: *mut Self, node: *mut LoadDictionaryField) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadDictionaryField(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_8c94(this: *mut Self, node: *mut LoadDoubleConstantTypedArrayElement) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_6c5a(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleDataViewElement(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadDoubleDataViewElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadDoubleTypedArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadEnumCacheLength(this: *mut Self, node: *mut LoadEnumCacheLength) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadEnumCacheLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement(this: *mut Self, node: *mut LoadFixedArrayElement) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadFixedArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadFixedDoubleArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadFloat64(this: *mut Self, node: *mut LoadFloat64) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadGlobal(this: *mut Self, node: *mut LoadGlobal) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadGlobal(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadHoleyFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadHoleyFixedDoubleArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadInt32(this: *mut Self, node: *mut LoadInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadInt32DataViewElement(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadInt32DataViewElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadNamedFromSuperGeneric(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadNamedFromSuperGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadNamedGeneric(this: *mut Self, node: *mut LoadNamedGeneric) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadNamedGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_99f9(this: *mut Self, node: *mut LoadSignedIntConstantTypedArrayElement) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_4a12(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadSignedIntTypedArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField(this: *mut Self, node: *mut LoadTaggedField) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadTaggedField(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedFieldByFieldIndex(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadTaggedFieldByFieldIndex(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadTypedArrayLength(this: *mut Self, node: *mut LoadTypedArrayLength) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadTypedArrayLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadUint32DataViewElement(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadUint32DataViewElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_394e(this: *mut Self, node: *mut LoadUnsignedIntConstantTypedArrayElement) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_6ba4(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LoadUnsignedIntTypedArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_LogicalNot(this: *mut Self, node: *mut LogicalNot) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_LogicalNot(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_MajorGCForCompilerTesting(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_MajorGCForCompilerTesting(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGet(this: *mut Self, node: *mut MapPrototypeGet) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_MapPrototypeGet(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGetInt32Key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_MapPrototypeGetInt32Key(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements(this: *mut Self, node: *mut MaybeGrowFastElements) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_MaybeGrowFastElements(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded(this: *mut Self, node: *mut MigrateMapIfNeeded) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_MigrateMapIfNeeded(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_NewConsString(this: *mut Self, node: *mut NewConsString) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_NewConsString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_NumberToString(this: *mut Self, node: *mut NumberToString) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_NumberToString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ObjectIsArray(this: *mut Self, node: *mut ObjectIsArray) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ObjectIsArray(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Phi(this: *mut Self, node: *mut Phi) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Phi(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ProcessWasmArgument(this: *mut Self, node: *mut ProcessWasmArgument) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ProcessWasmArgument(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ReduceInterruptBudgetForLoop(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForReturn(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ReduceInterruptBudgetForReturn(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_RegisterInput(this: *mut Self, node: *mut RegisterInput) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_RegisterInput(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_RestLength(this: *mut Self, node: *mut RestLength) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_RestLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Retain(this: *mut Self, node: *mut Retain) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Retain(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Return(this: *mut Self, node: *mut Return) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Return(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue(this: *mut Self, node: *mut ReturnedValue) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ReturnedValue(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_RootConstant(this: *mut Self, node: *mut RootConstant) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_RootConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_7471(this: *mut Self, node: *mut SetContinuationPreservedEmbedderData) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_8d99(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_SetKeyedGeneric(this: *mut Self, node: *mut SetKeyedGeneric) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_SetKeyedGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_SetNamedGeneric(this: *mut Self, node: *mut SetNamedGeneric) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_SetNamedGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_SetPendingMessage(this: *mut Self, node: *mut SetPendingMessage) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_SetPendingMessage(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_SetPrototypeHas(this: *mut Self, node: *mut SetPrototypeHas) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_SetPrototypeHas(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_SmiConstant(this: *mut Self, node: *mut SmiConstant) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_SmiConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_SmiToString(this: *mut Self, node: *mut SmiToString) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_SmiToString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreContextSlotWithWriteBarrier(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_34cb(this: *mut Self, node: *mut StoreDoubleConstantTypedArrayElement) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_e037(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleDataViewElement(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreDoubleDataViewElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreDoubleTypedArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_d21b(this: *mut Self, node: *mut StoreFixedArrayElementNoWriteBarrier) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_550e(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_8e35(this: *mut Self, node: *mut StoreFixedArrayElementWithWriteBarrier) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_2411(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreFixedDoubleArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayHole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreFixedDoubleArrayHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_d4e2(this: *mut Self, node: *mut StoreFixedHoleyDoubleArrayElement) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_09ee(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64(this: *mut Self, node: *mut StoreFloat64) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64ContextCell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreFloat64ContextCell(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreGlobal(this: *mut Self, node: *mut StoreGlobal) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreGlobal(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreInArrayLiteralGeneric(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreInArrayLiteralGeneric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreInt32(this: *mut Self, node: *mut StoreInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreInt32ContextCell(this: *mut Self, node: *mut StoreInt32ContextCell) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreInt32ContextCell(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreInt32DataViewElement(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreInt32DataViewElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_0b86(this: *mut Self, node: *mut StoreIntConstantTypedArrayElement) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_cc76(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreIntTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreIntTypedArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreMap(this: *mut Self, node: *mut StoreMap) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreMap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell(this: *mut Self, node: *mut StoreSmiContextCell) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreSmiContextCell(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreTaggedFieldNoWriteBarrier(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StoreTaggedFieldWithWriteBarrier(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_3d9a(this: *mut Self, node: *mut StoreTrustedPointerFieldWithWriteBarrier) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_852e(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringAt(this: *mut Self, node: *mut StringAt) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StringAt(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringConcat(this: *mut Self, node: *mut StringConcat) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StringConcat(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringEqual(this: *mut Self, node: *mut StringEqual) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StringEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringIndexOf(this: *mut Self, node: *mut StringIndexOf) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StringIndexOf(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringLength(this: *mut Self, node: *mut StringLength) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StringLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringLocaleCompareIntl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StringLocaleCompareIntl(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringSlice(this: *mut Self, node: *mut StringSlice) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StringSlice(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_StringSubstring(this: *mut Self, node: *mut StringSubstring) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_StringSubstring(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Switch(this: *mut Self, node: *mut Switch) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Switch(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TaggedCountLeadingZeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TaggedCountLeadingZeros(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TaggedEqual(this: *mut Self, node: *mut TaggedEqual) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TaggedEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TaggedIndexConstant(this: *mut Self, node: *mut TaggedIndexConstant) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TaggedIndexConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TaggedNotEqual(this: *mut Self, node: *mut TaggedNotEqual) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TaggedNotEqual(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TestInstanceOf(this: *mut Self, node: *mut TestInstanceOf) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TestInstanceOf(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TestTypeOf(this: *mut Self, node: *mut TestTypeOf) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TestTypeOf(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TestUndetectable(this: *mut Self, node: *mut TestUndetectable) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TestUndetectable(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Throw(this: *mut Self, node: *mut Throw) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Throw(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotCallable(this: *mut Self, node: *mut ThrowIfNotCallable) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ThrowIfNotCallable(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotSuperConstructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ThrowIfNotSuperConstructor(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ThrowReferenceErrorIfTdzHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ff6e(this: *mut Self, node: *mut ThrowSuperAlreadyCalledIfNotTdzHole) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_0a11(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperNotCalledIfTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ThrowSuperNotCalledIfTdzHole(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ToBoolean(this: *mut Self, node: *mut ToBoolean) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ToBoolean(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ToBooleanLogicalNot(this: *mut Self, node: *mut ToBooleanLogicalNot) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ToBooleanLogicalNot(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ToName(this: *mut Self, node: *mut ToName) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ToName(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ToNumberOrNumeric(this: *mut Self, node: *mut ToNumberOrNumeric) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ToNumberOrNumeric(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ToObject(this: *mut Self, node: *mut ToObject) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ToObject(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_ToString(this: *mut Self, node: *mut ToString) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ToString(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TransitionAndStoreArrayElement(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind(this: *mut Self, node: *mut TransitionElementsKind) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TransitionElementsKind(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TransitionElementsKindOrCheckMap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Trap(this: *mut Self, node: *mut Trap) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Trap(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_7222(this: *mut Self, node: *mut TruncateCheckedNumberAsSafeIntToInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_89d6(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_7672(this: *mut Self, node: *mut TruncateCheckedNumberOrOddballToInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_c31d(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TruncateFloat64AsSafeIntToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32(this: *mut Self, node: *mut TruncateFloat64ToInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TruncateFloat64ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_2ede(this: *mut Self, node: *mut TruncateHoleyFloat64AsSafeIntToInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_eeb1(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TruncateHoleyFloat64ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TruncateUint32ToInt32(this: *mut Self, node: *mut TruncateUint32ToInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TruncateUint32ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_becc(this: *mut Self, node: *mut TruncateUnsafeNumberAsSafeIntToInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_c5ee(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_46ec(this: *mut Self, node: *mut TruncateUnsafeNumberOrOddballToInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_ef30(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TrustedConstant(this: *mut Self, node: *mut TrustedConstant) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TrustedConstant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_TurbofanStaticAssert(this: *mut Self, node: *mut TurbofanStaticAssert) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_TurbofanStaticAssert(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Uint32Constant(this: *mut Self, node: *mut Uint32Constant) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Uint32Constant(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Uint32ToNumber(this: *mut Self, node: *mut Uint32ToNumber) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Uint32ToNumber(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_Uint32ToUint8Clamped(this: *mut Self, node: *mut Uint32ToUint8Clamped) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_Uint32ToUint8Clamped(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnsafeFloat64ToHoleyFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32(this: *mut Self, node: *mut UnsafeFloat64ToInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnsafeFloat64ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnsafeHoleyFloat64ToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnsafeHoleyFloat64ToInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeInt32ToUint32(this: *mut Self, node: *mut UnsafeInt32ToUint32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnsafeInt32ToUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnsafeNumberOrOddballToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_1fd1(this: *mut Self, node: *mut UnsafeNumberOrOddballToHoleyFloat64) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_4768(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, &raw mut (*node).base.base);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberToFloat64(this: *mut Self, node: *mut UnsafeNumberToFloat64) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnsafeNumberToFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagFloat64(this: *mut Self, node: *mut UnsafeSmiTagFloat64) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnsafeSmiTagFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
    ) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnsafeSmiTagHoleyFloat64(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagInt32(this: *mut Self, node: *mut UnsafeSmiTagInt32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnsafeSmiTagInt32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagIntPtr(this: *mut Self, node: *mut UnsafeSmiTagIntPtr) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnsafeSmiTagIntPtr(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagUint32(this: *mut Self, node: *mut UnsafeSmiTagUint32) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnsafeSmiTagUint32(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiUntag(this: *mut Self, node: *mut UnsafeSmiUntag) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnsafeSmiUntag(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UnwrapStringWrapper(this: *mut Self, node: *mut UnwrapStringWrapper) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UnwrapStringWrapper(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_UpdateJSArrayLength(this: *mut Self, node: *mut UpdateJSArrayLength) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_UpdateJSArrayLength(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_VirtualObject(this: *mut Self, node: *mut VirtualObject) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_VirtualObject(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(this as *mut NodeMultiProcessor, node as *mut NodeBase);
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Process_WeakMapPrototypeGet(this: *mut Self, node: *mut WeakMapPrototypeGet) -> ProcessResult {
        let res = SecondBackwardProcessor::Process_WeakMapPrototypeGet(&raw mut (*this).processor_, node);
        match res {
            process_result::kContinue => {
                return NodeMultiProcessor::Process(
                    this as *mut NodeMultiProcessor,
                    &raw mut (*node).base.base.base.base.base.base,
                );
            }
            process_result::kRevisit
            | process_result::kAbort
            | process_result::kRemove
            | process_result::kTruncateBlock => return res,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl NodeMultiProcessor_eb94 {
    #[inline]
    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) {
        FirstBackwardProcessor::PreProcessGraph(&raw mut (*this).processor_, graph);
        NodeMultiProcessor_SecondBackwardProcessor::PreProcessGraph(
            this as *mut NodeMultiProcessor_SecondBackwardProcessor,
            graph,
        );
    }
}

impl NodeMultiProcessor_SecondBackwardProcessor {
    #[inline]
    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) {
        SecondBackwardProcessor::PreProcessGraph(&raw mut (*this).processor_, graph);
    }
}

impl NodeMultiProcessor_eb94 {
    #[inline]
    pub unsafe fn PostProcessGraph(this: *mut Self, graph: *mut Graph) {
        // Post process in reverse order because that kind of makes sense.
        NodeMultiProcessor_SecondBackwardProcessor::PostProcessGraph(
            this as *mut NodeMultiProcessor_SecondBackwardProcessor,
            graph,
        );
        FirstBackwardProcessor::PostProcessGraph(&raw mut (*this).processor_, graph);
    }
}

impl NodeMultiProcessor_SecondBackwardProcessor {
    #[inline]
    pub unsafe fn PostProcessGraph(this: *mut Self, graph: *mut Graph) {
        // Post process in reverse order because that kind of makes sense.
        SecondBackwardProcessor::PostProcessGraph(&raw mut (*this).processor_, graph);
    }
}

impl NodeMultiProcessor_eb94 {
    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        let post_action = NodeMultiProcessor_SecondBackwardProcessor::PostProcessBasicBlock(
            this as *mut NodeMultiProcessor_SecondBackwardProcessor,
            block,
        );
        match post_action {
            block_process_result::kContinue => {
                return FirstBackwardProcessor::PostProcessBasicBlock(&raw mut (*this).processor_, block);
            }
            block_process_result::kRevisitLoop => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            block_process_result::kSkip => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::unreachable()
    }
}

impl NodeMultiProcessor_SecondBackwardProcessor {
    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        let post_action = NodeMultiProcessor::PostProcessBasicBlock(this as *mut NodeMultiProcessor, block);
        match post_action {
            block_process_result::kContinue => {
                return SecondBackwardProcessor::PostProcessBasicBlock(&raw mut (*this).processor_, block);
            }
            block_process_result::kRevisitLoop => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            block_process_result::kSkip => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::unreachable()
    }
}

impl NodeMultiProcessor_eb94 {
    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        let res = FirstBackwardProcessor::PreProcessBasicBlock(&raw mut (*this).processor_, block);
        match res {
            block_process_result::kContinue => {
                return NodeMultiProcessor_SecondBackwardProcessor::PreProcessBasicBlock(
                    this as *mut NodeMultiProcessor_SecondBackwardProcessor,
                    block,
                );
            }
            block_process_result::kSkip => return res,
            block_process_result::kRevisitLoop => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl NodeMultiProcessor_SecondBackwardProcessor {
    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        let res = SecondBackwardProcessor::PreProcessBasicBlock(&raw mut (*this).processor_, block);
        match res {
            block_process_result::kContinue => {
                return NodeMultiProcessor::PreProcessBasicBlock(this as *mut NodeMultiProcessor, block);
            }
            block_process_result::kSkip => return res,
            block_process_result::kRevisitLoop => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}
