// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-processor.h

use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::src::base::iterator::base_Reversed_T_104_4e1c9;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::threaded_list::{ThreadedListBase_Phi_EmptyBase, ThreadedListBase_Phi_EmptyBase_Iterator_};
use crate::src::compiler::heap_refs::HeapObjectRef;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GetLocalHeapForSafepointPolling, GraphBackwardProcessor_ad07,
    GraphBackwardProcessor_ad07_ProcessGraph_Lambda, ProcessResult, block_process_result,
    maglev_NodeMultiProcessor_09f8b, maglev_NodeMultiProcessor_0bbd1, maglev_NodeMultiProcessor_fc233, process_result,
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
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, Node, NodeBase,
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
use crate::src::roots::roots::RootIndex;
use crate::test_::unittests::maglev::maglev_graph_processor_unittest::{FirstBackwardProcessor, SecondBackwardProcessor};

impl GraphBackwardProcessor_ad07 {
    #[inline]
    pub unsafe fn new_d26c(args: FirstBackwardProcessor, args_2: SecondBackwardProcessor) -> Self {
        Self {
            node_processor_: maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::new_T(
                args, args_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn maglev_ProcessGraph_Graph_ptr_76e9f(this: *mut Self, graph: *mut Graph) {
        let local_heap = GetLocalHeapForSafepointPolling(graph);
        maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::maglev_PreProcessGraph_Graph_ptr_13040(&raw mut (*this).node_processor_, graph);
        let range_1 = base_Reversed_T_104_4e1c9::<*mut BasicBlock>(Graph::blocks(graph));
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut BasicBlock>(begin_1, end_1) {
            'next: {
                let block = *begin_1.__Cr_op_deref_const_71233();
                if BasicBlock::is_dead(block) {
                    break 'next;
                }
                LocalHeap::Safepoint(local_heap);
                let preprocess_result = maglev_NodeMultiProcessor_fc233::<
                    FirstBackwardProcessor,
                    SecondBackwardProcessor,
                >::maglev_PreProcessBasicBlock_BasicBlock_ptr_bfabf(
                    &raw mut (*this).node_processor_, block
                );
                match preprocess_result {
                    block_process_result::kContinue => {}
                    block_process_result::kSkip => break 'next,
                    block_process_result::kRevisitLoop => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
                let control_result = Self::maglev_ProcessNodeBase_NodeBase_ptr_2e11a(
                    this,
                    BasicBlock::control_node(block) as *mut NodeBase,
                );
                match control_result {
                    process_result::kContinue => {}
                    process_result::kAbort => return,
                    process_result::kRevisit | process_result::kRemove | process_result::kTruncateBlock => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
                let range_2 = base_Reversed_T_104_4e1c9::<*mut Node>(BasicBlock::nodes(block));
                let mut begin_2 = range_2.base_begin_const_9c209();
                let end_2 = range_2.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<*mut Node>(begin_2, end_2) {
                    'next2: {
                        let node = *begin_2.__Cr_op_deref_const_71233();
                        if node.is_null() {
                            break 'next2;
                        }
                        LocalHeap::Safepoint(local_heap);
                        let result = Self::maglev_ProcessNodeBase_NodeBase_ptr_2e11a(this, node as *mut NodeBase);
                        match result {
                            process_result::kContinue => {}
                            process_result::kAbort => return,
                            process_result::kRevisit | process_result::kRemove | process_result::kTruncateBlock => {
                                rt::fatal!(V8_Fatal, c"unreachable code");
                            }
                            _ => {}
                        }
                    }
                    reverse_iterator::<*mut *mut Node>::__Cr_op_inc_a5871(&raw mut begin_2);
                }
                if BasicBlock::has_phi(block) {
                    let phis = BasicBlock::phis(block);
                    let mut it = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(phis);
                    while !{
                        let a_1 = ThreadedListBase_Phi_EmptyBase::end(phis);
                        it.op_eq(a_1)
                    } {
                        let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut it);
                        let result =
                            maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                                Phi,
                            >(&raw mut (*this).node_processor_, phi);
                        match result {
                            process_result::kContinue => {
                                ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut it);
                            }
                            process_result::kRemove => {
                                it = ThreadedListBase_Phi_EmptyBase::base_RemoveAt_Iterator__4ecb6(phis, it);
                            }
                            process_result::kAbort => return,
                            process_result::kTruncateBlock | process_result::kRevisit => {
                                rt::fatal!(V8_Fatal, c"unreachable code");
                            }
                            _ => {}
                        }
                    }
                }
                maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::maglev_PostProcessBasicBlock_BasicBlock_ptr_40074(&raw mut (*this).node_processor_, block);
            }
            reverse_iterator::<*mut *mut BasicBlock>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
        let process_constants = GraphBackwardProcessor_ad07_ProcessGraph_Lambda { this_: this };
        // LINT.IfChange(maglev_backward_constant_nodes)
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::maglev_call_T_const_533_95853::<HeapObjectRef, HeapConstant>(
            &raw const process_constants,
            Graph::heap_constants(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::maglev_call_T_const_533_95853::<RootIndex, RootConstant>(
            &raw const process_constants,
            Graph::root(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::maglev_call_T_const_533_95853::<i32, SmiConstant>(
            &raw const process_constants,
            Graph::smi(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::maglev_call_T_const_533_95853::<i32, TaggedIndexConstant>(
            &raw const process_constants,
            Graph::tagged_index(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::maglev_call_T_const_533_95853::<i32, Int32Constant>(
            &raw const process_constants,
            Graph::int32(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::maglev_call_T_const_533_95853::<u32, Uint32Constant>(
            &raw const process_constants,
            Graph::uint32(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::maglev_call_T_const_533_95853::<isize, IntPtrConstant>(
            &raw const process_constants,
            Graph::intptr(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::maglev_call_T_const_533_95853::<usize, Float64Constant>(
            &raw const process_constants,
            Graph::float64(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::maglev_call_T_const_533_95853::<usize, HoleyFloat64Constant>(
            &raw const process_constants,
            Graph::holey_float64(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::maglev_call_T_const_533_95853::<usize, HeapConstant>(
            &raw const process_constants,
            Graph::heap_number(graph),
        );
        GraphBackwardProcessor_ad07_ProcessGraph_Lambda::maglev_call_T_const_533_95853::<HeapObjectRef, TrustedConstant>(
            &raw const process_constants,
            Graph::trusted_constants(graph),
        );
        // LINT.ThenChange(/src/maglev/maglev-graph-processor.h:maglev_constant_nodes)

        maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::maglev_PostProcessGraph_Graph_ptr_1b515(&raw mut (*this).node_processor_, graph);
    }

    #[inline]
    pub unsafe fn maglev_ProcessNodeBase_NodeBase_ptr_2e11a(this: *mut Self, node: *mut NodeBase) -> ProcessResult {
        match NodeBase::opcode(node) {
            opcode::kAssertInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    AssertInt32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<AssertInt32>(node));
            }
            opcode::kAssertRangeInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    AssertRangeInt32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<AssertRangeInt32>(node));
            }
            opcode::kAssertRangeFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    AssertRangeFloat64,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<AssertRangeFloat64>(node));
            }
            opcode::kCheckDynamicValue => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckDynamicValue,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckDynamicValue>(node));
            }
            opcode::kCheckInt32IsSmi => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckInt32IsSmi,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckInt32IsSmi>(node));
            }
            opcode::kCheckUint32IsSmi => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckUint32IsSmi,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckUint32IsSmi>(node));
            }
            opcode::kCheckIntPtrIsSmi => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckIntPtrIsSmi,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckIntPtrIsSmi>(node));
            }
            opcode::kCheckFloat64IsSmi => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckFloat64IsSmi,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckFloat64IsSmi>(node));
            }
            opcode::kCheckHoleyFloat64IsSmi => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckHoleyFloat64IsSmi,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckHoleyFloat64IsSmi>(node)
                );
            }
            opcode::kCheckHeapObject => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckHeapObject,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckHeapObject>(node));
            }
            opcode::kCheckInt32Condition => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckInt32Condition,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckInt32Condition>(node));
            }
            opcode::kCheckCacheIndicesNotCleared => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckCacheIndicesNotCleared,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckCacheIndicesNotCleared>(node)
                );
            }
            opcode::kCheckJSDataViewBounds => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckJSDataViewBounds,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckJSDataViewBounds>(node)
                );
            }
            opcode::kCheckTypedArrayBounds => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckTypedArrayBounds,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckTypedArrayBounds>(node)
                );
            }
            opcode::kCheckTypedArrayValid => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckTypedArrayValid,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckTypedArrayValid>(node));
            }
            opcode::kCheckMaps => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckMaps,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckMaps>(node));
            }
            opcode::kCheckHomomorphicMap => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckHomomorphicMap,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckHomomorphicMap>(node));
            }
            opcode::kCheckMapsWithMigrationAndDeopt => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckMapsWithMigrationAndDeopt,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckMapsWithMigrationAndDeopt>(node)
                );
            }
            opcode::kCheckMapsWithMigration => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckMapsWithMigration,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckMapsWithMigration>(node)
                );
            }
            opcode::kCheckMapsWithAlreadyLoadedMap => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckMapsWithAlreadyLoadedMap,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckMapsWithAlreadyLoadedMap>(node)
                );
            }
            opcode::kCheckDetectableCallable => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckDetectableCallable,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckDetectableCallable>(node)
                );
            }
            opcode::kCheckJSReceiverOrNullOrUndefined => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckJSReceiverOrNullOrUndefined,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckJSReceiverOrNullOrUndefined>(node)
                );
            }
            opcode::kCheckNotHole => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckNotHole,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckNotHole>(node));
            }
            opcode::kCheckNotUndefined => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckNotUndefined,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckNotUndefined>(node));
            }
            opcode::kCheckHoleyFloat64NotHoleOrUndefined => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckHoleyFloat64NotHoleOrUndefined,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckHoleyFloat64NotHoleOrUndefined>(node)
                );
            }
            opcode::kCheckNumber => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckNumber,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckNumber>(node));
            }
            opcode::kCheckSmi => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckSmi,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckSmi>(node));
            }
            opcode::kCheckString => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckString,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckString>(node));
            }
            opcode::kCheckStringOrStringWrapper => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckStringOrStringWrapper,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckStringOrStringWrapper>(node)
                );
            }
            opcode::kCheckStringOrOddball => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckStringOrOddball,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckStringOrOddball>(node));
            }
            opcode::kCheckSymbol => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckSymbol,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckSymbol>(node));
            }
            opcode::kCheckValue => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckValue,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckValue>(node));
            }
            opcode::kCheckValueEqualsInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckValueEqualsInt32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckValueEqualsInt32>(node)
                );
            }
            opcode::kCheckFloat64SameValue => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckFloat64SameValue,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckFloat64SameValue>(node)
                );
            }
            opcode::kCheckValueEqualsString => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckValueEqualsString,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckValueEqualsString>(node)
                );
            }
            opcode::kCheckInstanceType => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckInstanceType,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckInstanceType>(node));
            }
            opcode::kDead => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Dead,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Dead>(node));
            }
            opcode::kDebugBreak => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    DebugBreak,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<DebugBreak>(node));
            }
            opcode::kRetain => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Retain,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Retain>(node));
            }
            opcode::kMajorGCForCompilerTesting => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    MajorGCForCompilerTesting,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<MajorGCForCompilerTesting>(node)
                );
            }
            opcode::kFunctionEntryStackCheck => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    FunctionEntryStackCheck,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<FunctionEntryStackCheck>(node)
                );
            }
            opcode::kGeneratorStore => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GeneratorStore,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GeneratorStore>(node));
            }
            opcode::kStoreMap => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreMap,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<StoreMap>(node));
            }
            opcode::kStoreFixedArrayElementWithWriteBarrier => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreFixedArrayElementWithWriteBarrier,
                >(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast::<StoreFixedArrayElementWithWriteBarrier>(node),
                );
            }
            opcode::kStoreFixedArrayElementNoWriteBarrier => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreFixedArrayElementNoWriteBarrier,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreFixedArrayElementNoWriteBarrier>(node)
                );
            }
            opcode::kStoreFixedDoubleArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreFixedDoubleArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreFixedDoubleArrayElement>(node)
                );
            }
            opcode::kStoreFixedDoubleArrayHole => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreFixedDoubleArrayHole,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreFixedDoubleArrayHole>(node)
                );
            }
            opcode::kStoreFixedHoleyDoubleArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreFixedHoleyDoubleArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreFixedHoleyDoubleArrayElement>(node)
                );
            }
            opcode::kStoreInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreInt32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<StoreInt32>(node));
            }
            opcode::kStoreFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreFloat64,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<StoreFloat64>(node));
            }
            opcode::kStoreIntTypedArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreIntTypedArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreIntTypedArrayElement>(node)
                );
            }
            opcode::kStoreDoubleTypedArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreDoubleTypedArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreDoubleTypedArrayElement>(node)
                );
            }
            opcode::kStoreIntConstantTypedArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreIntConstantTypedArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreIntConstantTypedArrayElement>(node)
                );
            }
            opcode::kStoreDoubleConstantTypedArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreDoubleConstantTypedArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreDoubleConstantTypedArrayElement>(node)
                );
            }
            opcode::kStoreInt32DataViewElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreInt32DataViewElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreInt32DataViewElement>(node)
                );
            }
            opcode::kStoreDoubleDataViewElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreDoubleDataViewElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreDoubleDataViewElement>(node)
                );
            }
            opcode::kStoreTaggedFieldNoWriteBarrier => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreTaggedFieldNoWriteBarrier,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreTaggedFieldNoWriteBarrier>(node)
                );
            }
            opcode::kStoreTaggedFieldWithWriteBarrier => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreTaggedFieldWithWriteBarrier,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreTaggedFieldWithWriteBarrier>(node)
                );
            }
            opcode::kStoreSmiContextCell => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreSmiContextCell,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<StoreSmiContextCell>(node));
            }
            opcode::kStoreInt32ContextCell => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreInt32ContextCell,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreInt32ContextCell>(node)
                );
            }
            opcode::kStoreFloat64ContextCell => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreFloat64ContextCell,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreFloat64ContextCell>(node)
                );
            }
            opcode::kStoreContextSlotWithWriteBarrier => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreContextSlotWithWriteBarrier,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreContextSlotWithWriteBarrier>(node)
                );
            }
            opcode::kStoreTrustedPointerFieldWithWriteBarrier => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreTrustedPointerFieldWithWriteBarrier,
                >(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast::<StoreTrustedPointerFieldWithWriteBarrier>(node),
                );
            }
            opcode::kHandleNoHeapWritesInterrupt => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    HandleNoHeapWritesInterrupt,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<HandleNoHeapWritesInterrupt>(node)
                );
            }
            opcode::kReduceInterruptBudgetForLoop => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ReduceInterruptBudgetForLoop,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ReduceInterruptBudgetForLoop>(node)
                );
            }
            opcode::kReduceInterruptBudgetForReturn => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ReduceInterruptBudgetForReturn,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ReduceInterruptBudgetForReturn>(node)
                );
            }
            opcode::kThrowReferenceErrorIfTdzHole => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ThrowReferenceErrorIfTdzHole,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ThrowReferenceErrorIfTdzHole>(node)
                );
            }
            opcode::kThrowSuperNotCalledIfTdzHole => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ThrowSuperNotCalledIfTdzHole,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ThrowSuperNotCalledIfTdzHole>(node)
                );
            }
            opcode::kThrowSuperAlreadyCalledIfNotTdzHole => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ThrowSuperAlreadyCalledIfNotTdzHole,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ThrowSuperAlreadyCalledIfNotTdzHole>(node)
                );
            }
            opcode::kThrowIfNotCallable => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ThrowIfNotCallable,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ThrowIfNotCallable>(node));
            }
            opcode::kThrowIfNotSuperConstructor => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ThrowIfNotSuperConstructor,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ThrowIfNotSuperConstructor>(node)
                );
            }
            opcode::kTransitionElementsKindOrCheckMap => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TransitionElementsKindOrCheckMap,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<TransitionElementsKindOrCheckMap>(node)
                );
            }
            opcode::kSetContinuationPreservedEmbedderData => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    SetContinuationPreservedEmbedderData,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<SetContinuationPreservedEmbedderData>(node)
                );
            }
            opcode::kFulfillPromise => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    FulfillPromise,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<FulfillPromise>(node));
            }
            opcode::kCheckMaglevType => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckMaglevType,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckMaglevType>(node));
            }
            opcode::kTrap => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Trap,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Trap>(node));
            }
            opcode::kConstantGapMove => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ConstantGapMove,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ConstantGapMove>(node));
            }
            opcode::kGapMove => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GapMove,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GapMove>(node));
            }
            opcode::kTransitionAndStoreArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TransitionAndStoreArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<TransitionAndStoreArrayElement>(node)
                );
            }
            opcode::kTurbofanStaticAssert => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TurbofanStaticAssert,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<TurbofanStaticAssert>(node));
            }
            opcode::kAssertPeeled => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    AssertPeeled,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<AssertPeeled>(node));
            }
            opcode::kAssertEscapeAnalysisElided => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    AssertEscapeAnalysisElided,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<AssertEscapeAnalysisElided>(node)
                );
            }
            opcode::kAssumeMap => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    AssumeMap,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<AssumeMap>(node));
            }
            opcode::kAssumeType => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    AssumeType,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<AssumeType>(node));
            }
            opcode::kIdentity => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Identity,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Identity>(node));
            }
            opcode::kDeadValue => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    DeadValue,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<DeadValue>(node));
            }
            opcode::kAllocationBlock => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    AllocationBlock,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<AllocationBlock>(node));
            }
            opcode::kArgumentsElements => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ArgumentsElements,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ArgumentsElements>(node));
            }
            opcode::kArgumentsLength => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ArgumentsLength,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ArgumentsLength>(node));
            }
            opcode::kRestLength => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    RestLength,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<RestLength>(node));
            }
            opcode::kCall => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Call,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Call>(node));
            }
            opcode::kCallBuiltin => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CallBuiltin,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CallBuiltin>(node));
            }
            opcode::kCallForwardVarargs => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CallForwardVarargs,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CallForwardVarargs>(node));
            }
            opcode::kCallRuntime => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CallRuntime,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CallRuntime>(node));
            }
            opcode::kCallWithArrayLike => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CallWithArrayLike,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CallWithArrayLike>(node));
            }
            opcode::kCallWithSpread => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CallWithSpread,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CallWithSpread>(node));
            }
            opcode::kCallKnownApiFunction => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CallKnownApiFunction,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CallKnownApiFunction>(node));
            }
            opcode::kCallKnownBuiltin => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CallKnownBuiltin,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CallKnownBuiltin>(node));
            }
            opcode::kCallKnownJSFunction => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CallKnownJSFunction,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CallKnownJSFunction>(node));
            }
            opcode::kCallSelf => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CallSelf,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CallSelf>(node));
            }
            opcode::kConstruct => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Construct,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Construct>(node));
            }
            opcode::kConstructForwardVarargs => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ConstructForwardVarargs,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ConstructForwardVarargs>(node)
                );
            }
            opcode::kCheckConstructResult => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckConstructResult,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckConstructResult>(node));
            }
            opcode::kCheckDerivedConstructResult => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckDerivedConstructResult,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckDerivedConstructResult>(node)
                );
            }
            opcode::kConstructWithSpread => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ConstructWithSpread,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ConstructWithSpread>(node));
            }
            opcode::kConvertReceiver => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ConvertReceiver,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ConvertReceiver>(node));
            }
            opcode::kConvertHoleToUndefined => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ConvertHoleToUndefined,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ConvertHoleToUndefined>(node)
                );
            }
            opcode::kCreateArrayLiteral => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CreateArrayLiteral,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CreateArrayLiteral>(node));
            }
            opcode::kCreateShallowArrayLiteral => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CreateShallowArrayLiteral,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CreateShallowArrayLiteral>(node)
                );
            }
            opcode::kCreateObjectLiteral => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CreateObjectLiteral,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CreateObjectLiteral>(node));
            }
            opcode::kCreateShallowObjectLiteral => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CreateShallowObjectLiteral,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CreateShallowObjectLiteral>(node)
                );
            }
            opcode::kCreateFunctionContext => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CreateFunctionContext,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CreateFunctionContext>(node)
                );
            }
            opcode::kCreateClosure => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CreateClosure,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CreateClosure>(node));
            }
            opcode::kFastCreateClosure => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    FastCreateClosure,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<FastCreateClosure>(node));
            }
            opcode::kCreateRegExpLiteral => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CreateRegExpLiteral,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CreateRegExpLiteral>(node));
            }
            opcode::kDeleteProperty => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    DeleteProperty,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<DeleteProperty>(node));
            }
            opcode::kEnsureWritableFastElements => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    EnsureWritableFastElements,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<EnsureWritableFastElements>(node)
                );
            }
            opcode::kExtendPropertiesBackingStore => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ExtendPropertiesBackingStore,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ExtendPropertiesBackingStore>(node)
                );
            }
            opcode::kInlinedAllocation => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    InlinedAllocation,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<InlinedAllocation>(node));
            }
            opcode::kForInPrepare => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ForInPrepare,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ForInPrepare>(node));
            }
            opcode::kForInNext => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ForInNext,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ForInNext>(node));
            }
            opcode::kGeneratorRestoreRegister => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GeneratorRestoreRegister,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<GeneratorRestoreRegister>(node)
                );
            }
            opcode::kGetIterator => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GetIterator,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GetIterator>(node));
            }
            opcode::kGetSecondReturnedValue => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GetSecondReturnedValue,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<GetSecondReturnedValue>(node)
                );
            }
            opcode::kGetTemplateObject => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GetTemplateObject,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GetTemplateObject>(node));
            }
            opcode::kHasInPrototypeChain => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    HasInPrototypeChain,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<HasInPrototypeChain>(node));
            }
            opcode::kInitialValue => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    InitialValue,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<InitialValue>(node));
            }
            opcode::kLoadTaggedField => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadTaggedField,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<LoadTaggedField>(node));
            }
            opcode::kLoadContextSlotNoCells => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadContextSlotNoCells,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadContextSlotNoCells>(node)
                );
            }
            opcode::kLoadContextSlot => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadContextSlot,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<LoadContextSlot>(node));
            }
            opcode::kLoadFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadFloat64,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<LoadFloat64>(node));
            }
            opcode::kLoadInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadInt32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<LoadInt32>(node));
            }
            opcode::kLoadTaggedFieldByFieldIndex => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadTaggedFieldByFieldIndex,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadTaggedFieldByFieldIndex>(node)
                );
            }
            opcode::kLoadFixedArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadFixedArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadFixedArrayElement>(node)
                );
            }
            opcode::kLoadFixedDoubleArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadFixedDoubleArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadFixedDoubleArrayElement>(node)
                );
            }
            opcode::kLoadHoleyFixedDoubleArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadHoleyFixedDoubleArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadHoleyFixedDoubleArrayElement>(node)
                );
            }
            opcode::kLoadInt32DataViewElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadInt32DataViewElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadInt32DataViewElement>(node)
                );
            }
            opcode::kLoadUint32DataViewElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadUint32DataViewElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadUint32DataViewElement>(node)
                );
            }
            opcode::kLoadDoubleDataViewElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadDoubleDataViewElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadDoubleDataViewElement>(node)
                );
            }
            opcode::kLoadTypedArrayLength => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadTypedArrayLength,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<LoadTypedArrayLength>(node));
            }
            opcode::kLoadDataViewByteLength => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadDataViewByteLength,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadDataViewByteLength>(node)
                );
            }
            opcode::kLoadDataViewDataPointer => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadDataViewDataPointer,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadDataViewDataPointer>(node)
                );
            }
            opcode::kLoadSignedIntTypedArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadSignedIntTypedArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadSignedIntTypedArrayElement>(node)
                );
            }
            opcode::kLoadUnsignedIntTypedArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadUnsignedIntTypedArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadUnsignedIntTypedArrayElement>(node)
                );
            }
            opcode::kLoadDoubleTypedArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadDoubleTypedArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadDoubleTypedArrayElement>(node)
                );
            }
            opcode::kLoadSignedIntConstantTypedArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadSignedIntConstantTypedArrayElement,
                >(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast::<LoadSignedIntConstantTypedArrayElement>(node),
                );
            }
            opcode::kLoadUnsignedIntConstantTypedArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadUnsignedIntConstantTypedArrayElement,
                >(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast::<LoadUnsignedIntConstantTypedArrayElement>(node),
                );
            }
            opcode::kLoadDoubleConstantTypedArrayElement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadDoubleConstantTypedArrayElement,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadDoubleConstantTypedArrayElement>(node)
                );
            }
            opcode::kLoadEnumCacheLength => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadEnumCacheLength,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<LoadEnumCacheLength>(node));
            }
            opcode::kLoadGlobal => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadGlobal,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<LoadGlobal>(node));
            }
            opcode::kLoadNamedGeneric => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadNamedGeneric,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<LoadNamedGeneric>(node));
            }
            opcode::kLoadNamedFromSuperGeneric => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadNamedFromSuperGeneric,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<LoadNamedFromSuperGeneric>(node)
                );
            }
            opcode::kLoadDictionaryField => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LoadDictionaryField,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<LoadDictionaryField>(node));
            }
            opcode::kMaybeGrowFastElements => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    MaybeGrowFastElements,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<MaybeGrowFastElements>(node)
                );
            }
            opcode::kMigrateMapIfNeeded => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    MigrateMapIfNeeded,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<MigrateMapIfNeeded>(node));
            }
            opcode::kSetNamedGeneric => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    SetNamedGeneric,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<SetNamedGeneric>(node));
            }
            opcode::kDefineNamedOwnGeneric => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    DefineNamedOwnGeneric,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<DefineNamedOwnGeneric>(node)
                );
            }
            opcode::kStoreInArrayLiteralGeneric => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreInArrayLiteralGeneric,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StoreInArrayLiteralGeneric>(node)
                );
            }
            opcode::kStoreGlobal => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StoreGlobal,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<StoreGlobal>(node));
            }
            opcode::kGetKeyedGeneric => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GetKeyedGeneric,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GetKeyedGeneric>(node));
            }
            opcode::kSetKeyedGeneric => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    SetKeyedGeneric,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<SetKeyedGeneric>(node));
            }
            opcode::kDefineKeyedOwnGeneric => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    DefineKeyedOwnGeneric,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<DefineKeyedOwnGeneric>(node)
                );
            }
            opcode::kPhi => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<Phi>(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast::<Phi>(node),
                );
            }
            opcode::kRegisterInput => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    RegisterInput,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<RegisterInput>(node));
            }
            opcode::kCheckedInternalizedString => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedInternalizedString,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedInternalizedString>(node)
                );
            }
            opcode::kTruncateCheckedNumberAsSafeIntToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TruncateCheckedNumberAsSafeIntToInt32,
                >(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast::<TruncateCheckedNumberAsSafeIntToInt32>(node),
                );
            }
            opcode::kTruncateUnsafeNumberAsSafeIntToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TruncateUnsafeNumberAsSafeIntToInt32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<TruncateUnsafeNumberAsSafeIntToInt32>(node)
                );
            }
            opcode::kTruncateFloat64AsSafeIntToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TruncateFloat64AsSafeIntToInt32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<TruncateFloat64AsSafeIntToInt32>(node)
                );
            }
            opcode::kTruncateHoleyFloat64AsSafeIntToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TruncateHoleyFloat64AsSafeIntToInt32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<TruncateHoleyFloat64AsSafeIntToInt32>(node)
                );
            }
            opcode::kTruncateCheckedNumberOrOddballToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TruncateCheckedNumberOrOddballToInt32,
                >(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast::<TruncateCheckedNumberOrOddballToInt32>(node),
                );
            }
            opcode::kTruncateUnsafeNumberOrOddballToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TruncateUnsafeNumberOrOddballToInt32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<TruncateUnsafeNumberOrOddballToInt32>(node)
                );
            }
            opcode::kTruncateFloat64ToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TruncateFloat64ToInt32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<TruncateFloat64ToInt32>(node)
                );
            }
            opcode::kTruncateHoleyFloat64ToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TruncateHoleyFloat64ToInt32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<TruncateHoleyFloat64ToInt32>(node)
                );
            }
            opcode::kTruncateUint32ToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TruncateUint32ToInt32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<TruncateUint32ToInt32>(node)
                );
            }
            opcode::kInt32ToUint8Clamped => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32ToUint8Clamped,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32ToUint8Clamped>(node));
            }
            opcode::kUint32ToUint8Clamped => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Uint32ToUint8Clamped,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Uint32ToUint8Clamped>(node));
            }
            opcode::kFloat64ToUint8Clamped => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64ToUint8Clamped,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Float64ToUint8Clamped>(node)
                );
            }
            opcode::kCheckedNumberOrOddballToUint8Clamped => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedNumberOrOddballToUint8Clamped,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedNumberOrOddballToUint8Clamped>(node)
                );
            }
            opcode::kInt32CountLeadingZeros => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32CountLeadingZeros,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Int32CountLeadingZeros>(node)
                );
            }
            opcode::kTaggedCountLeadingZeros => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TaggedCountLeadingZeros,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<TaggedCountLeadingZeros>(node)
                );
            }
            opcode::kFloat64CountLeadingZeros => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64CountLeadingZeros,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Float64CountLeadingZeros>(node)
                );
            }
            opcode::kIntPtrToBoolean => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    IntPtrToBoolean,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<IntPtrToBoolean>(node));
            }
            opcode::kCheckedNumberOrOddballToFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedNumberOrOddballToFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedNumberOrOddballToFloat64>(node)
                );
            }
            opcode::kCheckedNumberOrOddballToHoleyFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedNumberOrOddballToHoleyFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedNumberOrOddballToHoleyFloat64>(node)
                );
            }
            opcode::kUnsafeNumberOrOddballToFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeNumberOrOddballToFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeNumberOrOddballToFloat64>(node)
                );
            }
            opcode::kUnsafeNumberOrOddballToHoleyFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeNumberOrOddballToHoleyFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeNumberOrOddballToHoleyFloat64>(node)
                );
            }
            opcode::kUnsafeHoleyFloat64ToFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeHoleyFloat64ToFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeHoleyFloat64ToFloat64>(node)
                );
            }
            opcode::kUnsafeFloat64ToHoleyFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeFloat64ToHoleyFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeFloat64ToHoleyFloat64>(node)
                );
            }
            opcode::kFloat64ToSilencedFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64ToSilencedFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Float64ToSilencedFloat64>(node)
                );
            }
            opcode::kHoleyFloat64IsUndefinedOrHole => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    HoleyFloat64IsUndefinedOrHole,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<HoleyFloat64IsUndefinedOrHole>(node)
                );
            }
            opcode::kLogicalNot => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    LogicalNot,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<LogicalNot>(node));
            }
            opcode::kSetPendingMessage => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    SetPendingMessage,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<SetPendingMessage>(node));
            }
            opcode::kStringAt => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StringAt,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<StringAt>(node));
            }
            opcode::kStringEqual => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StringEqual,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<StringEqual>(node));
            }
            opcode::kStringLength => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StringLength,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<StringLength>(node));
            }
            opcode::kStringConcat => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StringConcat,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<StringConcat>(node));
            }
            opcode::kStringIndexOf => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StringIndexOf,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<StringIndexOf>(node));
            }
            opcode::kStringLocaleCompareIntl => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StringLocaleCompareIntl,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<StringLocaleCompareIntl>(node)
                );
            }
            opcode::kConsStringMap => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ConsStringMap,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ConsStringMap>(node));
            }
            opcode::kUnwrapStringWrapper => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnwrapStringWrapper,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<UnwrapStringWrapper>(node));
            }
            opcode::kToBoolean => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ToBoolean,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ToBoolean>(node));
            }
            opcode::kToBooleanLogicalNot => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ToBooleanLogicalNot,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ToBooleanLogicalNot>(node));
            }
            opcode::kAllocateElementsArray => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    AllocateElementsArray,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<AllocateElementsArray>(node)
                );
            }
            opcode::kTaggedEqual => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TaggedEqual,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<TaggedEqual>(node));
            }
            opcode::kTaggedNotEqual => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TaggedNotEqual,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<TaggedNotEqual>(node));
            }
            opcode::kTestInstanceOf => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TestInstanceOf,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<TestInstanceOf>(node));
            }
            opcode::kTestUndetectable => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TestUndetectable,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<TestUndetectable>(node));
            }
            opcode::kTestTypeOf => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TestTypeOf,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<TestTypeOf>(node));
            }
            opcode::kToName => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ToName,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ToName>(node));
            }
            opcode::kToNumberOrNumeric => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ToNumberOrNumeric,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ToNumberOrNumeric>(node));
            }
            opcode::kToObject => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ToObject,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ToObject>(node));
            }
            opcode::kToString => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ToString,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ToString>(node));
            }
            opcode::kTransitionElementsKind => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TransitionElementsKind,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<TransitionElementsKind>(node)
                );
            }
            opcode::kInt32ToString => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32ToString,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32ToString>(node));
            }
            opcode::kFloat64ToString => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64ToString,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64ToString>(node));
            }
            opcode::kSmiToString => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    SmiToString,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<SmiToString>(node));
            }
            opcode::kNumberToString => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    NumberToString,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<NumberToString>(node));
            }
            opcode::kUpdateJSArrayLength => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UpdateJSArrayLength,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<UpdateJSArrayLength>(node));
            }
            opcode::kVirtualObject => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    VirtualObject,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<VirtualObject>(node));
            }
            opcode::kGetContinuationPreservedEmbedderData => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GetContinuationPreservedEmbedderData,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<GetContinuationPreservedEmbedderData>(node)
                );
            }
            opcode::kReturnedValue => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ReturnedValue,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ReturnedValue>(node));
            }
            opcode::kStringSlice => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StringSlice,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<StringSlice>(node));
            }
            opcode::kStringSubstring => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    StringSubstring,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<StringSubstring>(node));
            }
            opcode::kHeapConstant => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    HeapConstant,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<HeapConstant>(node));
            }
            opcode::kFloat64Constant => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Constant,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Constant>(node));
            }
            opcode::kHoleyFloat64Constant => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    HoleyFloat64Constant,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<HoleyFloat64Constant>(node));
            }
            opcode::kInt32Constant => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32Constant,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32Constant>(node));
            }
            opcode::kUint32Constant => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Uint32Constant,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Uint32Constant>(node));
            }
            opcode::kIntPtrConstant => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    IntPtrConstant,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<IntPtrConstant>(node));
            }
            opcode::kRootConstant => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    RootConstant,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<RootConstant>(node));
            }
            opcode::kSmiConstant => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    SmiConstant,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<SmiConstant>(node));
            }
            opcode::kTaggedIndexConstant => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TaggedIndexConstant,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<TaggedIndexConstant>(node));
            }
            opcode::kTrustedConstant => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    TrustedConstant,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<TrustedConstant>(node));
            }
            opcode::kChangeInt32ToFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ChangeInt32ToFloat64,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ChangeInt32ToFloat64>(node));
            }
            opcode::kChangeInt32ToHoleyFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ChangeInt32ToHoleyFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ChangeInt32ToHoleyFloat64>(node)
                );
            }
            opcode::kChangeIntPtrToFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ChangeIntPtrToFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ChangeIntPtrToFloat64>(node)
                );
            }
            opcode::kChangeUint32ToFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ChangeUint32ToFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ChangeUint32ToFloat64>(node)
                );
            }
            opcode::kChangeUint32ToHoleyFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ChangeUint32ToHoleyFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ChangeUint32ToHoleyFloat64>(node)
                );
            }
            opcode::kChangeFloat64ToHoleyFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ChangeFloat64ToHoleyFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<ChangeFloat64ToHoleyFloat64>(node)
                );
            }
            opcode::kCheckedFloat64ToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedFloat64ToInt32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedFloat64ToInt32>(node)
                );
            }
            opcode::kCheckedFloat64ToUint32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedFloat64ToUint32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedFloat64ToUint32>(node)
                );
            }
            opcode::kCheckedFloat64ToSmiSizedInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedFloat64ToSmiSizedInt32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedFloat64ToSmiSizedInt32>(node)
                );
            }
            opcode::kCheckedHoleyFloat64ToSmiSizedInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedHoleyFloat64ToSmiSizedInt32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedHoleyFloat64ToSmiSizedInt32>(node)
                );
            }
            opcode::kCheckedHoleyFloat64ToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedHoleyFloat64ToInt32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedHoleyFloat64ToInt32>(node)
                );
            }
            opcode::kCheckedHoleyFloat64ToUint32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedHoleyFloat64ToUint32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedHoleyFloat64ToUint32>(node)
                );
            }
            opcode::kCheckedHoleyFloat64ToFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedHoleyFloat64ToFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedHoleyFloat64ToFloat64>(node)
                );
            }
            opcode::kCheckedInt32ToUint32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedInt32ToUint32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckedInt32ToUint32>(node));
            }
            opcode::kCheckedIntPtrToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedIntPtrToInt32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckedIntPtrToInt32>(node));
            }
            opcode::kCheckedIntPtrToUint32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedIntPtrToUint32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedIntPtrToUint32>(node)
                );
            }
            opcode::kCheckedObjectToIndex => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedObjectToIndex,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckedObjectToIndex>(node));
            }
            opcode::kCheckedNumberToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedNumberToInt32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckedNumberToInt32>(node));
            }
            opcode::kCheckedNumberToFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedNumberToFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedNumberToFloat64>(node)
                );
            }
            opcode::kCheckedSmiSizedInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedSmiSizedInt32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckedSmiSizedInt32>(node));
            }
            opcode::kCheckedSmiTagFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedSmiTagFloat64,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckedSmiTagFloat64>(node));
            }
            opcode::kCheckedSmiTagHoleyFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedSmiTagHoleyFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CheckedSmiTagHoleyFloat64>(node)
                );
            }
            opcode::kCheckedSmiTagInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedSmiTagInt32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckedSmiTagInt32>(node));
            }
            opcode::kCheckedSmiTagIntPtr => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedSmiTagIntPtr,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckedSmiTagIntPtr>(node));
            }
            opcode::kCheckedSmiTagUint32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedSmiTagUint32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckedSmiTagUint32>(node));
            }
            opcode::kCheckedSmiUntag => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedSmiUntag,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckedSmiUntag>(node));
            }
            opcode::kCheckedUint32ToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedUint32ToInt32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckedUint32ToInt32>(node));
            }
            opcode::kFloat64ToTagged => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64ToTagged,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64ToTagged>(node));
            }
            opcode::kHoleyFloat64ToTagged => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    HoleyFloat64ToTagged,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<HoleyFloat64ToTagged>(node));
            }
            opcode::kInt32ToNumber => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32ToNumber,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32ToNumber>(node));
            }
            opcode::kIntPtrToNumber => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    IntPtrToNumber,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<IntPtrToNumber>(node));
            }
            opcode::kUint32ToNumber => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Uint32ToNumber,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Uint32ToNumber>(node));
            }
            opcode::kUnsafeFloat64ToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeFloat64ToInt32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeFloat64ToInt32>(node));
            }
            opcode::kUnsafeHoleyFloat64ToInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeHoleyFloat64ToInt32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeHoleyFloat64ToInt32>(node)
                );
            }
            opcode::kUnsafeInt32ToUint32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeInt32ToUint32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeInt32ToUint32>(node));
            }
            opcode::kUnsafeNumberToFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeNumberToFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeNumberToFloat64>(node)
                );
            }
            opcode::kUnsafeSmiTagInt32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeSmiTagInt32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeSmiTagInt32>(node));
            }
            opcode::kUnsafeSmiTagFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeSmiTagFloat64,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeSmiTagFloat64>(node));
            }
            opcode::kUnsafeSmiTagHoleyFloat64 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeSmiTagHoleyFloat64,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeSmiTagHoleyFloat64>(node)
                );
            }
            opcode::kUnsafeSmiTagIntPtr => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeSmiTagIntPtr,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeSmiTagIntPtr>(node));
            }
            opcode::kUnsafeSmiTagUint32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeSmiTagUint32,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeSmiTagUint32>(node));
            }
            opcode::kUnsafeSmiUntag => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    UnsafeSmiUntag,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<UnsafeSmiUntag>(node));
            }
            opcode::kInt32BitwiseAnd => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32BitwiseAnd,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32BitwiseAnd>(node));
            }
            opcode::kInt32BitwiseOr => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32BitwiseOr,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32BitwiseOr>(node));
            }
            opcode::kInt32BitwiseXor => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32BitwiseXor,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32BitwiseXor>(node));
            }
            opcode::kInt32ShiftLeft => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32ShiftLeft,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32ShiftLeft>(node));
            }
            opcode::kInt32ShiftRight => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32ShiftRight,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32ShiftRight>(node));
            }
            opcode::kInt32ShiftRightLogical => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32ShiftRightLogical,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Int32ShiftRightLogical>(node)
                );
            }
            opcode::kInt32AbsWithOverflow => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32AbsWithOverflow,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32AbsWithOverflow>(node));
            }
            opcode::kInt32Add => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32Add,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32Add>(node));
            }
            opcode::kInt32Subtract => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32Subtract,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32Subtract>(node));
            }
            opcode::kInt32Multiply => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32Multiply,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32Multiply>(node));
            }
            opcode::kInt32MultiplyOverflownBits => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32MultiplyOverflownBits,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Int32MultiplyOverflownBits>(node)
                );
            }
            opcode::kInt32Divide => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32Divide,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32Divide>(node));
            }
            opcode::kInt32Increment => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32Increment,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32Increment>(node));
            }
            opcode::kInt32Decrement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32Decrement,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32Decrement>(node));
            }
            opcode::kInt32AddWithOverflow => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32AddWithOverflow,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32AddWithOverflow>(node));
            }
            opcode::kInt32SubtractWithOverflow => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32SubtractWithOverflow,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Int32SubtractWithOverflow>(node)
                );
            }
            opcode::kInt32MultiplyWithOverflow => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32MultiplyWithOverflow,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Int32MultiplyWithOverflow>(node)
                );
            }
            opcode::kInt32DivideWithOverflow => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32DivideWithOverflow,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Int32DivideWithOverflow>(node)
                );
            }
            opcode::kInt32ModulusWithOverflow => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32ModulusWithOverflow,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Int32ModulusWithOverflow>(node)
                );
            }
            opcode::kInt32BitwiseNot => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32BitwiseNot,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32BitwiseNot>(node));
            }
            opcode::kInt32NegateWithOverflow => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32NegateWithOverflow,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Int32NegateWithOverflow>(node)
                );
            }
            opcode::kInt32IncrementWithOverflow => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32IncrementWithOverflow,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Int32IncrementWithOverflow>(node)
                );
            }
            opcode::kInt32DecrementWithOverflow => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32DecrementWithOverflow,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Int32DecrementWithOverflow>(node)
                );
            }
            opcode::kInt32Compare => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32Compare,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32Compare>(node));
            }
            opcode::kInt32ToBoolean => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Int32ToBoolean,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Int32ToBoolean>(node));
            }
            opcode::kFloat64Abs => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Abs,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Abs>(node));
            }
            opcode::kFloat64Add => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Add,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Add>(node));
            }
            opcode::kFloat64SpeculateSafeAdd => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64SpeculateSafeAdd,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Float64SpeculateSafeAdd>(node)
                );
            }
            opcode::kFloat64Subtract => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Subtract,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Subtract>(node));
            }
            opcode::kFloat64Multiply => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Multiply,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Multiply>(node));
            }
            opcode::kFloat64Divide => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Divide,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Divide>(node));
            }
            opcode::kFloat64Exponentiate => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Exponentiate,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Exponentiate>(node));
            }
            opcode::kFloat64Modulus => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Modulus,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Modulus>(node));
            }
            opcode::kFloat64Negate => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Negate,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Negate>(node));
            }
            opcode::kFloat64Max => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Max,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Max>(node));
            }
            opcode::kFloat64Min => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Min,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Min>(node));
            }
            opcode::kFloat64RoundToFloat32 => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64RoundToFloat32,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<Float64RoundToFloat32>(node)
                );
            }
            opcode::kFloat64Round => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Round,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Round>(node));
            }
            opcode::kFloat64Compare => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Compare,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Compare>(node));
            }
            opcode::kFloat64SameValue => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64SameValue,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64SameValue>(node));
            }
            opcode::kFloat64ToBoolean => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64ToBoolean,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64ToBoolean>(node));
            }
            opcode::kFloat64Ieee754Unary => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Ieee754Unary,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Ieee754Unary>(node));
            }
            opcode::kFloat64Ieee754Binary => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Ieee754Binary,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Ieee754Binary>(node));
            }
            opcode::kFloat64Sqrt => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Float64Sqrt,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Float64Sqrt>(node));
            }
            opcode::kCheckedSmiIncrement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedSmiIncrement,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckedSmiIncrement>(node));
            }
            opcode::kCheckedSmiDecrement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckedSmiDecrement,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckedSmiDecrement>(node));
            }
            opcode::kGenericAdd => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericAdd,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericAdd>(node));
            }
            opcode::kGenericSubtract => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericSubtract,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericSubtract>(node));
            }
            opcode::kGenericMultiply => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericMultiply,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericMultiply>(node));
            }
            opcode::kGenericDivide => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericDivide,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericDivide>(node));
            }
            opcode::kGenericModulus => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericModulus,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericModulus>(node));
            }
            opcode::kGenericExponentiate => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericExponentiate,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericExponentiate>(node));
            }
            opcode::kGenericBitwiseAnd => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericBitwiseAnd,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericBitwiseAnd>(node));
            }
            opcode::kGenericBitwiseOr => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericBitwiseOr,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericBitwiseOr>(node));
            }
            opcode::kGenericBitwiseXor => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericBitwiseXor,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericBitwiseXor>(node));
            }
            opcode::kGenericShiftLeft => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericShiftLeft,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericShiftLeft>(node));
            }
            opcode::kGenericShiftRight => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericShiftRight,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericShiftRight>(node));
            }
            opcode::kGenericShiftRightLogical => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericShiftRightLogical,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<GenericShiftRightLogical>(node)
                );
            }
            opcode::kGenericBitwiseNot => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericBitwiseNot,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericBitwiseNot>(node));
            }
            opcode::kGenericNegate => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericNegate,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericNegate>(node));
            }
            opcode::kGenericIncrement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericIncrement,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericIncrement>(node));
            }
            opcode::kGenericDecrement => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericDecrement,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericDecrement>(node));
            }
            opcode::kGenericEqual => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericEqual,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericEqual>(node));
            }
            opcode::kGenericStrictEqual => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericStrictEqual,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericStrictEqual>(node));
            }
            opcode::kGenericLessThan => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericLessThan,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericLessThan>(node));
            }
            opcode::kGenericLessThanOrEqual => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericLessThanOrEqual,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<GenericLessThanOrEqual>(node)
                );
            }
            opcode::kGenericGreaterThan => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericGreaterThan,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<GenericGreaterThan>(node));
            }
            opcode::kGenericGreaterThanOrEqual => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    GenericGreaterThanOrEqual,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<GenericGreaterThanOrEqual>(node)
                );
            }
            opcode::kBigIntBinaryOperation => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BigIntBinaryOperation,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BigIntBinaryOperation>(node)
                );
            }
            opcode::kBigIntCompare => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BigIntCompare,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<BigIntCompare>(node));
            }
            opcode::kBigIntNegate => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BigIntNegate,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<BigIntNegate>(node));
            }
            opcode::kBuiltinStringFromCharCode => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BuiltinStringFromCharCode,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BuiltinStringFromCharCode>(node)
                );
            }
            opcode::kBuiltinStringPrototypeCharCodeOrCodePointAt => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BuiltinStringPrototypeCharCodeOrCodePointAt,
                >(
                    &raw mut (*this).node_processor_,
                    NodeBase::Cast::<BuiltinStringPrototypeCharCodeOrCodePointAt>(node),
                );
            }
            opcode::kCreateFastArrayElements => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CreateFastArrayElements,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<CreateFastArrayElements>(node)
                );
            }
            opcode::kNewConsString => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    NewConsString,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<NewConsString>(node));
            }
            opcode::kMapPrototypeGet => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    MapPrototypeGet,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<MapPrototypeGet>(node));
            }
            opcode::kMapPrototypeGetInt32Key => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    MapPrototypeGetInt32Key,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<MapPrototypeGetInt32Key>(node)
                );
            }
            opcode::kSetPrototypeHas => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    SetPrototypeHas,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<SetPrototypeHas>(node));
            }
            opcode::kWeakMapPrototypeGet => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    WeakMapPrototypeGet,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<WeakMapPrototypeGet>(node));
            }
            opcode::kObjectIsArray => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ObjectIsArray,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ObjectIsArray>(node));
            }
            opcode::kProcessWasmArgument => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    ProcessWasmArgument,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<ProcessWasmArgument>(node));
            }
            opcode::kAbort => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Abort,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Abort>(node));
            }
            opcode::kReturn => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Return,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Return>(node));
            }
            opcode::kDeopt => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Deopt,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Deopt>(node));
            }
            opcode::kThrow => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Throw,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Throw>(node));
            }
            opcode::kSwitch => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Switch,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Switch>(node));
            }
            opcode::kBranchIfSmi => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfSmi,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfSmi>(node));
            }
            opcode::kBranchIfRootConstant => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfRootConstant,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfRootConstant>(node));
            }
            opcode::kBranchIfToBooleanTrue => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfToBooleanTrue,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfToBooleanTrue>(node)
                );
            }
            opcode::kBranchIfInt32ToBooleanTrue => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfInt32ToBooleanTrue,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfInt32ToBooleanTrue>(node)
                );
            }
            opcode::kBranchIfInt32BitwiseAndNonZero => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfInt32BitwiseAndNonZero,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfInt32BitwiseAndNonZero>(node)
                );
            }
            opcode::kBranchIfIntPtrToBooleanTrue => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfIntPtrToBooleanTrue,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfIntPtrToBooleanTrue>(node)
                );
            }
            opcode::kBranchIfFloat64ToBooleanTrue => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfFloat64ToBooleanTrue,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfFloat64ToBooleanTrue>(node)
                );
            }
            opcode::kBranchIfHoleyFloat64ToBooleanTrue => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfHoleyFloat64ToBooleanTrue,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfHoleyFloat64ToBooleanTrue>(node)
                );
            }
            opcode::kBranchIfFloat64IsHole => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfFloat64IsHole,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfFloat64IsHole>(node)
                );
            }
            opcode::kBranchIfFloat64IsUndefinedOrHole => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfFloat64IsUndefinedOrHole,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfFloat64IsUndefinedOrHole>(node)
                );
            }
            opcode::kBranchIfReferenceEqual => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfReferenceEqual,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfReferenceEqual>(node)
                );
            }
            opcode::kBranchIfInt32Compare => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfInt32Compare,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfInt32Compare>(node));
            }
            opcode::kBranchIfUint32Compare => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfUint32Compare,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfUint32Compare>(node)
                );
            }
            opcode::kBranchIfFloat64Compare => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfFloat64Compare,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfFloat64Compare>(node)
                );
            }
            opcode::kBranchIfUndefinedOrNull => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfUndefinedOrNull,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfUndefinedOrNull>(node)
                );
            }
            opcode::kBranchIfUndetectable => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfUndetectable,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfUndetectable>(node));
            }
            opcode::kBranchIfJSReceiver => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfJSReceiver,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfJSReceiver>(node));
            }
            opcode::kBranchIfTypedArrayBounds => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    BranchIfTypedArrayBounds,
                >(
                    &raw mut (*this).node_processor_, NodeBase::Cast::<BranchIfTypedArrayBounds>(node)
                );
            }
            opcode::kJump => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    Jump,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<Jump>(node));
            }
            opcode::kCheckpointedJump => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    CheckpointedJump,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<CheckpointedJump>(node));
            }
            opcode::kJumpLoop => {
                return maglev_NodeMultiProcessor_fc233::<FirstBackwardProcessor, SecondBackwardProcessor>::Process::<
                    JumpLoop,
                >(&raw mut (*this).node_processor_, NodeBase::Cast::<JumpLoop>(node));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl maglev_NodeMultiProcessor_0bbd1 {
    #[inline(always)]
    pub unsafe fn Process(this: *mut Self, node: *mut NodeBase) -> ProcessResult { process_result::kContinue }
}

impl maglev_NodeMultiProcessor_fc233<FirstBackwardProcessor, SecondBackwardProcessor> {
    #[inline]
    pub unsafe fn maglev_PreProcessGraph_Graph_ptr_13040(this: *mut Self, graph: *mut Graph) {
        FirstBackwardProcessor::PreProcessGraph(&raw mut (*this).processor_, graph);
        maglev_NodeMultiProcessor_09f8b::<SecondBackwardProcessor>::maglev_PreProcessGraph_Graph_ptr_5376c(
            this as *mut maglev_NodeMultiProcessor_09f8b<SecondBackwardProcessor>,
            graph,
        );
    }

    #[inline]
    pub unsafe fn maglev_PostProcessGraph_Graph_ptr_1b515(this: *mut Self, graph: *mut Graph) {
        // Post process in reverse order because that kind of makes sense.
        maglev_NodeMultiProcessor_09f8b::<SecondBackwardProcessor>::maglev_PostProcessGraph_Graph_ptr_fe27c(
            this as *mut maglev_NodeMultiProcessor_09f8b<SecondBackwardProcessor>,
            graph,
        );
        FirstBackwardProcessor::PostProcessGraph(&raw mut (*this).processor_, graph);
    }

    #[inline]
    pub unsafe fn maglev_PostProcessBasicBlock_BasicBlock_ptr_40074(
        this: *mut Self,
        block: *mut BasicBlock,
    ) -> BlockProcessResult {
        let post_action = maglev_NodeMultiProcessor_09f8b::<SecondBackwardProcessor>::maglev_PostProcessBasicBlock_BasicBlock_ptr_85ca8(this as *mut maglev_NodeMultiProcessor_09f8b<SecondBackwardProcessor>, block);
        match post_action {
            block_process_result::kContinue => {
                return FirstBackwardProcessor::PostProcessBasicBlock(&raw mut (*this).processor_, block);
            }
            block_process_result::kRevisitLoop => {
                // TODO(dmercadier): How to combine this with multiple processors
                // depends on the needs of the actual processors. Implement once needed.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            block_process_result::kSkip => {
                // The block has already been processed, there is nothing to skip.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::unreachable()
    }

    #[inline]
    pub unsafe fn maglev_PreProcessBasicBlock_BasicBlock_ptr_bfabf(
        this: *mut Self,
        block: *mut BasicBlock,
    ) -> BlockProcessResult {
        let res = FirstBackwardProcessor::PreProcessBasicBlock(&raw mut (*this).processor_, block);
        match res {
            block_process_result::kContinue => return maglev_NodeMultiProcessor_09f8b::<SecondBackwardProcessor>::maglev_PreProcessBasicBlock_BasicBlock_ptr_f78c0(this as *mut maglev_NodeMultiProcessor_09f8b<SecondBackwardProcessor>, block),
            block_process_result::kSkip => return res,
            block_process_result::kRevisitLoop => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl maglev_NodeMultiProcessor_09f8b<SecondBackwardProcessor> {
    #[inline]
    pub unsafe fn maglev_PreProcessGraph_Graph_ptr_5376c(this: *mut Self, graph: *mut Graph) {
        SecondBackwardProcessor::PreProcessGraph(&raw mut (*this).processor_, graph);
    }

    #[inline]
    pub unsafe fn maglev_PostProcessGraph_Graph_ptr_fe27c(this: *mut Self, graph: *mut Graph) {
        // Post process in reverse order because that kind of makes sense.
        SecondBackwardProcessor::PostProcessGraph(&raw mut (*this).processor_, graph);
    }

    #[inline]
    pub unsafe fn maglev_PostProcessBasicBlock_BasicBlock_ptr_85ca8(
        this: *mut Self,
        block: *mut BasicBlock,
    ) -> BlockProcessResult {
        let post_action =
            maglev_NodeMultiProcessor_0bbd1::PostProcessBasicBlock(this as *mut maglev_NodeMultiProcessor_0bbd1, block);
        match post_action {
            block_process_result::kContinue => {
                return SecondBackwardProcessor::PostProcessBasicBlock(&raw mut (*this).processor_, block);
            }
            block_process_result::kRevisitLoop => {
                // TODO(dmercadier): How to combine this with multiple processors
                // depends on the needs of the actual processors. Implement once needed.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            block_process_result::kSkip => {
                // The block has already been processed, there is nothing to skip.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::unreachable()
    }

    #[inline]
    pub unsafe fn maglev_PreProcessBasicBlock_BasicBlock_ptr_f78c0(
        this: *mut Self,
        block: *mut BasicBlock,
    ) -> BlockProcessResult {
        let res = SecondBackwardProcessor::PreProcessBasicBlock(&raw mut (*this).processor_, block);
        match res {
            block_process_result::kContinue => {
                return maglev_NodeMultiProcessor_0bbd1::PreProcessBasicBlock(
                    this as *mut maglev_NodeMultiProcessor_0bbd1,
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
