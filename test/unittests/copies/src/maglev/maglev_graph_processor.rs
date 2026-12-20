// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-processor.h

use crate::lib::iterator::{ne_ptr, reverse_iterator};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::unreachable;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::compiler::heap_refs::HeapObjectRef;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphBackwardProcessorFirstBackwardProcessor,
    GraphBackwardProcessorProcessGraphClosureFirstBackwardProcessor, NodeMultiProcessor, NodeMultiProcessor_5,
    NodeMultiProcessor_6, ProcessResult, get_local_heap_for_safepoint_polling,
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
    NumberToString, ObjectIsArray, Opcode, Phi, ProcessWasmArgument, ReduceInterruptBudgetForLoop,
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
    UpdateJSArrayLength, VirtualObject, WeakMapPrototypeGet,
};
use crate::src::roots::roots::RootIndex;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::maglev::maglev_graph_processor_unittest::{FirstBackwardProcessor, SecondBackwardProcessor};

impl GraphBackwardProcessorFirstBackwardProcessor {
    #[inline]
    pub unsafe fn new(args: FirstBackwardProcessor, args_2: SecondBackwardProcessor) -> Self {
        Self {
            node_processor: NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::new(args, args_2),
        }
    }

    #[inline]
    pub unsafe fn process_graph(this: *mut Self, graph: *mut Graph) {
        let local_heap = get_local_heap_for_safepoint_polling(graph);
        NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::pre_process_graph_first_backward_processor(&raw mut (*this).node_processor, graph);
        let range = reversed::<
            *mut ZoneVector<*mut BasicBlock>,
            reverse_iterator<*mut *mut BasicBlock>,
            ZoneVector<*mut BasicBlock>,
        >(Graph::blocks(graph));
        let mut begin = range.begin();
        let end = range.end();
        while ne_ptr::<*mut BasicBlock>(begin, end) {
            'next: {
                let block = *begin.deref();
                if BasicBlock::is_dead(block) {
                    break 'next;
                }
                LocalHeap::safepoint(local_heap);
                let preprocess_result =
                    NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::pre_process_basic_block(
                        &raw mut (*this).node_processor,
                        block,
                    );
                match preprocess_result {
                    BlockProcessResult::Continue => {}
                    BlockProcessResult::Skip => break 'next,
                    BlockProcessResult::RevisitLoop => {
                        unreachable!();
                    }
                }
                let control_result = Self::process_node_base(this, BasicBlock::control_node(block) as *mut NodeBase);
                match control_result {
                    ProcessResult::Continue => {}
                    ProcessResult::Abort => return,
                    ProcessResult::Revisit | ProcessResult::Remove | ProcessResult::TruncateBlock => {
                        unreachable!();
                    }
                }
                let range_2 =
                    reversed::<*mut ZoneVector<*mut Node>, reverse_iterator<*mut *mut Node>, ZoneVector<*mut Node>>(
                        BasicBlock::nodes(block),
                    );
                let mut begin_2 = range_2.begin();
                let end_2 = range_2.end();
                while ne_ptr::<*mut Node>(begin_2, end_2) {
                    'next2: {
                        let node = *begin_2.deref();
                        if node.is_null() {
                            break 'next2;
                        }
                        LocalHeap::safepoint(local_heap);
                        let result = Self::process_node_base(this, node as *mut NodeBase);
                        match result {
                            ProcessResult::Continue => {}
                            ProcessResult::Abort => return,
                            ProcessResult::Revisit | ProcessResult::Remove | ProcessResult::TruncateBlock => {
                                unreachable!();
                            }
                        }
                    }
                    reverse_iterator::<*mut *mut Node>::inc_3(&raw mut begin_2);
                }
                if BasicBlock::has_phi(block) {
                    let phis = BasicBlock::phis(block);
                    let mut it = <ThreadedListBase<Phi>>::begin(phis);
                    while !{
                        let a = <ThreadedListBase<Phi>>::end(phis);
                        it.eq(a)
                    } {
                        let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut it);
                        let result = NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                            Phi,
                        >(&raw mut (*this).node_processor, phi);
                        match result {
                            ProcessResult::Continue => {
                                <ThreadedListBaseIterator<Phi>>::inc(&raw mut it);
                            }
                            ProcessResult::Remove => {
                                it = <ThreadedListBase<Phi>>::remove_at(phis, it);
                            }
                            ProcessResult::Abort => return,
                            ProcessResult::TruncateBlock | ProcessResult::Revisit => {
                                unreachable!();
                            }
                        }
                    }
                }
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::post_process_basic_block(
                    &raw mut (*this).node_processor,
                    block,
                );
            }
            reverse_iterator::<*mut *mut BasicBlock>::inc_3(&raw mut begin);
        }
        let process_constants = GraphBackwardProcessorProcessGraphClosureFirstBackwardProcessor { this_: this };
        // LINT.IfChange(maglev_backward_constant_nodes)
        GraphBackwardProcessorProcessGraphClosureFirstBackwardProcessor::call::<HeapObjectRef, HeapConstant, (), 0>(
            &raw const process_constants,
            Graph::heap_constants(graph),
        );
        GraphBackwardProcessorProcessGraphClosureFirstBackwardProcessor::call::<RootIndex, RootConstant, (), 0>(
            &raw const process_constants,
            Graph::root(graph),
        );
        GraphBackwardProcessorProcessGraphClosureFirstBackwardProcessor::call::<i32, SmiConstant, (), 0>(
            &raw const process_constants,
            Graph::smi(graph),
        );
        GraphBackwardProcessorProcessGraphClosureFirstBackwardProcessor::call::<i32, TaggedIndexConstant, (), 0>(
            &raw const process_constants,
            Graph::tagged_index(graph),
        );
        GraphBackwardProcessorProcessGraphClosureFirstBackwardProcessor::call::<i32, Int32Constant, (), 0>(
            &raw const process_constants,
            Graph::int32(graph),
        );
        GraphBackwardProcessorProcessGraphClosureFirstBackwardProcessor::call::<u32, Uint32Constant, (), 0>(
            &raw const process_constants,
            Graph::uint32(graph),
        );
        GraphBackwardProcessorProcessGraphClosureFirstBackwardProcessor::call::<isize, IntPtrConstant, (), 0>(
            &raw const process_constants,
            Graph::intptr(graph),
        );
        GraphBackwardProcessorProcessGraphClosureFirstBackwardProcessor::call::<usize, Float64Constant, (), 0>(
            &raw const process_constants,
            Graph::float64(graph),
        );
        GraphBackwardProcessorProcessGraphClosureFirstBackwardProcessor::call::<usize, HoleyFloat64Constant, (), 0>(
            &raw const process_constants,
            Graph::holey_float64(graph),
        );
        GraphBackwardProcessorProcessGraphClosureFirstBackwardProcessor::call::<usize, HeapConstant, (), 0>(
            &raw const process_constants,
            Graph::heap_number(graph),
        );
        GraphBackwardProcessorProcessGraphClosureFirstBackwardProcessor::call::<HeapObjectRef, TrustedConstant, (), 0>(
            &raw const process_constants,
            Graph::trusted_constants(graph),
        );
        // LINT.ThenChange(/src/maglev/maglev-graph-processor.h:maglev_constant_nodes)

        NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::post_process_graph_first_backward_processor(&raw mut (*this).node_processor, graph);
    }

    #[inline]
    pub unsafe fn process_node_base(this: *mut Self, node: *mut NodeBase) -> ProcessResult {
        match NodeBase::opcode(node) {
            Opcode::AssertInt32 => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                AssertInt32,
            >(&raw mut (*this).node_processor, NodeBase::cast::<AssertInt32>(node)),
            Opcode::AssertRangeInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<AssertRangeInt32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<AssertRangeInt32>(node),
                )
            }
            Opcode::AssertRangeFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<AssertRangeFloat64>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<AssertRangeFloat64>(node),
                )
            }
            Opcode::CheckDynamicValue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckDynamicValue>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckDynamicValue>(node),
                )
            }
            Opcode::CheckInt32IsSmi => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckInt32IsSmi>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckInt32IsSmi>(node),
                )
            }
            Opcode::CheckUint32IsSmi => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckUint32IsSmi>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckUint32IsSmi>(node),
                )
            }
            Opcode::CheckIntPtrIsSmi => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckIntPtrIsSmi>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckIntPtrIsSmi>(node),
                )
            }
            Opcode::CheckFloat64IsSmi => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckFloat64IsSmi>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckFloat64IsSmi>(node),
                )
            }
            Opcode::CheckHoleyFloat64IsSmi => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckHoleyFloat64IsSmi>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckHoleyFloat64IsSmi>(node),
                )
            }
            Opcode::CheckHeapObject => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckHeapObject>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckHeapObject>(node),
                )
            }
            Opcode::CheckInt32Condition => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckInt32Condition>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckInt32Condition>(node),
                )
            }
            Opcode::CheckCacheIndicesNotCleared => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckCacheIndicesNotCleared,
                >(&raw mut (*this).node_processor, NodeBase::cast::<CheckCacheIndicesNotCleared>(node))
            }
            Opcode::CheckJSDataViewBounds => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckJSDataViewBounds>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckJSDataViewBounds>(node),
                )
            }
            Opcode::CheckTypedArrayBounds => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckTypedArrayBounds>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckTypedArrayBounds>(node),
                )
            }
            Opcode::CheckTypedArrayValid => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckTypedArrayValid>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckTypedArrayValid>(node),
                )
            }
            Opcode::CheckMaps => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                CheckMaps,
            >(&raw mut (*this).node_processor, NodeBase::cast::<CheckMaps>(node)),
            Opcode::CheckHomomorphicMap => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckHomomorphicMap>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckHomomorphicMap>(node),
                )
            }
            Opcode::CheckMapsWithMigrationAndDeopt => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckMapsWithMigrationAndDeopt,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<CheckMapsWithMigrationAndDeopt>(node)
                )
            }
            Opcode::CheckMapsWithMigration => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckMapsWithMigration>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckMapsWithMigration>(node),
                )
            }
            Opcode::CheckMapsWithAlreadyLoadedMap => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckMapsWithAlreadyLoadedMap,
                >(&raw mut (*this).node_processor, NodeBase::cast::<CheckMapsWithAlreadyLoadedMap>(node))
            }
            Opcode::CheckDetectableCallable => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckDetectableCallable>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckDetectableCallable>(node),
                )
            }
            Opcode::CheckJSReceiverOrNullOrUndefined => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckJSReceiverOrNullOrUndefined,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<CheckJSReceiverOrNullOrUndefined>(node)
                )
            }
            Opcode::CheckNotHole => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                CheckNotHole,
            >(&raw mut (*this).node_processor, NodeBase::cast::<CheckNotHole>(node)),
            Opcode::CheckNotUndefined => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckNotUndefined>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckNotUndefined>(node),
                )
            }
            Opcode::CheckHoleyFloat64NotHoleOrUndefined => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckHoleyFloat64NotHoleOrUndefined,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<CheckHoleyFloat64NotHoleOrUndefined>(node)
                )
            }
            Opcode::CheckNumber => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                CheckNumber,
            >(&raw mut (*this).node_processor, NodeBase::cast::<CheckNumber>(node)),
            Opcode::CheckSmi => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                CheckSmi,
            >(&raw mut (*this).node_processor, NodeBase::cast::<CheckSmi>(node)),
            Opcode::CheckString => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                CheckString,
            >(&raw mut (*this).node_processor, NodeBase::cast::<CheckString>(node)),
            Opcode::CheckStringOrStringWrapper => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckStringOrStringWrapper,
                >(&raw mut (*this).node_processor, NodeBase::cast::<CheckStringOrStringWrapper>(node))
            }
            Opcode::CheckStringOrOddball => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckStringOrOddball>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckStringOrOddball>(node),
                )
            }
            Opcode::CheckSymbol => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                CheckSymbol,
            >(&raw mut (*this).node_processor, NodeBase::cast::<CheckSymbol>(node)),
            Opcode::CheckValue => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                CheckValue,
            >(&raw mut (*this).node_processor, NodeBase::cast::<CheckValue>(node)),
            Opcode::CheckValueEqualsInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckValueEqualsInt32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckValueEqualsInt32>(node),
                )
            }
            Opcode::CheckFloat64SameValue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckFloat64SameValue>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckFloat64SameValue>(node),
                )
            }
            Opcode::CheckValueEqualsString => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckValueEqualsString>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckValueEqualsString>(node),
                )
            }
            Opcode::CheckInstanceType => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckInstanceType>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckInstanceType>(node),
                )
            }
            Opcode::Dead => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Dead>(
                &raw mut (*this).node_processor,
                NodeBase::cast::<Dead>(node),
            ),
            Opcode::DebugBreak => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                DebugBreak,
            >(&raw mut (*this).node_processor, NodeBase::cast::<DebugBreak>(node)),
            Opcode::Retain => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Retain>(
                &raw mut (*this).node_processor,
                NodeBase::cast::<Retain>(node),
            ),
            Opcode::MajorGCForCompilerTesting => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    MajorGCForCompilerTesting,
                >(&raw mut (*this).node_processor, NodeBase::cast::<MajorGCForCompilerTesting>(node))
            }
            Opcode::FunctionEntryStackCheck => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<FunctionEntryStackCheck>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<FunctionEntryStackCheck>(node),
                )
            }
            Opcode::GeneratorStore => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                GeneratorStore,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<GeneratorStore>(node)
            ),
            Opcode::StoreMap => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                StoreMap,
            >(&raw mut (*this).node_processor, NodeBase::cast::<StoreMap>(node)),
            Opcode::StoreFixedArrayElementWithWriteBarrier => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreFixedArrayElementWithWriteBarrier,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<StoreFixedArrayElementWithWriteBarrier>(node)
                )
            }
            Opcode::StoreFixedArrayElementNoWriteBarrier => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreFixedArrayElementNoWriteBarrier,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<StoreFixedArrayElementNoWriteBarrier>(node)
                )
            }
            Opcode::StoreFixedDoubleArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreFixedDoubleArrayElement,
                >(&raw mut (*this).node_processor, NodeBase::cast::<StoreFixedDoubleArrayElement>(node))
            }
            Opcode::StoreFixedDoubleArrayHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreFixedDoubleArrayHole,
                >(&raw mut (*this).node_processor, NodeBase::cast::<StoreFixedDoubleArrayHole>(node))
            }
            Opcode::StoreFixedHoleyDoubleArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreFixedHoleyDoubleArrayElement,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<StoreFixedHoleyDoubleArrayElement>(node)
                )
            }
            Opcode::StoreInt32 => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                StoreInt32,
            >(&raw mut (*this).node_processor, NodeBase::cast::<StoreInt32>(node)),
            Opcode::StoreFloat64 => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                StoreFloat64,
            >(&raw mut (*this).node_processor, NodeBase::cast::<StoreFloat64>(node)),
            Opcode::StoreIntTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreIntTypedArrayElement,
                >(&raw mut (*this).node_processor, NodeBase::cast::<StoreIntTypedArrayElement>(node))
            }
            Opcode::StoreDoubleTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreDoubleTypedArrayElement,
                >(&raw mut (*this).node_processor, NodeBase::cast::<StoreDoubleTypedArrayElement>(node))
            }
            Opcode::StoreIntConstantTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreIntConstantTypedArrayElement,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<StoreIntConstantTypedArrayElement>(node)
                )
            }
            Opcode::StoreDoubleConstantTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreDoubleConstantTypedArrayElement,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<StoreDoubleConstantTypedArrayElement>(node)
                )
            }
            Opcode::StoreInt32DataViewElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreInt32DataViewElement,
                >(&raw mut (*this).node_processor, NodeBase::cast::<StoreInt32DataViewElement>(node))
            }
            Opcode::StoreDoubleDataViewElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreDoubleDataViewElement,
                >(&raw mut (*this).node_processor, NodeBase::cast::<StoreDoubleDataViewElement>(node))
            }
            Opcode::StoreTaggedFieldNoWriteBarrier => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreTaggedFieldNoWriteBarrier,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<StoreTaggedFieldNoWriteBarrier>(node)
                )
            }
            Opcode::StoreTaggedFieldWithWriteBarrier => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreTaggedFieldWithWriteBarrier,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<StoreTaggedFieldWithWriteBarrier>(node)
                )
            }
            Opcode::StoreSmiContextCell => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<StoreSmiContextCell>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<StoreSmiContextCell>(node),
                )
            }
            Opcode::StoreInt32ContextCell => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<StoreInt32ContextCell>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<StoreInt32ContextCell>(node),
                )
            }
            Opcode::StoreFloat64ContextCell => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<StoreFloat64ContextCell>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<StoreFloat64ContextCell>(node),
                )
            }
            Opcode::StoreContextSlotWithWriteBarrier => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreContextSlotWithWriteBarrier,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<StoreContextSlotWithWriteBarrier>(node)
                )
            }
            Opcode::StoreTrustedPointerFieldWithWriteBarrier => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreTrustedPointerFieldWithWriteBarrier,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<StoreTrustedPointerFieldWithWriteBarrier>(node)
                )
            }
            Opcode::HandleNoHeapWritesInterrupt => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    HandleNoHeapWritesInterrupt,
                >(&raw mut (*this).node_processor, NodeBase::cast::<HandleNoHeapWritesInterrupt>(node))
            }
            Opcode::ReduceInterruptBudgetForLoop => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    ReduceInterruptBudgetForLoop,
                >(&raw mut (*this).node_processor, NodeBase::cast::<ReduceInterruptBudgetForLoop>(node))
            }
            Opcode::ReduceInterruptBudgetForReturn => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    ReduceInterruptBudgetForReturn,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<ReduceInterruptBudgetForReturn>(node)
                )
            }
            Opcode::ThrowReferenceErrorIfTdzHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    ThrowReferenceErrorIfTdzHole,
                >(&raw mut (*this).node_processor, NodeBase::cast::<ThrowReferenceErrorIfTdzHole>(node))
            }
            Opcode::ThrowSuperNotCalledIfTdzHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    ThrowSuperNotCalledIfTdzHole,
                >(&raw mut (*this).node_processor, NodeBase::cast::<ThrowSuperNotCalledIfTdzHole>(node))
            }
            Opcode::ThrowSuperAlreadyCalledIfNotTdzHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    ThrowSuperAlreadyCalledIfNotTdzHole,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<ThrowSuperAlreadyCalledIfNotTdzHole>(node)
                )
            }
            Opcode::ThrowIfNotCallable => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ThrowIfNotCallable>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ThrowIfNotCallable>(node),
                )
            }
            Opcode::ThrowIfNotSuperConstructor => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    ThrowIfNotSuperConstructor,
                >(&raw mut (*this).node_processor, NodeBase::cast::<ThrowIfNotSuperConstructor>(node))
            }
            Opcode::TransitionElementsKindOrCheckMap => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    TransitionElementsKindOrCheckMap,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<TransitionElementsKindOrCheckMap>(node)
                )
            }
            Opcode::SetContinuationPreservedEmbedderData => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    SetContinuationPreservedEmbedderData,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<SetContinuationPreservedEmbedderData>(node)
                )
            }
            Opcode::FulfillPromise => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                FulfillPromise,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<FulfillPromise>(node)
            ),
            Opcode::CheckMaglevType => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckMaglevType>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckMaglevType>(node),
                )
            }
            Opcode::Trap => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Trap>(
                &raw mut (*this).node_processor,
                NodeBase::cast::<Trap>(node),
            ),
            Opcode::ConstantGapMove => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ConstantGapMove>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ConstantGapMove>(node),
                )
            }
            Opcode::GapMove => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GapMove>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GapMove>(node),
                )
            }
            Opcode::TransitionAndStoreArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    TransitionAndStoreArrayElement,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<TransitionAndStoreArrayElement>(node)
                )
            }
            Opcode::TurbofanStaticAssert => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<TurbofanStaticAssert>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<TurbofanStaticAssert>(node),
                )
            }
            Opcode::AssertPeeled => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                AssertPeeled,
            >(&raw mut (*this).node_processor, NodeBase::cast::<AssertPeeled>(node)),
            Opcode::AssertEscapeAnalysisElided => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    AssertEscapeAnalysisElided,
                >(&raw mut (*this).node_processor, NodeBase::cast::<AssertEscapeAnalysisElided>(node))
            }
            Opcode::AssumeMap => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                AssumeMap,
            >(&raw mut (*this).node_processor, NodeBase::cast::<AssumeMap>(node)),
            Opcode::AssumeType => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                AssumeType,
            >(&raw mut (*this).node_processor, NodeBase::cast::<AssumeType>(node)),
            Opcode::Identity => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Identity,
            >(&raw mut (*this).node_processor, NodeBase::cast::<Identity>(node)),
            Opcode::DeadValue => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                DeadValue,
            >(&raw mut (*this).node_processor, NodeBase::cast::<DeadValue>(node)),
            Opcode::AllocationBlock => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<AllocationBlock>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<AllocationBlock>(node),
                )
            }
            Opcode::ArgumentsElements => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ArgumentsElements>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ArgumentsElements>(node),
                )
            }
            Opcode::ArgumentsLength => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ArgumentsLength>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ArgumentsLength>(node),
                )
            }
            Opcode::RestLength => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                RestLength,
            >(&raw mut (*this).node_processor, NodeBase::cast::<RestLength>(node)),
            Opcode::Call => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Call>(
                &raw mut (*this).node_processor,
                NodeBase::cast::<Call>(node),
            ),
            Opcode::CallBuiltin => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                CallBuiltin,
            >(&raw mut (*this).node_processor, NodeBase::cast::<CallBuiltin>(node)),
            Opcode::CallForwardVarargs => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CallForwardVarargs>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CallForwardVarargs>(node),
                )
            }
            Opcode::CallRuntime => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                CallRuntime,
            >(&raw mut (*this).node_processor, NodeBase::cast::<CallRuntime>(node)),
            Opcode::CallWithArrayLike => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CallWithArrayLike>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CallWithArrayLike>(node),
                )
            }
            Opcode::CallWithSpread => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                CallWithSpread,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<CallWithSpread>(node)
            ),
            Opcode::CallKnownApiFunction => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CallKnownApiFunction>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CallKnownApiFunction>(node),
                )
            }
            Opcode::CallKnownBuiltin => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CallKnownBuiltin>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CallKnownBuiltin>(node),
                )
            }
            Opcode::CallKnownJSFunction => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CallKnownJSFunction>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CallKnownJSFunction>(node),
                )
            }
            Opcode::CallSelf => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                CallSelf,
            >(&raw mut (*this).node_processor, NodeBase::cast::<CallSelf>(node)),
            Opcode::Construct => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Construct,
            >(&raw mut (*this).node_processor, NodeBase::cast::<Construct>(node)),
            Opcode::ConstructForwardVarargs => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ConstructForwardVarargs>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ConstructForwardVarargs>(node),
                )
            }
            Opcode::CheckConstructResult => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckConstructResult>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckConstructResult>(node),
                )
            }
            Opcode::CheckDerivedConstructResult => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckDerivedConstructResult,
                >(&raw mut (*this).node_processor, NodeBase::cast::<CheckDerivedConstructResult>(node))
            }
            Opcode::ConstructWithSpread => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ConstructWithSpread>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ConstructWithSpread>(node),
                )
            }
            Opcode::ConvertReceiver => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ConvertReceiver>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ConvertReceiver>(node),
                )
            }
            Opcode::ConvertHoleToUndefined => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ConvertHoleToUndefined>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ConvertHoleToUndefined>(node),
                )
            }
            Opcode::CreateArrayLiteral => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CreateArrayLiteral>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CreateArrayLiteral>(node),
                )
            }
            Opcode::CreateShallowArrayLiteral => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CreateShallowArrayLiteral,
                >(&raw mut (*this).node_processor, NodeBase::cast::<CreateShallowArrayLiteral>(node))
            }
            Opcode::CreateObjectLiteral => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CreateObjectLiteral>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CreateObjectLiteral>(node),
                )
            }
            Opcode::CreateShallowObjectLiteral => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CreateShallowObjectLiteral,
                >(&raw mut (*this).node_processor, NodeBase::cast::<CreateShallowObjectLiteral>(node))
            }
            Opcode::CreateFunctionContext => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CreateFunctionContext>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CreateFunctionContext>(node),
                )
            }
            Opcode::CreateClosure => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                CreateClosure,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<CreateClosure>(node)
            ),
            Opcode::FastCreateClosure => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<FastCreateClosure>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<FastCreateClosure>(node),
                )
            }
            Opcode::CreateRegExpLiteral => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CreateRegExpLiteral>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CreateRegExpLiteral>(node),
                )
            }
            Opcode::DeleteProperty => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                DeleteProperty,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<DeleteProperty>(node)
            ),
            Opcode::EnsureWritableFastElements => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    EnsureWritableFastElements,
                >(&raw mut (*this).node_processor, NodeBase::cast::<EnsureWritableFastElements>(node))
            }
            Opcode::ExtendPropertiesBackingStore => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    ExtendPropertiesBackingStore,
                >(&raw mut (*this).node_processor, NodeBase::cast::<ExtendPropertiesBackingStore>(node))
            }
            Opcode::InlinedAllocation => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<InlinedAllocation>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<InlinedAllocation>(node),
                )
            }
            Opcode::ForInPrepare => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                ForInPrepare,
            >(&raw mut (*this).node_processor, NodeBase::cast::<ForInPrepare>(node)),
            Opcode::ForInNext => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                ForInNext,
            >(&raw mut (*this).node_processor, NodeBase::cast::<ForInNext>(node)),
            Opcode::GeneratorRestoreRegister => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GeneratorRestoreRegister>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GeneratorRestoreRegister>(node),
                )
            }
            Opcode::GetIterator => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                GetIterator,
            >(&raw mut (*this).node_processor, NodeBase::cast::<GetIterator>(node)),
            Opcode::GetSecondReturnedValue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GetSecondReturnedValue>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GetSecondReturnedValue>(node),
                )
            }
            Opcode::GetTemplateObject => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GetTemplateObject>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GetTemplateObject>(node),
                )
            }
            Opcode::HasInPrototypeChain => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<HasInPrototypeChain>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<HasInPrototypeChain>(node),
                )
            }
            Opcode::InitialValue => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                InitialValue,
            >(&raw mut (*this).node_processor, NodeBase::cast::<InitialValue>(node)),
            Opcode::LoadTaggedField => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<LoadTaggedField>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<LoadTaggedField>(node),
                )
            }
            Opcode::LoadContextSlotNoCells => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<LoadContextSlotNoCells>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<LoadContextSlotNoCells>(node),
                )
            }
            Opcode::LoadContextSlot => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<LoadContextSlot>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<LoadContextSlot>(node),
                )
            }
            Opcode::LoadFloat64 => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                LoadFloat64,
            >(&raw mut (*this).node_processor, NodeBase::cast::<LoadFloat64>(node)),
            Opcode::LoadInt32 => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                LoadInt32,
            >(&raw mut (*this).node_processor, NodeBase::cast::<LoadInt32>(node)),
            Opcode::LoadTaggedFieldByFieldIndex => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    LoadTaggedFieldByFieldIndex,
                >(&raw mut (*this).node_processor, NodeBase::cast::<LoadTaggedFieldByFieldIndex>(node))
            }
            Opcode::LoadFixedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<LoadFixedArrayElement>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<LoadFixedArrayElement>(node),
                )
            }
            Opcode::LoadFixedDoubleArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    LoadFixedDoubleArrayElement,
                >(&raw mut (*this).node_processor, NodeBase::cast::<LoadFixedDoubleArrayElement>(node))
            }
            Opcode::LoadHoleyFixedDoubleArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    LoadHoleyFixedDoubleArrayElement,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<LoadHoleyFixedDoubleArrayElement>(node)
                )
            }
            Opcode::LoadInt32DataViewElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<LoadInt32DataViewElement>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<LoadInt32DataViewElement>(node),
                )
            }
            Opcode::LoadUint32DataViewElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    LoadUint32DataViewElement,
                >(&raw mut (*this).node_processor, NodeBase::cast::<LoadUint32DataViewElement>(node))
            }
            Opcode::LoadDoubleDataViewElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    LoadDoubleDataViewElement,
                >(&raw mut (*this).node_processor, NodeBase::cast::<LoadDoubleDataViewElement>(node))
            }
            Opcode::LoadTypedArrayLength => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<LoadTypedArrayLength>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<LoadTypedArrayLength>(node),
                )
            }
            Opcode::LoadDataViewByteLength => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<LoadDataViewByteLength>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<LoadDataViewByteLength>(node),
                )
            }
            Opcode::LoadDataViewDataPointer => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<LoadDataViewDataPointer>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<LoadDataViewDataPointer>(node),
                )
            }
            Opcode::LoadSignedIntTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    LoadSignedIntTypedArrayElement,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<LoadSignedIntTypedArrayElement>(node)
                )
            }
            Opcode::LoadUnsignedIntTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    LoadUnsignedIntTypedArrayElement,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<LoadUnsignedIntTypedArrayElement>(node)
                )
            }
            Opcode::LoadDoubleTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    LoadDoubleTypedArrayElement,
                >(&raw mut (*this).node_processor, NodeBase::cast::<LoadDoubleTypedArrayElement>(node))
            }
            Opcode::LoadSignedIntConstantTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    LoadSignedIntConstantTypedArrayElement,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<LoadSignedIntConstantTypedArrayElement>(node)
                )
            }
            Opcode::LoadUnsignedIntConstantTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    LoadUnsignedIntConstantTypedArrayElement,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<LoadUnsignedIntConstantTypedArrayElement>(node)
                )
            }
            Opcode::LoadDoubleConstantTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    LoadDoubleConstantTypedArrayElement,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<LoadDoubleConstantTypedArrayElement>(node)
                )
            }
            Opcode::LoadEnumCacheLength => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<LoadEnumCacheLength>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<LoadEnumCacheLength>(node),
                )
            }
            Opcode::LoadGlobal => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                LoadGlobal,
            >(&raw mut (*this).node_processor, NodeBase::cast::<LoadGlobal>(node)),
            Opcode::LoadNamedGeneric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<LoadNamedGeneric>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<LoadNamedGeneric>(node),
                )
            }
            Opcode::LoadNamedFromSuperGeneric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    LoadNamedFromSuperGeneric,
                >(&raw mut (*this).node_processor, NodeBase::cast::<LoadNamedFromSuperGeneric>(node))
            }
            Opcode::LoadDictionaryField => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<LoadDictionaryField>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<LoadDictionaryField>(node),
                )
            }
            Opcode::MaybeGrowFastElements => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<MaybeGrowFastElements>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<MaybeGrowFastElements>(node),
                )
            }
            Opcode::MigrateMapIfNeeded => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<MigrateMapIfNeeded>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<MigrateMapIfNeeded>(node),
                )
            }
            Opcode::SetNamedGeneric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<SetNamedGeneric>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<SetNamedGeneric>(node),
                )
            }
            Opcode::DefineNamedOwnGeneric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<DefineNamedOwnGeneric>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<DefineNamedOwnGeneric>(node),
                )
            }
            Opcode::StoreInArrayLiteralGeneric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    StoreInArrayLiteralGeneric,
                >(&raw mut (*this).node_processor, NodeBase::cast::<StoreInArrayLiteralGeneric>(node))
            }
            Opcode::StoreGlobal => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                StoreGlobal,
            >(&raw mut (*this).node_processor, NodeBase::cast::<StoreGlobal>(node)),
            Opcode::GetKeyedGeneric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GetKeyedGeneric>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GetKeyedGeneric>(node),
                )
            }
            Opcode::SetKeyedGeneric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<SetKeyedGeneric>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<SetKeyedGeneric>(node),
                )
            }
            Opcode::DefineKeyedOwnGeneric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<DefineKeyedOwnGeneric>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<DefineKeyedOwnGeneric>(node),
                )
            }
            Opcode::Phi => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Phi>(
                &raw mut (*this).node_processor,
                NodeBase::cast::<Phi>(node),
            ),
            Opcode::RegisterInput => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                RegisterInput,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<RegisterInput>(node)
            ),
            Opcode::CheckedInternalizedString => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckedInternalizedString,
                >(&raw mut (*this).node_processor, NodeBase::cast::<CheckedInternalizedString>(node))
            }
            Opcode::TruncateCheckedNumberAsSafeIntToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    TruncateCheckedNumberAsSafeIntToInt32,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<TruncateCheckedNumberAsSafeIntToInt32>(node)
                )
            }
            Opcode::TruncateUnsafeNumberAsSafeIntToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    TruncateUnsafeNumberAsSafeIntToInt32,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<TruncateUnsafeNumberAsSafeIntToInt32>(node)
                )
            }
            Opcode::TruncateFloat64AsSafeIntToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    TruncateFloat64AsSafeIntToInt32,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<TruncateFloat64AsSafeIntToInt32>(node)
                )
            }
            Opcode::TruncateHoleyFloat64AsSafeIntToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    TruncateHoleyFloat64AsSafeIntToInt32,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<TruncateHoleyFloat64AsSafeIntToInt32>(node)
                )
            }
            Opcode::TruncateCheckedNumberOrOddballToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    TruncateCheckedNumberOrOddballToInt32,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<TruncateCheckedNumberOrOddballToInt32>(node)
                )
            }
            Opcode::TruncateUnsafeNumberOrOddballToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    TruncateUnsafeNumberOrOddballToInt32,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<TruncateUnsafeNumberOrOddballToInt32>(node)
                )
            }
            Opcode::TruncateFloat64ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<TruncateFloat64ToInt32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<TruncateFloat64ToInt32>(node),
                )
            }
            Opcode::TruncateHoleyFloat64ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    TruncateHoleyFloat64ToInt32,
                >(&raw mut (*this).node_processor, NodeBase::cast::<TruncateHoleyFloat64ToInt32>(node))
            }
            Opcode::TruncateUint32ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<TruncateUint32ToInt32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<TruncateUint32ToInt32>(node),
                )
            }
            Opcode::Int32ToUint8Clamped => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Int32ToUint8Clamped>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Int32ToUint8Clamped>(node),
                )
            }
            Opcode::Uint32ToUint8Clamped => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Uint32ToUint8Clamped>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Uint32ToUint8Clamped>(node),
                )
            }
            Opcode::Float64ToUint8Clamped => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64ToUint8Clamped>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64ToUint8Clamped>(node),
                )
            }
            Opcode::CheckedNumberOrOddballToUint8Clamped => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckedNumberOrOddballToUint8Clamped,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<CheckedNumberOrOddballToUint8Clamped>(node)
                )
            }
            Opcode::Int32CountLeadingZeros => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Int32CountLeadingZeros>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Int32CountLeadingZeros>(node),
                )
            }
            Opcode::TaggedCountLeadingZeros => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<TaggedCountLeadingZeros>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<TaggedCountLeadingZeros>(node),
                )
            }
            Opcode::Float64CountLeadingZeros => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64CountLeadingZeros>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64CountLeadingZeros>(node),
                )
            }
            Opcode::IntPtrToBoolean => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<IntPtrToBoolean>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<IntPtrToBoolean>(node),
                )
            }
            Opcode::CheckedNumberOrOddballToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckedNumberOrOddballToFloat64,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<CheckedNumberOrOddballToFloat64>(node)
                )
            }
            Opcode::CheckedNumberOrOddballToHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckedNumberOrOddballToHoleyFloat64,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<CheckedNumberOrOddballToHoleyFloat64>(node)
                )
            }
            Opcode::UnsafeNumberOrOddballToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    UnsafeNumberOrOddballToFloat64,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<UnsafeNumberOrOddballToFloat64>(node)
                )
            }
            Opcode::UnsafeNumberOrOddballToHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    UnsafeNumberOrOddballToHoleyFloat64,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<UnsafeNumberOrOddballToHoleyFloat64>(node)
                )
            }
            Opcode::UnsafeHoleyFloat64ToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    UnsafeHoleyFloat64ToFloat64,
                >(&raw mut (*this).node_processor, NodeBase::cast::<UnsafeHoleyFloat64ToFloat64>(node))
            }
            Opcode::UnsafeFloat64ToHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    UnsafeFloat64ToHoleyFloat64,
                >(&raw mut (*this).node_processor, NodeBase::cast::<UnsafeFloat64ToHoleyFloat64>(node))
            }
            Opcode::Float64ToSilencedFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64ToSilencedFloat64>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64ToSilencedFloat64>(node),
                )
            }
            Opcode::HoleyFloat64IsUndefinedOrHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    HoleyFloat64IsUndefinedOrHole,
                >(&raw mut (*this).node_processor, NodeBase::cast::<HoleyFloat64IsUndefinedOrHole>(node))
            }
            Opcode::LogicalNot => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                LogicalNot,
            >(&raw mut (*this).node_processor, NodeBase::cast::<LogicalNot>(node)),
            Opcode::SetPendingMessage => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<SetPendingMessage>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<SetPendingMessage>(node),
                )
            }
            Opcode::StringAt => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                StringAt,
            >(&raw mut (*this).node_processor, NodeBase::cast::<StringAt>(node)),
            Opcode::StringEqual => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                StringEqual,
            >(&raw mut (*this).node_processor, NodeBase::cast::<StringEqual>(node)),
            Opcode::StringLength => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                StringLength,
            >(&raw mut (*this).node_processor, NodeBase::cast::<StringLength>(node)),
            Opcode::StringConcat => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                StringConcat,
            >(&raw mut (*this).node_processor, NodeBase::cast::<StringConcat>(node)),
            Opcode::StringIndexOf => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                StringIndexOf,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<StringIndexOf>(node)
            ),
            Opcode::StringLocaleCompareIntl => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<StringLocaleCompareIntl>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<StringLocaleCompareIntl>(node),
                )
            }
            Opcode::ConsStringMap => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                ConsStringMap,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<ConsStringMap>(node)
            ),
            Opcode::UnwrapStringWrapper => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<UnwrapStringWrapper>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<UnwrapStringWrapper>(node),
                )
            }
            Opcode::ToBoolean => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                ToBoolean,
            >(&raw mut (*this).node_processor, NodeBase::cast::<ToBoolean>(node)),
            Opcode::ToBooleanLogicalNot => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ToBooleanLogicalNot>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ToBooleanLogicalNot>(node),
                )
            }
            Opcode::AllocateElementsArray => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<AllocateElementsArray>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<AllocateElementsArray>(node),
                )
            }
            Opcode::TaggedEqual => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                TaggedEqual,
            >(&raw mut (*this).node_processor, NodeBase::cast::<TaggedEqual>(node)),
            Opcode::TaggedNotEqual => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                TaggedNotEqual,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<TaggedNotEqual>(node)
            ),
            Opcode::TestInstanceOf => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                TestInstanceOf,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<TestInstanceOf>(node)
            ),
            Opcode::TestUndetectable => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<TestUndetectable>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<TestUndetectable>(node),
                )
            }
            Opcode::TestTypeOf => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                TestTypeOf,
            >(&raw mut (*this).node_processor, NodeBase::cast::<TestTypeOf>(node)),
            Opcode::ToName => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ToName>(
                &raw mut (*this).node_processor,
                NodeBase::cast::<ToName>(node),
            ),
            Opcode::ToNumberOrNumeric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ToNumberOrNumeric>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ToNumberOrNumeric>(node),
                )
            }
            Opcode::ToObject => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                ToObject,
            >(&raw mut (*this).node_processor, NodeBase::cast::<ToObject>(node)),
            Opcode::ToString => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                ToString,
            >(&raw mut (*this).node_processor, NodeBase::cast::<ToString>(node)),
            Opcode::TransitionElementsKind => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<TransitionElementsKind>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<TransitionElementsKind>(node),
                )
            }
            Opcode::Int32ToString => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Int32ToString,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Int32ToString>(node)
            ),
            Opcode::Float64ToString => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64ToString>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64ToString>(node),
                )
            }
            Opcode::SmiToString => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                SmiToString,
            >(&raw mut (*this).node_processor, NodeBase::cast::<SmiToString>(node)),
            Opcode::NumberToString => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                NumberToString,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<NumberToString>(node)
            ),
            Opcode::UpdateJSArrayLength => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<UpdateJSArrayLength>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<UpdateJSArrayLength>(node),
                )
            }
            Opcode::VirtualObject => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                VirtualObject,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<VirtualObject>(node)
            ),
            Opcode::GetContinuationPreservedEmbedderData => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    GetContinuationPreservedEmbedderData,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<GetContinuationPreservedEmbedderData>(node)
                )
            }
            Opcode::ReturnedValue => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                ReturnedValue,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<ReturnedValue>(node)
            ),
            Opcode::StringSlice => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                StringSlice,
            >(&raw mut (*this).node_processor, NodeBase::cast::<StringSlice>(node)),
            Opcode::StringSubstring => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<StringSubstring>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<StringSubstring>(node),
                )
            }
            Opcode::HeapConstant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                HeapConstant,
            >(&raw mut (*this).node_processor, NodeBase::cast::<HeapConstant>(node)),
            Opcode::Float64Constant => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64Constant>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64Constant>(node),
                )
            }
            Opcode::HoleyFloat64Constant => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<HoleyFloat64Constant>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<HoleyFloat64Constant>(node),
                )
            }
            Opcode::Int32Constant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Int32Constant,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Int32Constant>(node)
            ),
            Opcode::Uint32Constant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Uint32Constant,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Uint32Constant>(node)
            ),
            Opcode::IntPtrConstant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                IntPtrConstant,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<IntPtrConstant>(node)
            ),
            Opcode::RootConstant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                RootConstant,
            >(&raw mut (*this).node_processor, NodeBase::cast::<RootConstant>(node)),
            Opcode::SmiConstant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                SmiConstant,
            >(&raw mut (*this).node_processor, NodeBase::cast::<SmiConstant>(node)),
            Opcode::TaggedIndexConstant => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<TaggedIndexConstant>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<TaggedIndexConstant>(node),
                )
            }
            Opcode::TrustedConstant => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<TrustedConstant>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<TrustedConstant>(node),
                )
            }
            Opcode::ChangeInt32ToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ChangeInt32ToFloat64>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ChangeInt32ToFloat64>(node),
                )
            }
            Opcode::ChangeInt32ToHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    ChangeInt32ToHoleyFloat64,
                >(&raw mut (*this).node_processor, NodeBase::cast::<ChangeInt32ToHoleyFloat64>(node))
            }
            Opcode::ChangeIntPtrToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ChangeIntPtrToFloat64>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ChangeIntPtrToFloat64>(node),
                )
            }
            Opcode::ChangeUint32ToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ChangeUint32ToFloat64>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ChangeUint32ToFloat64>(node),
                )
            }
            Opcode::ChangeUint32ToHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    ChangeUint32ToHoleyFloat64,
                >(&raw mut (*this).node_processor, NodeBase::cast::<ChangeUint32ToHoleyFloat64>(node))
            }
            Opcode::ChangeFloat64ToHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    ChangeFloat64ToHoleyFloat64,
                >(&raw mut (*this).node_processor, NodeBase::cast::<ChangeFloat64ToHoleyFloat64>(node))
            }
            Opcode::CheckedFloat64ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedFloat64ToInt32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedFloat64ToInt32>(node),
                )
            }
            Opcode::CheckedFloat64ToUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedFloat64ToUint32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedFloat64ToUint32>(node),
                )
            }
            Opcode::CheckedFloat64ToSmiSizedInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckedFloat64ToSmiSizedInt32,
                >(&raw mut (*this).node_processor, NodeBase::cast::<CheckedFloat64ToSmiSizedInt32>(node))
            }
            Opcode::CheckedHoleyFloat64ToSmiSizedInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckedHoleyFloat64ToSmiSizedInt32,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<CheckedHoleyFloat64ToSmiSizedInt32>(node)
                )
            }
            Opcode::CheckedHoleyFloat64ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckedHoleyFloat64ToInt32,
                >(&raw mut (*this).node_processor, NodeBase::cast::<CheckedHoleyFloat64ToInt32>(node))
            }
            Opcode::CheckedHoleyFloat64ToUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckedHoleyFloat64ToUint32,
                >(&raw mut (*this).node_processor, NodeBase::cast::<CheckedHoleyFloat64ToUint32>(node))
            }
            Opcode::CheckedHoleyFloat64ToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckedHoleyFloat64ToFloat64,
                >(&raw mut (*this).node_processor, NodeBase::cast::<CheckedHoleyFloat64ToFloat64>(node))
            }
            Opcode::CheckedInt32ToUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedInt32ToUint32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedInt32ToUint32>(node),
                )
            }
            Opcode::CheckedIntPtrToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedIntPtrToInt32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedIntPtrToInt32>(node),
                )
            }
            Opcode::CheckedIntPtrToUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedIntPtrToUint32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedIntPtrToUint32>(node),
                )
            }
            Opcode::CheckedObjectToIndex => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedObjectToIndex>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedObjectToIndex>(node),
                )
            }
            Opcode::CheckedNumberToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedNumberToInt32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedNumberToInt32>(node),
                )
            }
            Opcode::CheckedNumberToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedNumberToFloat64>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedNumberToFloat64>(node),
                )
            }
            Opcode::CheckedSmiSizedInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedSmiSizedInt32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedSmiSizedInt32>(node),
                )
            }
            Opcode::CheckedSmiTagFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedSmiTagFloat64>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedSmiTagFloat64>(node),
                )
            }
            Opcode::CheckedSmiTagHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    CheckedSmiTagHoleyFloat64,
                >(&raw mut (*this).node_processor, NodeBase::cast::<CheckedSmiTagHoleyFloat64>(node))
            }
            Opcode::CheckedSmiTagInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedSmiTagInt32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedSmiTagInt32>(node),
                )
            }
            Opcode::CheckedSmiTagIntPtr => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedSmiTagIntPtr>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedSmiTagIntPtr>(node),
                )
            }
            Opcode::CheckedSmiTagUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedSmiTagUint32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedSmiTagUint32>(node),
                )
            }
            Opcode::CheckedSmiUntag => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedSmiUntag>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedSmiUntag>(node),
                )
            }
            Opcode::CheckedUint32ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedUint32ToInt32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedUint32ToInt32>(node),
                )
            }
            Opcode::Float64ToTagged => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64ToTagged>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64ToTagged>(node),
                )
            }
            Opcode::HoleyFloat64ToTagged => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<HoleyFloat64ToTagged>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<HoleyFloat64ToTagged>(node),
                )
            }
            Opcode::Int32ToNumber => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Int32ToNumber,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Int32ToNumber>(node)
            ),
            Opcode::IntPtrToNumber => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                IntPtrToNumber,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<IntPtrToNumber>(node)
            ),
            Opcode::Uint32ToNumber => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Uint32ToNumber,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Uint32ToNumber>(node)
            ),
            Opcode::UnsafeFloat64ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<UnsafeFloat64ToInt32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<UnsafeFloat64ToInt32>(node),
                )
            }
            Opcode::UnsafeHoleyFloat64ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    UnsafeHoleyFloat64ToInt32,
                >(&raw mut (*this).node_processor, NodeBase::cast::<UnsafeHoleyFloat64ToInt32>(node))
            }
            Opcode::UnsafeInt32ToUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<UnsafeInt32ToUint32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<UnsafeInt32ToUint32>(node),
                )
            }
            Opcode::UnsafeNumberToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<UnsafeNumberToFloat64>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<UnsafeNumberToFloat64>(node),
                )
            }
            Opcode::UnsafeSmiTagInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<UnsafeSmiTagInt32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<UnsafeSmiTagInt32>(node),
                )
            }
            Opcode::UnsafeSmiTagFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<UnsafeSmiTagFloat64>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<UnsafeSmiTagFloat64>(node),
                )
            }
            Opcode::UnsafeSmiTagHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<UnsafeSmiTagHoleyFloat64>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<UnsafeSmiTagHoleyFloat64>(node),
                )
            }
            Opcode::UnsafeSmiTagIntPtr => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<UnsafeSmiTagIntPtr>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<UnsafeSmiTagIntPtr>(node),
                )
            }
            Opcode::UnsafeSmiTagUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<UnsafeSmiTagUint32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<UnsafeSmiTagUint32>(node),
                )
            }
            Opcode::UnsafeSmiUntag => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                UnsafeSmiUntag,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<UnsafeSmiUntag>(node)
            ),
            Opcode::Int32BitwiseAnd => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Int32BitwiseAnd>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Int32BitwiseAnd>(node),
                )
            }
            Opcode::Int32BitwiseOr => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Int32BitwiseOr,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Int32BitwiseOr>(node)
            ),
            Opcode::Int32BitwiseXor => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Int32BitwiseXor>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Int32BitwiseXor>(node),
                )
            }
            Opcode::Int32ShiftLeft => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Int32ShiftLeft,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Int32ShiftLeft>(node)
            ),
            Opcode::Int32ShiftRight => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Int32ShiftRight>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Int32ShiftRight>(node),
                )
            }
            Opcode::Int32ShiftRightLogical => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Int32ShiftRightLogical>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Int32ShiftRightLogical>(node),
                )
            }
            Opcode::Int32AbsWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Int32AbsWithOverflow>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Int32AbsWithOverflow>(node),
                )
            }
            Opcode::Int32Add => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Int32Add,
            >(&raw mut (*this).node_processor, NodeBase::cast::<Int32Add>(node)),
            Opcode::Int32Subtract => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Int32Subtract,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Int32Subtract>(node)
            ),
            Opcode::Int32Multiply => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Int32Multiply,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Int32Multiply>(node)
            ),
            Opcode::Int32MultiplyOverflownBits => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    Int32MultiplyOverflownBits,
                >(&raw mut (*this).node_processor, NodeBase::cast::<Int32MultiplyOverflownBits>(node))
            }
            Opcode::Int32Divide => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Int32Divide,
            >(&raw mut (*this).node_processor, NodeBase::cast::<Int32Divide>(node)),
            Opcode::Int32Increment => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Int32Increment,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Int32Increment>(node)
            ),
            Opcode::Int32Decrement => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Int32Decrement,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Int32Decrement>(node)
            ),
            Opcode::Int32AddWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Int32AddWithOverflow>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Int32AddWithOverflow>(node),
                )
            }
            Opcode::Int32SubtractWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    Int32SubtractWithOverflow,
                >(&raw mut (*this).node_processor, NodeBase::cast::<Int32SubtractWithOverflow>(node))
            }
            Opcode::Int32MultiplyWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    Int32MultiplyWithOverflow,
                >(&raw mut (*this).node_processor, NodeBase::cast::<Int32MultiplyWithOverflow>(node))
            }
            Opcode::Int32DivideWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Int32DivideWithOverflow>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Int32DivideWithOverflow>(node),
                )
            }
            Opcode::Int32ModulusWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Int32ModulusWithOverflow>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Int32ModulusWithOverflow>(node),
                )
            }
            Opcode::Int32BitwiseNot => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Int32BitwiseNot>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Int32BitwiseNot>(node),
                )
            }
            Opcode::Int32NegateWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Int32NegateWithOverflow>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Int32NegateWithOverflow>(node),
                )
            }
            Opcode::Int32IncrementWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    Int32IncrementWithOverflow,
                >(&raw mut (*this).node_processor, NodeBase::cast::<Int32IncrementWithOverflow>(node))
            }
            Opcode::Int32DecrementWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    Int32DecrementWithOverflow,
                >(&raw mut (*this).node_processor, NodeBase::cast::<Int32DecrementWithOverflow>(node))
            }
            Opcode::Int32Compare => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Int32Compare,
            >(&raw mut (*this).node_processor, NodeBase::cast::<Int32Compare>(node)),
            Opcode::Int32ToBoolean => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Int32ToBoolean,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Int32ToBoolean>(node)
            ),
            Opcode::Float64Abs => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Float64Abs,
            >(&raw mut (*this).node_processor, NodeBase::cast::<Float64Abs>(node)),
            Opcode::Float64Add => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Float64Add,
            >(&raw mut (*this).node_processor, NodeBase::cast::<Float64Add>(node)),
            Opcode::Float64SpeculateSafeAdd => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64SpeculateSafeAdd>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64SpeculateSafeAdd>(node),
                )
            }
            Opcode::Float64Subtract => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64Subtract>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64Subtract>(node),
                )
            }
            Opcode::Float64Multiply => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64Multiply>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64Multiply>(node),
                )
            }
            Opcode::Float64Divide => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Float64Divide,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Float64Divide>(node)
            ),
            Opcode::Float64Exponentiate => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64Exponentiate>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64Exponentiate>(node),
                )
            }
            Opcode::Float64Modulus => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Float64Modulus,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Float64Modulus>(node)
            ),
            Opcode::Float64Negate => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Float64Negate,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Float64Negate>(node)
            ),
            Opcode::Float64Max => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Float64Max,
            >(&raw mut (*this).node_processor, NodeBase::cast::<Float64Max>(node)),
            Opcode::Float64Min => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Float64Min,
            >(&raw mut (*this).node_processor, NodeBase::cast::<Float64Min>(node)),
            Opcode::Float64RoundToFloat32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64RoundToFloat32>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64RoundToFloat32>(node),
                )
            }
            Opcode::Float64Round => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Float64Round,
            >(&raw mut (*this).node_processor, NodeBase::cast::<Float64Round>(node)),
            Opcode::Float64Compare => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Float64Compare,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<Float64Compare>(node)
            ),
            Opcode::Float64SameValue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64SameValue>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64SameValue>(node),
                )
            }
            Opcode::Float64ToBoolean => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64ToBoolean>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64ToBoolean>(node),
                )
            }
            Opcode::Float64Ieee754Unary => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64Ieee754Unary>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64Ieee754Unary>(node),
                )
            }
            Opcode::Float64Ieee754Binary => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Float64Ieee754Binary>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<Float64Ieee754Binary>(node),
                )
            }
            Opcode::Float64Sqrt => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                Float64Sqrt,
            >(&raw mut (*this).node_processor, NodeBase::cast::<Float64Sqrt>(node)),
            Opcode::CheckedSmiIncrement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedSmiIncrement>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedSmiIncrement>(node),
                )
            }
            Opcode::CheckedSmiDecrement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckedSmiDecrement>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckedSmiDecrement>(node),
                )
            }
            Opcode::GenericAdd => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                GenericAdd,
            >(&raw mut (*this).node_processor, NodeBase::cast::<GenericAdd>(node)),
            Opcode::GenericSubtract => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericSubtract>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericSubtract>(node),
                )
            }
            Opcode::GenericMultiply => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericMultiply>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericMultiply>(node),
                )
            }
            Opcode::GenericDivide => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                GenericDivide,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<GenericDivide>(node)
            ),
            Opcode::GenericModulus => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                GenericModulus,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<GenericModulus>(node)
            ),
            Opcode::GenericExponentiate => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericExponentiate>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericExponentiate>(node),
                )
            }
            Opcode::GenericBitwiseAnd => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericBitwiseAnd>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericBitwiseAnd>(node),
                )
            }
            Opcode::GenericBitwiseOr => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericBitwiseOr>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericBitwiseOr>(node),
                )
            }
            Opcode::GenericBitwiseXor => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericBitwiseXor>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericBitwiseXor>(node),
                )
            }
            Opcode::GenericShiftLeft => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericShiftLeft>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericShiftLeft>(node),
                )
            }
            Opcode::GenericShiftRight => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericShiftRight>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericShiftRight>(node),
                )
            }
            Opcode::GenericShiftRightLogical => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericShiftRightLogical>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericShiftRightLogical>(node),
                )
            }
            Opcode::GenericBitwiseNot => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericBitwiseNot>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericBitwiseNot>(node),
                )
            }
            Opcode::GenericNegate => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                GenericNegate,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<GenericNegate>(node)
            ),
            Opcode::GenericIncrement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericIncrement>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericIncrement>(node),
                )
            }
            Opcode::GenericDecrement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericDecrement>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericDecrement>(node),
                )
            }
            Opcode::GenericEqual => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                GenericEqual,
            >(&raw mut (*this).node_processor, NodeBase::cast::<GenericEqual>(node)),
            Opcode::GenericStrictEqual => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericStrictEqual>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericStrictEqual>(node),
                )
            }
            Opcode::GenericLessThan => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericLessThan>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericLessThan>(node),
                )
            }
            Opcode::GenericLessThanOrEqual => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericLessThanOrEqual>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericLessThanOrEqual>(node),
                )
            }
            Opcode::GenericGreaterThan => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<GenericGreaterThan>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<GenericGreaterThan>(node),
                )
            }
            Opcode::GenericGreaterThanOrEqual => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    GenericGreaterThanOrEqual,
                >(&raw mut (*this).node_processor, NodeBase::cast::<GenericGreaterThanOrEqual>(node))
            }
            Opcode::BigIntBinaryOperation => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<BigIntBinaryOperation>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<BigIntBinaryOperation>(node),
                )
            }
            Opcode::BigIntCompare => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                BigIntCompare,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<BigIntCompare>(node)
            ),
            Opcode::BigIntNegate => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                BigIntNegate,
            >(&raw mut (*this).node_processor, NodeBase::cast::<BigIntNegate>(node)),
            Opcode::BuiltinStringFromCharCode => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    BuiltinStringFromCharCode,
                >(&raw mut (*this).node_processor, NodeBase::cast::<BuiltinStringFromCharCode>(node))
            }
            Opcode::BuiltinStringPrototypeCharCodeOrCodePointAt => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    BuiltinStringPrototypeCharCodeOrCodePointAt,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<BuiltinStringPrototypeCharCodeOrCodePointAt>(node)
                )
            }
            Opcode::CreateFastArrayElements => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CreateFastArrayElements>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CreateFastArrayElements>(node),
                )
            }
            Opcode::NewConsString => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                NewConsString,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<NewConsString>(node)
            ),
            Opcode::MapPrototypeGet => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<MapPrototypeGet>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<MapPrototypeGet>(node),
                )
            }
            Opcode::MapPrototypeGetInt32Key => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<MapPrototypeGetInt32Key>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<MapPrototypeGetInt32Key>(node),
                )
            }
            Opcode::SetPrototypeHas => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<SetPrototypeHas>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<SetPrototypeHas>(node),
                )
            }
            Opcode::WeakMapPrototypeGet => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<WeakMapPrototypeGet>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<WeakMapPrototypeGet>(node),
                )
            }
            Opcode::ObjectIsArray => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                ObjectIsArray,
            >(
                &raw mut (*this).node_processor, NodeBase::cast::<ObjectIsArray>(node)
            ),
            Opcode::ProcessWasmArgument => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<ProcessWasmArgument>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<ProcessWasmArgument>(node),
                )
            }
            Opcode::Abort => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Abort>(
                &raw mut (*this).node_processor,
                NodeBase::cast::<Abort>(node),
            ),
            Opcode::Return => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Return>(
                &raw mut (*this).node_processor,
                NodeBase::cast::<Return>(node),
            ),
            Opcode::Deopt => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Deopt>(
                &raw mut (*this).node_processor,
                NodeBase::cast::<Deopt>(node),
            ),
            Opcode::Throw => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Throw>(
                &raw mut (*this).node_processor,
                NodeBase::cast::<Throw>(node),
            ),
            Opcode::Switch => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Switch>(
                &raw mut (*this).node_processor,
                NodeBase::cast::<Switch>(node),
            ),
            Opcode::BranchIfSmi => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                BranchIfSmi,
            >(&raw mut (*this).node_processor, NodeBase::cast::<BranchIfSmi>(node)),
            Opcode::BranchIfRootConstant => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<BranchIfRootConstant>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<BranchIfRootConstant>(node),
                )
            }
            Opcode::BranchIfToBooleanTrue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<BranchIfToBooleanTrue>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<BranchIfToBooleanTrue>(node),
                )
            }
            Opcode::BranchIfInt32ToBooleanTrue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    BranchIfInt32ToBooleanTrue,
                >(&raw mut (*this).node_processor, NodeBase::cast::<BranchIfInt32ToBooleanTrue>(node))
            }
            Opcode::BranchIfInt32BitwiseAndNonZero => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    BranchIfInt32BitwiseAndNonZero,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<BranchIfInt32BitwiseAndNonZero>(node)
                )
            }
            Opcode::BranchIfIntPtrToBooleanTrue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    BranchIfIntPtrToBooleanTrue,
                >(&raw mut (*this).node_processor, NodeBase::cast::<BranchIfIntPtrToBooleanTrue>(node))
            }
            Opcode::BranchIfFloat64ToBooleanTrue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    BranchIfFloat64ToBooleanTrue,
                >(&raw mut (*this).node_processor, NodeBase::cast::<BranchIfFloat64ToBooleanTrue>(node))
            }
            Opcode::BranchIfHoleyFloat64ToBooleanTrue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    BranchIfHoleyFloat64ToBooleanTrue,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<BranchIfHoleyFloat64ToBooleanTrue>(node)
                )
            }
            Opcode::BranchIfFloat64IsHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<BranchIfFloat64IsHole>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<BranchIfFloat64IsHole>(node),
                )
            }
            Opcode::BranchIfFloat64IsUndefinedOrHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                    BranchIfFloat64IsUndefinedOrHole,
                >(
                    &raw mut (*this).node_processor, NodeBase::cast::<BranchIfFloat64IsUndefinedOrHole>(node)
                )
            }
            Opcode::BranchIfReferenceEqual => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<BranchIfReferenceEqual>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<BranchIfReferenceEqual>(node),
                )
            }
            Opcode::BranchIfInt32Compare => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<BranchIfInt32Compare>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<BranchIfInt32Compare>(node),
                )
            }
            Opcode::BranchIfUint32Compare => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<BranchIfUint32Compare>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<BranchIfUint32Compare>(node),
                )
            }
            Opcode::BranchIfFloat64Compare => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<BranchIfFloat64Compare>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<BranchIfFloat64Compare>(node),
                )
            }
            Opcode::BranchIfUndefinedOrNull => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<BranchIfUndefinedOrNull>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<BranchIfUndefinedOrNull>(node),
                )
            }
            Opcode::BranchIfUndetectable => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<BranchIfUndetectable>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<BranchIfUndetectable>(node),
                )
            }
            Opcode::BranchIfJSReceiver => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<BranchIfJSReceiver>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<BranchIfJSReceiver>(node),
                )
            }
            Opcode::BranchIfTypedArrayBounds => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<BranchIfTypedArrayBounds>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<BranchIfTypedArrayBounds>(node),
                )
            }
            Opcode::Jump => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<Jump>(
                &raw mut (*this).node_processor,
                NodeBase::cast::<Jump>(node),
            ),
            Opcode::CheckpointedJump => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<CheckpointedJump>(
                    &raw mut (*this).node_processor,
                    NodeBase::cast::<CheckpointedJump>(node),
                )
            }
            Opcode::JumpLoop => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process::<
                JumpLoop,
            >(&raw mut (*this).node_processor, NodeBase::cast::<JumpLoop>(node)),
        }
    }
}

impl NodeMultiProcessor_6 {
    #[inline(always)]
    pub unsafe fn process(this: *mut Self, node: *mut NodeBase) -> ProcessResult { ProcessResult::Continue }
}

impl NodeMultiProcessor<FirstBackwardProcessor, SecondBackwardProcessor> {
    #[inline]
    pub unsafe fn pre_process_graph_first_backward_processor(this: *mut Self, graph: *mut Graph) {
        FirstBackwardProcessor::pre_process_graph(&raw mut (*this).processor, graph);
        NodeMultiProcessor_5::<SecondBackwardProcessor>::pre_process_graph(
            this as *mut NodeMultiProcessor_5<SecondBackwardProcessor>,
            graph,
        );
    }

    #[inline]
    pub unsafe fn post_process_graph_first_backward_processor(this: *mut Self, graph: *mut Graph) {
        // Post process in reverse order because that kind of makes sense.
        NodeMultiProcessor_5::<SecondBackwardProcessor>::post_process_graph(
            this as *mut NodeMultiProcessor_5<SecondBackwardProcessor>,
            graph,
        );
        FirstBackwardProcessor::post_process_graph(&raw mut (*this).processor, graph);
    }
}
