// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-processor.h

use crate::lib::iterator::{ne_2, reverse_iterator};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::unreachable;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphBackwardProcessor, GraphBackwardProcessorProcessGraphClosure, NodeMultiProcessor,
    NodeMultiProcessor0, NodeMultiProcessor1, ProcessResult, get_local_heap_for_safepoint_polling,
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
use crate::test_::unittests::maglev::maglev_graph_processor_unittest::{FirstBackwardProcessor, SecondBackwardProcessor};

impl GraphBackwardProcessor<NodeMultiProcessor<FirstBackwardProcessor, SecondBackwardProcessor>> {
    #[inline]
    pub unsafe fn new(args: FirstBackwardProcessor, args_2: SecondBackwardProcessor) -> Self {
        Self { node_processor: NodeMultiProcessor::new(args, args_2) }
    }

    #[inline]
    pub unsafe fn process_graph(this: *mut Self, graph: *mut Graph) {
        let local_heap = get_local_heap_for_safepoint_polling(graph);
        NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::pre_process_graph(
            &raw mut (*this).node_processor,
            graph,
        );
        let range = reversed::<_, *mut *mut BasicBlock, _>(Graph::blocks(graph));
        let mut begin = range.begin();
        let end = range.end();
        while ne_2(begin, end) {
            'next: {
                let block = *begin.deref();
                if BasicBlock::is_dead(block) {
                    break 'next;
                }
                LocalHeap::safepoint(local_heap);
                let preprocess_result =
                    NodeMultiProcessor::pre_process_basic_block(&raw mut (*this).node_processor, block);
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
                let range_2 = reversed::<_, *mut *mut Node, _>(BasicBlock::nodes(block));
                let mut begin_2 = range_2.begin();
                let end_2 = range_2.end();
                while ne_2(begin_2, end_2) {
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
                    reverse_iterator::<*mut *mut Node>::inc_2(&raw mut begin_2);
                }
                if BasicBlock::has_phi(block) {
                    let phis = BasicBlock::phis(block);
                    let mut it = ThreadedListBase::begin_mut(phis);
                    while !{
                        let a = ThreadedListBase::end_mut(phis);
                        it.eq(a)
                    } {
                        let phi = *ThreadedListBaseIterator::deref(&raw mut it);
                        let result = NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                            &raw mut (*this).node_processor,
                            phi,
                        );
                        match result {
                            ProcessResult::Continue => {
                                ThreadedListBaseIterator::inc(&raw mut it);
                            }
                            ProcessResult::Remove => {
                                it = ThreadedListBase::remove_at(phis, it);
                            }
                            ProcessResult::Abort => return,
                            ProcessResult::TruncateBlock | ProcessResult::Revisit => {
                                unreachable!();
                            }
                        }
                    }
                }
                NodeMultiProcessor::post_process_basic_block(&raw mut (*this).node_processor, block);
            }
            reverse_iterator::<*mut *mut BasicBlock>::inc_2(&raw mut begin);
        }
        let process_constants = GraphBackwardProcessorProcessGraphClosure::<
            NodeMultiProcessor<FirstBackwardProcessor, SecondBackwardProcessor>,
        > {
            this_: this,
        };
        // LINT.IfChange(maglev_backward_constant_nodes)
        GraphBackwardProcessorProcessGraphClosure::call::<_, _, (), 0>(
            &raw const process_constants,
            Graph::heap_constants(graph),
        );
        GraphBackwardProcessorProcessGraphClosure::call::<_, _, (), 0>(
            &raw const process_constants,
            Graph::root(graph),
        );
        GraphBackwardProcessorProcessGraphClosure::call::<_, _, (), 0>(&raw const process_constants, Graph::smi(graph));
        GraphBackwardProcessorProcessGraphClosure::call::<_, _, (), 0>(
            &raw const process_constants,
            Graph::tagged_index(graph),
        );
        GraphBackwardProcessorProcessGraphClosure::call::<_, _, (), 0>(
            &raw const process_constants,
            Graph::int32(graph),
        );
        GraphBackwardProcessorProcessGraphClosure::call::<_, _, (), 0>(
            &raw const process_constants,
            Graph::uint32(graph),
        );
        GraphBackwardProcessorProcessGraphClosure::call::<_, _, (), 0>(
            &raw const process_constants,
            Graph::intptr(graph),
        );
        GraphBackwardProcessorProcessGraphClosure::call::<_, _, (), 0>(
            &raw const process_constants,
            Graph::float64(graph),
        );
        GraphBackwardProcessorProcessGraphClosure::call::<_, _, (), 0>(
            &raw const process_constants,
            Graph::holey_float64(graph),
        );
        GraphBackwardProcessorProcessGraphClosure::call::<_, _, (), 0>(
            &raw const process_constants,
            Graph::heap_number(graph),
        );
        GraphBackwardProcessorProcessGraphClosure::call::<_, _, (), 0>(
            &raw const process_constants,
            Graph::trusted_constants(graph),
        );
        // LINT.ThenChange(/src/maglev/maglev-graph-processor.h:maglev_constant_nodes)

        NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::post_process_graph_first_backward_processor(&raw mut (*this).node_processor, graph);
    }

    #[inline]
    pub unsafe fn process_node_base(this: *mut Self, node: *mut NodeBase) -> ProcessResult {
        match NodeBase::opcode(node) {
            Opcode::AssertInt32 => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<AssertInt32>(node),
            ),
            Opcode::AssertRangeInt32 => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<AssertRangeInt32>(node),
            ),
            Opcode::AssertRangeFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<AssertRangeFloat64>(node),
                )
            }
            Opcode::CheckDynamicValue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckDynamicValue>(node),
                )
            }
            Opcode::CheckInt32IsSmi => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckInt32IsSmi>(node),
            ),
            Opcode::CheckUint32IsSmi => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckUint32IsSmi>(node),
            ),
            Opcode::CheckIntPtrIsSmi => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckIntPtrIsSmi>(node),
            ),
            Opcode::CheckFloat64IsSmi => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckFloat64IsSmi>(node),
                )
            }
            Opcode::CheckHoleyFloat64IsSmi => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckHoleyFloat64IsSmi>(node),
                )
            }
            Opcode::CheckHeapObject => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckHeapObject>(node),
            ),
            Opcode::CheckInt32Condition => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckInt32Condition>(node),
                )
            }
            Opcode::CheckCacheIndicesNotCleared => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckCacheIndicesNotCleared>(node),
                )
            }
            Opcode::CheckJSDataViewBounds => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckJSDataViewBounds>(node),
                )
            }
            Opcode::CheckTypedArrayBounds => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckTypedArrayBounds>(node),
                )
            }
            Opcode::CheckTypedArrayValid => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckTypedArrayValid>(node),
                )
            }
            Opcode::CheckMaps => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckMaps>(node),
            ),
            Opcode::CheckHomomorphicMap => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckHomomorphicMap>(node),
                )
            }
            Opcode::CheckMapsWithMigrationAndDeopt => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckMapsWithMigrationAndDeopt>(node),
                )
            }
            Opcode::CheckMapsWithMigration => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckMapsWithMigration>(node),
                )
            }
            Opcode::CheckMapsWithAlreadyLoadedMap => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckMapsWithAlreadyLoadedMap>(node),
                )
            }
            Opcode::CheckDetectableCallable => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckDetectableCallable>(node),
                )
            }
            Opcode::CheckJSReceiverOrNullOrUndefined => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckJSReceiverOrNullOrUndefined>(node),
                )
            }
            Opcode::CheckNotHole => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckNotHole>(node),
            ),
            Opcode::CheckNotUndefined => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckNotUndefined>(node),
                )
            }
            Opcode::CheckHoleyFloat64NotHoleOrUndefined => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckHoleyFloat64NotHoleOrUndefined>(node),
                )
            }
            Opcode::CheckNumber => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckNumber>(node),
            ),
            Opcode::CheckSmi => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckSmi>(node),
            ),
            Opcode::CheckString => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckString>(node),
            ),
            Opcode::CheckStringOrStringWrapper => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckStringOrStringWrapper>(node),
                )
            }
            Opcode::CheckStringOrOddball => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckStringOrOddball>(node),
                )
            }
            Opcode::CheckSymbol => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckSymbol>(node),
            ),
            Opcode::CheckValue => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckValue>(node),
            ),
            Opcode::CheckValueEqualsInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckValueEqualsInt32>(node),
                )
            }
            Opcode::CheckFloat64SameValue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckFloat64SameValue>(node),
                )
            }
            Opcode::CheckValueEqualsString => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckValueEqualsString>(node),
                )
            }
            Opcode::CheckInstanceType => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckInstanceType>(node),
                )
            }
            Opcode::Dead => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Dead>(node),
            ),
            Opcode::DebugBreak => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<DebugBreak>(node),
            ),
            Opcode::Retain => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Retain>(node),
            ),
            Opcode::MajorGCForCompilerTesting => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<MajorGCForCompilerTesting>(node),
                )
            }
            Opcode::FunctionEntryStackCheck => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<FunctionEntryStackCheck>(node),
                )
            }
            Opcode::GeneratorStore => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GeneratorStore>(node),
            ),
            Opcode::StoreMap => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<StoreMap>(node),
            ),
            Opcode::StoreFixedArrayElementWithWriteBarrier => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreFixedArrayElementWithWriteBarrier>(node),
                )
            }
            Opcode::StoreFixedArrayElementNoWriteBarrier => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreFixedArrayElementNoWriteBarrier>(node),
                )
            }
            Opcode::StoreFixedDoubleArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreFixedDoubleArrayElement>(node),
                )
            }
            Opcode::StoreFixedDoubleArrayHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreFixedDoubleArrayHole>(node),
                )
            }
            Opcode::StoreFixedHoleyDoubleArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreFixedHoleyDoubleArrayElement>(node),
                )
            }
            Opcode::StoreInt32 => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<StoreInt32>(node),
            ),
            Opcode::StoreFloat64 => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<StoreFloat64>(node),
            ),
            Opcode::StoreIntTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreIntTypedArrayElement>(node),
                )
            }
            Opcode::StoreDoubleTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreDoubleTypedArrayElement>(node),
                )
            }
            Opcode::StoreIntConstantTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreIntConstantTypedArrayElement>(node),
                )
            }
            Opcode::StoreDoubleConstantTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreDoubleConstantTypedArrayElement>(node),
                )
            }
            Opcode::StoreInt32DataViewElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreInt32DataViewElement>(node),
                )
            }
            Opcode::StoreDoubleDataViewElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreDoubleDataViewElement>(node),
                )
            }
            Opcode::StoreTaggedFieldNoWriteBarrier => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreTaggedFieldNoWriteBarrier>(node),
                )
            }
            Opcode::StoreTaggedFieldWithWriteBarrier => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreTaggedFieldWithWriteBarrier>(node),
                )
            }
            Opcode::StoreSmiContextCell => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreSmiContextCell>(node),
                )
            }
            Opcode::StoreInt32ContextCell => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreInt32ContextCell>(node),
                )
            }
            Opcode::StoreFloat64ContextCell => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreFloat64ContextCell>(node),
                )
            }
            Opcode::StoreContextSlotWithWriteBarrier => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreContextSlotWithWriteBarrier>(node),
                )
            }
            Opcode::StoreTrustedPointerFieldWithWriteBarrier => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreTrustedPointerFieldWithWriteBarrier>(node),
                )
            }
            Opcode::HandleNoHeapWritesInterrupt => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<HandleNoHeapWritesInterrupt>(node),
                )
            }
            Opcode::ReduceInterruptBudgetForLoop => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ReduceInterruptBudgetForLoop>(node),
                )
            }
            Opcode::ReduceInterruptBudgetForReturn => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ReduceInterruptBudgetForReturn>(node),
                )
            }
            Opcode::ThrowReferenceErrorIfTdzHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ThrowReferenceErrorIfTdzHole>(node),
                )
            }
            Opcode::ThrowSuperNotCalledIfTdzHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ThrowSuperNotCalledIfTdzHole>(node),
                )
            }
            Opcode::ThrowSuperAlreadyCalledIfNotTdzHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ThrowSuperAlreadyCalledIfNotTdzHole>(node),
                )
            }
            Opcode::ThrowIfNotCallable => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ThrowIfNotCallable>(node),
                )
            }
            Opcode::ThrowIfNotSuperConstructor => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ThrowIfNotSuperConstructor>(node),
                )
            }
            Opcode::TransitionElementsKindOrCheckMap => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TransitionElementsKindOrCheckMap>(node),
                )
            }
            Opcode::SetContinuationPreservedEmbedderData => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<SetContinuationPreservedEmbedderData>(node),
                )
            }
            Opcode::FulfillPromise => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<FulfillPromise>(node),
            ),
            Opcode::CheckMaglevType => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckMaglevType>(node),
            ),
            Opcode::Trap => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Trap>(node),
            ),
            Opcode::ConstantGapMove => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<ConstantGapMove>(node),
            ),
            Opcode::GapMove => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GapMove>(node),
            ),
            Opcode::TransitionAndStoreArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TransitionAndStoreArrayElement>(node),
                )
            }
            Opcode::TurbofanStaticAssert => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TurbofanStaticAssert>(node),
                )
            }
            Opcode::AssertPeeled => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<AssertPeeled>(node),
            ),
            Opcode::AssertEscapeAnalysisElided => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<AssertEscapeAnalysisElided>(node),
                )
            }
            Opcode::AssumeMap => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<AssumeMap>(node),
            ),
            Opcode::AssumeType => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<AssumeType>(node),
            ),
            Opcode::Identity => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Identity>(node),
            ),
            Opcode::DeadValue => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<DeadValue>(node),
            ),
            Opcode::AllocationBlock => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<AllocationBlock>(node),
            ),
            Opcode::ArgumentsElements => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ArgumentsElements>(node),
                )
            }
            Opcode::ArgumentsLength => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<ArgumentsLength>(node),
            ),
            Opcode::RestLength => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<RestLength>(node),
            ),
            Opcode::Call => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Call>(node),
            ),
            Opcode::CallBuiltin => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CallBuiltin>(node),
            ),
            Opcode::CallForwardVarargs => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CallForwardVarargs>(node),
                )
            }
            Opcode::CallRuntime => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CallRuntime>(node),
            ),
            Opcode::CallWithArrayLike => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CallWithArrayLike>(node),
                )
            }
            Opcode::CallWithSpread => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CallWithSpread>(node),
            ),
            Opcode::CallKnownApiFunction => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CallKnownApiFunction>(node),
                )
            }
            Opcode::CallKnownBuiltin => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CallKnownBuiltin>(node),
            ),
            Opcode::CallKnownJSFunction => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CallKnownJSFunction>(node),
                )
            }
            Opcode::CallSelf => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CallSelf>(node),
            ),
            Opcode::Construct => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Construct>(node),
            ),
            Opcode::ConstructForwardVarargs => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ConstructForwardVarargs>(node),
                )
            }
            Opcode::CheckConstructResult => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckConstructResult>(node),
                )
            }
            Opcode::CheckDerivedConstructResult => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckDerivedConstructResult>(node),
                )
            }
            Opcode::ConstructWithSpread => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ConstructWithSpread>(node),
                )
            }
            Opcode::ConvertReceiver => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<ConvertReceiver>(node),
            ),
            Opcode::ConvertHoleToUndefined => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ConvertHoleToUndefined>(node),
                )
            }
            Opcode::CreateArrayLiteral => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CreateArrayLiteral>(node),
                )
            }
            Opcode::CreateShallowArrayLiteral => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CreateShallowArrayLiteral>(node),
                )
            }
            Opcode::CreateObjectLiteral => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CreateObjectLiteral>(node),
                )
            }
            Opcode::CreateShallowObjectLiteral => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CreateShallowObjectLiteral>(node),
                )
            }
            Opcode::CreateFunctionContext => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CreateFunctionContext>(node),
                )
            }
            Opcode::CreateClosure => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CreateClosure>(node),
            ),
            Opcode::FastCreateClosure => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<FastCreateClosure>(node),
                )
            }
            Opcode::CreateRegExpLiteral => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CreateRegExpLiteral>(node),
                )
            }
            Opcode::DeleteProperty => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<DeleteProperty>(node),
            ),
            Opcode::EnsureWritableFastElements => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<EnsureWritableFastElements>(node),
                )
            }
            Opcode::ExtendPropertiesBackingStore => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ExtendPropertiesBackingStore>(node),
                )
            }
            Opcode::InlinedAllocation => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<InlinedAllocation>(node),
                )
            }
            Opcode::ForInPrepare => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<ForInPrepare>(node),
            ),
            Opcode::ForInNext => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<ForInNext>(node),
            ),
            Opcode::GeneratorRestoreRegister => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GeneratorRestoreRegister>(node),
                )
            }
            Opcode::GetIterator => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GetIterator>(node),
            ),
            Opcode::GetSecondReturnedValue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GetSecondReturnedValue>(node),
                )
            }
            Opcode::GetTemplateObject => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GetTemplateObject>(node),
                )
            }
            Opcode::HasInPrototypeChain => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<HasInPrototypeChain>(node),
                )
            }
            Opcode::InitialValue => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<InitialValue>(node),
            ),
            Opcode::LoadTaggedField => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<LoadTaggedField>(node),
            ),
            Opcode::LoadContextSlotNoCells => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadContextSlotNoCells>(node),
                )
            }
            Opcode::LoadContextSlot => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<LoadContextSlot>(node),
            ),
            Opcode::LoadFloat64 => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<LoadFloat64>(node),
            ),
            Opcode::LoadInt32 => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<LoadInt32>(node),
            ),
            Opcode::LoadTaggedFieldByFieldIndex => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadTaggedFieldByFieldIndex>(node),
                )
            }
            Opcode::LoadFixedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadFixedArrayElement>(node),
                )
            }
            Opcode::LoadFixedDoubleArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadFixedDoubleArrayElement>(node),
                )
            }
            Opcode::LoadHoleyFixedDoubleArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadHoleyFixedDoubleArrayElement>(node),
                )
            }
            Opcode::LoadInt32DataViewElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadInt32DataViewElement>(node),
                )
            }
            Opcode::LoadUint32DataViewElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadUint32DataViewElement>(node),
                )
            }
            Opcode::LoadDoubleDataViewElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadDoubleDataViewElement>(node),
                )
            }
            Opcode::LoadTypedArrayLength => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadTypedArrayLength>(node),
                )
            }
            Opcode::LoadDataViewByteLength => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadDataViewByteLength>(node),
                )
            }
            Opcode::LoadDataViewDataPointer => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadDataViewDataPointer>(node),
                )
            }
            Opcode::LoadSignedIntTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadSignedIntTypedArrayElement>(node),
                )
            }
            Opcode::LoadUnsignedIntTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadUnsignedIntTypedArrayElement>(node),
                )
            }
            Opcode::LoadDoubleTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadDoubleTypedArrayElement>(node),
                )
            }
            Opcode::LoadSignedIntConstantTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadSignedIntConstantTypedArrayElement>(node),
                )
            }
            Opcode::LoadUnsignedIntConstantTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadUnsignedIntConstantTypedArrayElement>(node),
                )
            }
            Opcode::LoadDoubleConstantTypedArrayElement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadDoubleConstantTypedArrayElement>(node),
                )
            }
            Opcode::LoadEnumCacheLength => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadEnumCacheLength>(node),
                )
            }
            Opcode::LoadGlobal => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<LoadGlobal>(node),
            ),
            Opcode::LoadNamedGeneric => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<LoadNamedGeneric>(node),
            ),
            Opcode::LoadNamedFromSuperGeneric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadNamedFromSuperGeneric>(node),
                )
            }
            Opcode::LoadDictionaryField => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<LoadDictionaryField>(node),
                )
            }
            Opcode::MaybeGrowFastElements => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<MaybeGrowFastElements>(node),
                )
            }
            Opcode::MigrateMapIfNeeded => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<MigrateMapIfNeeded>(node),
                )
            }
            Opcode::SetNamedGeneric => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<SetNamedGeneric>(node),
            ),
            Opcode::DefineNamedOwnGeneric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<DefineNamedOwnGeneric>(node),
                )
            }
            Opcode::StoreInArrayLiteralGeneric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StoreInArrayLiteralGeneric>(node),
                )
            }
            Opcode::StoreGlobal => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<StoreGlobal>(node),
            ),
            Opcode::GetKeyedGeneric => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GetKeyedGeneric>(node),
            ),
            Opcode::SetKeyedGeneric => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<SetKeyedGeneric>(node),
            ),
            Opcode::DefineKeyedOwnGeneric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<DefineKeyedOwnGeneric>(node),
                )
            }
            Opcode::Phi => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Phi>(node),
            ),
            Opcode::RegisterInput => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<RegisterInput>(node),
            ),
            Opcode::CheckedInternalizedString => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedInternalizedString>(node),
                )
            }
            Opcode::TruncateCheckedNumberAsSafeIntToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TruncateCheckedNumberAsSafeIntToInt32>(node),
                )
            }
            Opcode::TruncateUnsafeNumberAsSafeIntToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TruncateUnsafeNumberAsSafeIntToInt32>(node),
                )
            }
            Opcode::TruncateFloat64AsSafeIntToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TruncateFloat64AsSafeIntToInt32>(node),
                )
            }
            Opcode::TruncateHoleyFloat64AsSafeIntToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TruncateHoleyFloat64AsSafeIntToInt32>(node),
                )
            }
            Opcode::TruncateCheckedNumberOrOddballToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TruncateCheckedNumberOrOddballToInt32>(node),
                )
            }
            Opcode::TruncateUnsafeNumberOrOddballToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TruncateUnsafeNumberOrOddballToInt32>(node),
                )
            }
            Opcode::TruncateFloat64ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TruncateFloat64ToInt32>(node),
                )
            }
            Opcode::TruncateHoleyFloat64ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TruncateHoleyFloat64ToInt32>(node),
                )
            }
            Opcode::TruncateUint32ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TruncateUint32ToInt32>(node),
                )
            }
            Opcode::Int32ToUint8Clamped => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Int32ToUint8Clamped>(node),
                )
            }
            Opcode::Uint32ToUint8Clamped => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Uint32ToUint8Clamped>(node),
                )
            }
            Opcode::Float64ToUint8Clamped => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Float64ToUint8Clamped>(node),
                )
            }
            Opcode::CheckedNumberOrOddballToUint8Clamped => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedNumberOrOddballToUint8Clamped>(node),
                )
            }
            Opcode::Int32CountLeadingZeros => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Int32CountLeadingZeros>(node),
                )
            }
            Opcode::TaggedCountLeadingZeros => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TaggedCountLeadingZeros>(node),
                )
            }
            Opcode::Float64CountLeadingZeros => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Float64CountLeadingZeros>(node),
                )
            }
            Opcode::IntPtrToBoolean => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<IntPtrToBoolean>(node),
            ),
            Opcode::CheckedNumberOrOddballToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedNumberOrOddballToFloat64>(node),
                )
            }
            Opcode::CheckedNumberOrOddballToHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedNumberOrOddballToHoleyFloat64>(node),
                )
            }
            Opcode::UnsafeNumberOrOddballToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnsafeNumberOrOddballToFloat64>(node),
                )
            }
            Opcode::UnsafeNumberOrOddballToHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnsafeNumberOrOddballToHoleyFloat64>(node),
                )
            }
            Opcode::UnsafeHoleyFloat64ToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnsafeHoleyFloat64ToFloat64>(node),
                )
            }
            Opcode::UnsafeFloat64ToHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnsafeFloat64ToHoleyFloat64>(node),
                )
            }
            Opcode::Float64ToSilencedFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Float64ToSilencedFloat64>(node),
                )
            }
            Opcode::HoleyFloat64IsUndefinedOrHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<HoleyFloat64IsUndefinedOrHole>(node),
                )
            }
            Opcode::LogicalNot => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<LogicalNot>(node),
            ),
            Opcode::SetPendingMessage => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<SetPendingMessage>(node),
                )
            }
            Opcode::StringAt => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<StringAt>(node),
            ),
            Opcode::StringEqual => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<StringEqual>(node),
            ),
            Opcode::StringLength => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<StringLength>(node),
            ),
            Opcode::StringConcat => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<StringConcat>(node),
            ),
            Opcode::StringIndexOf => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<StringIndexOf>(node),
            ),
            Opcode::StringLocaleCompareIntl => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<StringLocaleCompareIntl>(node),
                )
            }
            Opcode::ConsStringMap => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<ConsStringMap>(node),
            ),
            Opcode::UnwrapStringWrapper => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnwrapStringWrapper>(node),
                )
            }
            Opcode::ToBoolean => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<ToBoolean>(node),
            ),
            Opcode::ToBooleanLogicalNot => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ToBooleanLogicalNot>(node),
                )
            }
            Opcode::AllocateElementsArray => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<AllocateElementsArray>(node),
                )
            }
            Opcode::TaggedEqual => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<TaggedEqual>(node),
            ),
            Opcode::TaggedNotEqual => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<TaggedNotEqual>(node),
            ),
            Opcode::TestInstanceOf => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<TestInstanceOf>(node),
            ),
            Opcode::TestUndetectable => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<TestUndetectable>(node),
            ),
            Opcode::TestTypeOf => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<TestTypeOf>(node),
            ),
            Opcode::ToName => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<ToName>(node),
            ),
            Opcode::ToNumberOrNumeric => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ToNumberOrNumeric>(node),
                )
            }
            Opcode::ToObject => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<ToObject>(node),
            ),
            Opcode::ToString => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<ToString>(node),
            ),
            Opcode::TransitionElementsKind => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TransitionElementsKind>(node),
                )
            }
            Opcode::Int32ToString => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32ToString>(node),
            ),
            Opcode::Float64ToString => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64ToString>(node),
            ),
            Opcode::SmiToString => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<SmiToString>(node),
            ),
            Opcode::NumberToString => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<NumberToString>(node),
            ),
            Opcode::UpdateJSArrayLength => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UpdateJSArrayLength>(node),
                )
            }
            Opcode::VirtualObject => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<VirtualObject>(node),
            ),
            Opcode::GetContinuationPreservedEmbedderData => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GetContinuationPreservedEmbedderData>(node),
                )
            }
            Opcode::ReturnedValue => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<ReturnedValue>(node),
            ),
            Opcode::StringSlice => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<StringSlice>(node),
            ),
            Opcode::StringSubstring => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<StringSubstring>(node),
            ),
            Opcode::HeapConstant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<HeapConstant>(node),
            ),
            Opcode::Float64Constant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64Constant>(node),
            ),
            Opcode::HoleyFloat64Constant => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<HoleyFloat64Constant>(node),
                )
            }
            Opcode::Int32Constant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32Constant>(node),
            ),
            Opcode::Uint32Constant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Uint32Constant>(node),
            ),
            Opcode::IntPtrConstant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<IntPtrConstant>(node),
            ),
            Opcode::RootConstant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<RootConstant>(node),
            ),
            Opcode::SmiConstant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<SmiConstant>(node),
            ),
            Opcode::TaggedIndexConstant => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<TaggedIndexConstant>(node),
                )
            }
            Opcode::TrustedConstant => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<TrustedConstant>(node),
            ),
            Opcode::ChangeInt32ToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ChangeInt32ToFloat64>(node),
                )
            }
            Opcode::ChangeInt32ToHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ChangeInt32ToHoleyFloat64>(node),
                )
            }
            Opcode::ChangeIntPtrToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ChangeIntPtrToFloat64>(node),
                )
            }
            Opcode::ChangeUint32ToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ChangeUint32ToFloat64>(node),
                )
            }
            Opcode::ChangeUint32ToHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ChangeUint32ToHoleyFloat64>(node),
                )
            }
            Opcode::ChangeFloat64ToHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ChangeFloat64ToHoleyFloat64>(node),
                )
            }
            Opcode::CheckedFloat64ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedFloat64ToInt32>(node),
                )
            }
            Opcode::CheckedFloat64ToUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedFloat64ToUint32>(node),
                )
            }
            Opcode::CheckedFloat64ToSmiSizedInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedFloat64ToSmiSizedInt32>(node),
                )
            }
            Opcode::CheckedHoleyFloat64ToSmiSizedInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedHoleyFloat64ToSmiSizedInt32>(node),
                )
            }
            Opcode::CheckedHoleyFloat64ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedHoleyFloat64ToInt32>(node),
                )
            }
            Opcode::CheckedHoleyFloat64ToUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedHoleyFloat64ToUint32>(node),
                )
            }
            Opcode::CheckedHoleyFloat64ToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedHoleyFloat64ToFloat64>(node),
                )
            }
            Opcode::CheckedInt32ToUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedInt32ToUint32>(node),
                )
            }
            Opcode::CheckedIntPtrToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedIntPtrToInt32>(node),
                )
            }
            Opcode::CheckedIntPtrToUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedIntPtrToUint32>(node),
                )
            }
            Opcode::CheckedObjectToIndex => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedObjectToIndex>(node),
                )
            }
            Opcode::CheckedNumberToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedNumberToInt32>(node),
                )
            }
            Opcode::CheckedNumberToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedNumberToFloat64>(node),
                )
            }
            Opcode::CheckedSmiSizedInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedSmiSizedInt32>(node),
                )
            }
            Opcode::CheckedSmiTagFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedSmiTagFloat64>(node),
                )
            }
            Opcode::CheckedSmiTagHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedSmiTagHoleyFloat64>(node),
                )
            }
            Opcode::CheckedSmiTagInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedSmiTagInt32>(node),
                )
            }
            Opcode::CheckedSmiTagIntPtr => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedSmiTagIntPtr>(node),
                )
            }
            Opcode::CheckedSmiTagUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedSmiTagUint32>(node),
                )
            }
            Opcode::CheckedSmiUntag => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckedSmiUntag>(node),
            ),
            Opcode::CheckedUint32ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedUint32ToInt32>(node),
                )
            }
            Opcode::Float64ToTagged => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64ToTagged>(node),
            ),
            Opcode::HoleyFloat64ToTagged => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<HoleyFloat64ToTagged>(node),
                )
            }
            Opcode::Int32ToNumber => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32ToNumber>(node),
            ),
            Opcode::IntPtrToNumber => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<IntPtrToNumber>(node),
            ),
            Opcode::Uint32ToNumber => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Uint32ToNumber>(node),
            ),
            Opcode::UnsafeFloat64ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnsafeFloat64ToInt32>(node),
                )
            }
            Opcode::UnsafeHoleyFloat64ToInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnsafeHoleyFloat64ToInt32>(node),
                )
            }
            Opcode::UnsafeInt32ToUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnsafeInt32ToUint32>(node),
                )
            }
            Opcode::UnsafeNumberToFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnsafeNumberToFloat64>(node),
                )
            }
            Opcode::UnsafeSmiTagInt32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnsafeSmiTagInt32>(node),
                )
            }
            Opcode::UnsafeSmiTagFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnsafeSmiTagFloat64>(node),
                )
            }
            Opcode::UnsafeSmiTagHoleyFloat64 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnsafeSmiTagHoleyFloat64>(node),
                )
            }
            Opcode::UnsafeSmiTagIntPtr => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnsafeSmiTagIntPtr>(node),
                )
            }
            Opcode::UnsafeSmiTagUint32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<UnsafeSmiTagUint32>(node),
                )
            }
            Opcode::UnsafeSmiUntag => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<UnsafeSmiUntag>(node),
            ),
            Opcode::Int32BitwiseAnd => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32BitwiseAnd>(node),
            ),
            Opcode::Int32BitwiseOr => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32BitwiseOr>(node),
            ),
            Opcode::Int32BitwiseXor => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32BitwiseXor>(node),
            ),
            Opcode::Int32ShiftLeft => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32ShiftLeft>(node),
            ),
            Opcode::Int32ShiftRight => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32ShiftRight>(node),
            ),
            Opcode::Int32ShiftRightLogical => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Int32ShiftRightLogical>(node),
                )
            }
            Opcode::Int32AbsWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Int32AbsWithOverflow>(node),
                )
            }
            Opcode::Int32Add => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32Add>(node),
            ),
            Opcode::Int32Subtract => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32Subtract>(node),
            ),
            Opcode::Int32Multiply => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32Multiply>(node),
            ),
            Opcode::Int32MultiplyOverflownBits => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Int32MultiplyOverflownBits>(node),
                )
            }
            Opcode::Int32Divide => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32Divide>(node),
            ),
            Opcode::Int32Increment => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32Increment>(node),
            ),
            Opcode::Int32Decrement => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32Decrement>(node),
            ),
            Opcode::Int32AddWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Int32AddWithOverflow>(node),
                )
            }
            Opcode::Int32SubtractWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Int32SubtractWithOverflow>(node),
                )
            }
            Opcode::Int32MultiplyWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Int32MultiplyWithOverflow>(node),
                )
            }
            Opcode::Int32DivideWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Int32DivideWithOverflow>(node),
                )
            }
            Opcode::Int32ModulusWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Int32ModulusWithOverflow>(node),
                )
            }
            Opcode::Int32BitwiseNot => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32BitwiseNot>(node),
            ),
            Opcode::Int32NegateWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Int32NegateWithOverflow>(node),
                )
            }
            Opcode::Int32IncrementWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Int32IncrementWithOverflow>(node),
                )
            }
            Opcode::Int32DecrementWithOverflow => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Int32DecrementWithOverflow>(node),
                )
            }
            Opcode::Int32Compare => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32Compare>(node),
            ),
            Opcode::Int32ToBoolean => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Int32ToBoolean>(node),
            ),
            Opcode::Float64Abs => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64Abs>(node),
            ),
            Opcode::Float64Add => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64Add>(node),
            ),
            Opcode::Float64SpeculateSafeAdd => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Float64SpeculateSafeAdd>(node),
                )
            }
            Opcode::Float64Subtract => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64Subtract>(node),
            ),
            Opcode::Float64Multiply => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64Multiply>(node),
            ),
            Opcode::Float64Divide => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64Divide>(node),
            ),
            Opcode::Float64Exponentiate => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Float64Exponentiate>(node),
                )
            }
            Opcode::Float64Modulus => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64Modulus>(node),
            ),
            Opcode::Float64Negate => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64Negate>(node),
            ),
            Opcode::Float64Max => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64Max>(node),
            ),
            Opcode::Float64Min => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64Min>(node),
            ),
            Opcode::Float64RoundToFloat32 => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Float64RoundToFloat32>(node),
                )
            }
            Opcode::Float64Round => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64Round>(node),
            ),
            Opcode::Float64Compare => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64Compare>(node),
            ),
            Opcode::Float64SameValue => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64SameValue>(node),
            ),
            Opcode::Float64ToBoolean => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64ToBoolean>(node),
            ),
            Opcode::Float64Ieee754Unary => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Float64Ieee754Unary>(node),
                )
            }
            Opcode::Float64Ieee754Binary => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<Float64Ieee754Binary>(node),
                )
            }
            Opcode::Float64Sqrt => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Float64Sqrt>(node),
            ),
            Opcode::CheckedSmiIncrement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedSmiIncrement>(node),
                )
            }
            Opcode::CheckedSmiDecrement => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CheckedSmiDecrement>(node),
                )
            }
            Opcode::GenericAdd => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GenericAdd>(node),
            ),
            Opcode::GenericSubtract => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GenericSubtract>(node),
            ),
            Opcode::GenericMultiply => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GenericMultiply>(node),
            ),
            Opcode::GenericDivide => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GenericDivide>(node),
            ),
            Opcode::GenericModulus => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GenericModulus>(node),
            ),
            Opcode::GenericExponentiate => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GenericExponentiate>(node),
                )
            }
            Opcode::GenericBitwiseAnd => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GenericBitwiseAnd>(node),
                )
            }
            Opcode::GenericBitwiseOr => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GenericBitwiseOr>(node),
            ),
            Opcode::GenericBitwiseXor => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GenericBitwiseXor>(node),
                )
            }
            Opcode::GenericShiftLeft => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GenericShiftLeft>(node),
            ),
            Opcode::GenericShiftRight => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GenericShiftRight>(node),
                )
            }
            Opcode::GenericShiftRightLogical => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GenericShiftRightLogical>(node),
                )
            }
            Opcode::GenericBitwiseNot => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GenericBitwiseNot>(node),
                )
            }
            Opcode::GenericNegate => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GenericNegate>(node),
            ),
            Opcode::GenericIncrement => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GenericIncrement>(node),
            ),
            Opcode::GenericDecrement => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GenericDecrement>(node),
            ),
            Opcode::GenericEqual => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GenericEqual>(node),
            ),
            Opcode::GenericStrictEqual => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GenericStrictEqual>(node),
                )
            }
            Opcode::GenericLessThan => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<GenericLessThan>(node),
            ),
            Opcode::GenericLessThanOrEqual => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GenericLessThanOrEqual>(node),
                )
            }
            Opcode::GenericGreaterThan => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GenericGreaterThan>(node),
                )
            }
            Opcode::GenericGreaterThanOrEqual => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<GenericGreaterThanOrEqual>(node),
                )
            }
            Opcode::BigIntBinaryOperation => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BigIntBinaryOperation>(node),
                )
            }
            Opcode::BigIntCompare => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<BigIntCompare>(node),
            ),
            Opcode::BigIntNegate => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<BigIntNegate>(node),
            ),
            Opcode::BuiltinStringFromCharCode => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BuiltinStringFromCharCode>(node),
                )
            }
            Opcode::BuiltinStringPrototypeCharCodeOrCodePointAt => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BuiltinStringPrototypeCharCodeOrCodePointAt>(node),
                )
            }
            Opcode::CreateFastArrayElements => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<CreateFastArrayElements>(node),
                )
            }
            Opcode::NewConsString => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<NewConsString>(node),
            ),
            Opcode::MapPrototypeGet => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<MapPrototypeGet>(node),
            ),
            Opcode::MapPrototypeGetInt32Key => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<MapPrototypeGetInt32Key>(node),
                )
            }
            Opcode::SetPrototypeHas => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<SetPrototypeHas>(node),
            ),
            Opcode::WeakMapPrototypeGet => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<WeakMapPrototypeGet>(node),
                )
            }
            Opcode::ObjectIsArray => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<ObjectIsArray>(node),
            ),
            Opcode::ProcessWasmArgument => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<ProcessWasmArgument>(node),
                )
            }
            Opcode::Abort => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Abort>(node),
            ),
            Opcode::Return => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Return>(node),
            ),
            Opcode::Deopt => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Deopt>(node),
            ),
            Opcode::Throw => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Throw>(node),
            ),
            Opcode::Switch => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Switch>(node),
            ),
            Opcode::BranchIfSmi => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<BranchIfSmi>(node),
            ),
            Opcode::BranchIfRootConstant => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfRootConstant>(node),
                )
            }
            Opcode::BranchIfToBooleanTrue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfToBooleanTrue>(node),
                )
            }
            Opcode::BranchIfInt32ToBooleanTrue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfInt32ToBooleanTrue>(node),
                )
            }
            Opcode::BranchIfInt32BitwiseAndNonZero => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfInt32BitwiseAndNonZero>(node),
                )
            }
            Opcode::BranchIfIntPtrToBooleanTrue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfIntPtrToBooleanTrue>(node),
                )
            }
            Opcode::BranchIfFloat64ToBooleanTrue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfFloat64ToBooleanTrue>(node),
                )
            }
            Opcode::BranchIfHoleyFloat64ToBooleanTrue => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfHoleyFloat64ToBooleanTrue>(node),
                )
            }
            Opcode::BranchIfFloat64IsHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfFloat64IsHole>(node),
                )
            }
            Opcode::BranchIfFloat64IsUndefinedOrHole => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfFloat64IsUndefinedOrHole>(node),
                )
            }
            Opcode::BranchIfReferenceEqual => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfReferenceEqual>(node),
                )
            }
            Opcode::BranchIfInt32Compare => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfInt32Compare>(node),
                )
            }
            Opcode::BranchIfUint32Compare => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfUint32Compare>(node),
                )
            }
            Opcode::BranchIfFloat64Compare => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfFloat64Compare>(node),
                )
            }
            Opcode::BranchIfUndefinedOrNull => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfUndefinedOrNull>(node),
                )
            }
            Opcode::BranchIfUndetectable => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfUndetectable>(node),
                )
            }
            Opcode::BranchIfJSReceiver => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfJSReceiver>(node),
                )
            }
            Opcode::BranchIfTypedArrayBounds => {
                NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                    &raw mut (*this).node_processor,
                    NodeBase::cast_mut::<BranchIfTypedArrayBounds>(node),
                )
            }
            Opcode::Jump => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<Jump>(node),
            ),
            Opcode::CheckpointedJump => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<CheckpointedJump>(node),
            ),
            Opcode::JumpLoop => NodeMultiProcessor::<FirstBackwardProcessor, SecondBackwardProcessor>::process(
                &raw mut (*this).node_processor,
                NodeBase::cast_mut::<JumpLoop>(node),
            ),
        }
    }
}

impl NodeMultiProcessor0 {
    #[inline(always)]
    pub unsafe fn process_node_base(this: *mut Self, node: *mut NodeBase) -> ProcessResult { ProcessResult::Continue }
}

impl NodeMultiProcessor<FirstBackwardProcessor, SecondBackwardProcessor> {
    #[inline]
    pub unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph) {
        FirstBackwardProcessor::pre_process_graph(&raw mut (*this).processor, graph);
        NodeMultiProcessor1::pre_process_graph(this as *mut NodeMultiProcessor1<SecondBackwardProcessor>, graph);
    }

    #[inline]
    pub unsafe fn post_process_graph_first_backward_processor(this: *mut Self, graph: *mut Graph) {
        // Post process in reverse order because that kind of makes sense.
        NodeMultiProcessor1::post_process_graph(this as *mut NodeMultiProcessor1<SecondBackwardProcessor>, graph);
        FirstBackwardProcessor::post_process_graph(&raw mut (*this).processor, graph);
    }
}
