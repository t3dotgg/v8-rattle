// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-processor.h

use crate::lib::iterator::ne;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::unreachable;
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
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, NodeBase,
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
use rt::{Place as _, Ptr, Text as _};

impl GraphBackwardProcessor<NodeMultiProcessor<FirstBackwardProcessor, SecondBackwardProcessor>> {
    #[inline]
    pub unsafe fn new(args: FirstBackwardProcessor, args_2: SecondBackwardProcessor) -> Self {
        Self { node_processor: NodeMultiProcessor::new(args, args_2) }
    }

    #[inline]
    pub unsafe fn process_graph(&self, graph: Ptr<Graph>) {
        let local_heap = get_local_heap_for_safepoint_polling(graph);
        self.node_processor.pre_process_graph_first_backward_processor(graph);
        let range = reversed(graph.blocks());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            'next: {
                let block = *begin.deref();
                if block.is_dead() {
                    break 'next;
                }
                local_heap.safepoint();
                let preprocess_result = self.node_processor.pre_process_basic_block(block);
                match preprocess_result {
                    BlockProcessResult::Continue => {}
                    BlockProcessResult::Skip => break 'next,
                    BlockProcessResult::RevisitLoop => {
                        unreachable!();
                    }
                }
                let control_result = self.process_node_base(block.control_node().cast());
                match control_result {
                    ProcessResult::Continue => {}
                    ProcessResult::Abort => return,
                    ProcessResult::Revisit | ProcessResult::Remove | ProcessResult::TruncateBlock => {
                        unreachable!();
                    }
                }
                let range_2 = reversed(block.nodes());
                let begin_2 = range_2.begin_2();
                let end_2 = range_2.end_2();
                while ne(begin_2, end_2) {
                    'next2: {
                        let node = *begin_2.deref();
                        if node.is_null() {
                            break 'next2;
                        }
                        local_heap.safepoint();
                        let result = self.process_node_base(node.cast());
                        match result {
                            ProcessResult::Continue => {}
                            ProcessResult::Abort => return,
                            ProcessResult::Revisit | ProcessResult::Remove | ProcessResult::TruncateBlock => {
                                unreachable!();
                            }
                        }
                    }
                    begin_2.inc();
                }
                if block.has_phi() {
                    let phis = block.phis();
                    let mut it = phis.begin_mut();
                    while !{
                        let a = phis.end_mut();
                        it.eq(a)
                    } {
                        let phi = *it.deref();
                        let result = self.node_processor.process(phi);
                        match result {
                            ProcessResult::Continue => {
                                it.inc();
                            }
                            ProcessResult::Remove => {
                                it = phis.remove_at(it);
                            }
                            ProcessResult::Abort => return,
                            ProcessResult::TruncateBlock | ProcessResult::Revisit => {
                                unreachable!();
                            }
                        }
                    }
                }
                self.node_processor.post_process_basic_block(block);
            }
            begin.inc();
        }
        let process_constants = GraphBackwardProcessorProcessGraphClosure::<
            NodeMultiProcessor<FirstBackwardProcessor, SecondBackwardProcessor>,
        > {
            this_: self.p(),
        };
        // LINT.IfChange(maglev_backward_constant_nodes)
        process_constants.call(graph.heap_constants());
        process_constants.call(graph.root());
        process_constants.call(graph.smi());
        process_constants.call(graph.tagged_index());
        process_constants.call(graph.int32());
        process_constants.call(graph.uint32());
        process_constants.call(graph.intptr());
        process_constants.call(graph.float64());
        process_constants.call(graph.holey_float64());
        process_constants.call(graph.heap_number());
        process_constants.call(graph.trusted_constants());
        // LINT.ThenChange(/src/maglev/maglev-graph-processor.h:maglev_constant_nodes)

        self.node_processor.post_process_graph_first_backward_processor(graph);
    }

    #[inline]
    pub unsafe fn process_node_base(&self, node: Ptr<NodeBase>) -> ProcessResult {
        match node.opcode() {
            Opcode::AssertInt32 => self.node_processor.process((*node).cast_mut::<AssertInt32>()),
            Opcode::AssertRangeInt32 => self.node_processor.process((*node).cast_mut::<AssertRangeInt32>()),
            Opcode::AssertRangeFloat64 => self.node_processor.process((*node).cast_mut::<AssertRangeFloat64>()),
            Opcode::CheckDynamicValue => self.node_processor.process((*node).cast_mut::<CheckDynamicValue>()),
            Opcode::CheckInt32IsSmi => self.node_processor.process((*node).cast_mut::<CheckInt32IsSmi>()),
            Opcode::CheckUint32IsSmi => self.node_processor.process((*node).cast_mut::<CheckUint32IsSmi>()),
            Opcode::CheckIntPtrIsSmi => self.node_processor.process((*node).cast_mut::<CheckIntPtrIsSmi>()),
            Opcode::CheckFloat64IsSmi => self.node_processor.process((*node).cast_mut::<CheckFloat64IsSmi>()),
            Opcode::CheckHoleyFloat64IsSmi => self.node_processor.process((*node).cast_mut::<CheckHoleyFloat64IsSmi>()),
            Opcode::CheckHeapObject => self.node_processor.process((*node).cast_mut::<CheckHeapObject>()),
            Opcode::CheckInt32Condition => self.node_processor.process((*node).cast_mut::<CheckInt32Condition>()),
            Opcode::CheckCacheIndicesNotCleared => {
                self.node_processor.process((*node).cast_mut::<CheckCacheIndicesNotCleared>())
            }
            Opcode::CheckJSDataViewBounds => self.node_processor.process((*node).cast_mut::<CheckJSDataViewBounds>()),
            Opcode::CheckTypedArrayBounds => self.node_processor.process((*node).cast_mut::<CheckTypedArrayBounds>()),
            Opcode::CheckTypedArrayValid => self.node_processor.process((*node).cast_mut::<CheckTypedArrayValid>()),
            Opcode::CheckMaps => self.node_processor.process((*node).cast_mut::<CheckMaps>()),
            Opcode::CheckHomomorphicMap => self.node_processor.process((*node).cast_mut::<CheckHomomorphicMap>()),
            Opcode::CheckMapsWithMigrationAndDeopt => {
                self.node_processor.process((*node).cast_mut::<CheckMapsWithMigrationAndDeopt>())
            }
            Opcode::CheckMapsWithMigration => self.node_processor.process((*node).cast_mut::<CheckMapsWithMigration>()),
            Opcode::CheckMapsWithAlreadyLoadedMap => {
                self.node_processor.process((*node).cast_mut::<CheckMapsWithAlreadyLoadedMap>())
            }
            Opcode::CheckDetectableCallable => {
                self.node_processor.process((*node).cast_mut::<CheckDetectableCallable>())
            }
            Opcode::CheckJSReceiverOrNullOrUndefined => {
                self.node_processor.process((*node).cast_mut::<CheckJSReceiverOrNullOrUndefined>())
            }
            Opcode::CheckNotHole => self.node_processor.process((*node).cast_mut::<CheckNotHole>()),
            Opcode::CheckNotUndefined => self.node_processor.process((*node).cast_mut::<CheckNotUndefined>()),
            Opcode::CheckHoleyFloat64NotHoleOrUndefined => {
                self.node_processor.process((*node).cast_mut::<CheckHoleyFloat64NotHoleOrUndefined>())
            }
            Opcode::CheckNumber => self.node_processor.process((*node).cast_mut::<CheckNumber>()),
            Opcode::CheckSmi => self.node_processor.process((*node).cast_mut::<CheckSmi>()),
            Opcode::CheckString => self.node_processor.process((*node).cast_mut::<CheckString>()),
            Opcode::CheckStringOrStringWrapper => {
                self.node_processor.process((*node).cast_mut::<CheckStringOrStringWrapper>())
            }
            Opcode::CheckStringOrOddball => self.node_processor.process((*node).cast_mut::<CheckStringOrOddball>()),
            Opcode::CheckSymbol => self.node_processor.process((*node).cast_mut::<CheckSymbol>()),
            Opcode::CheckValue => self.node_processor.process((*node).cast_mut::<CheckValue>()),
            Opcode::CheckValueEqualsInt32 => self.node_processor.process((*node).cast_mut::<CheckValueEqualsInt32>()),
            Opcode::CheckFloat64SameValue => self.node_processor.process((*node).cast_mut::<CheckFloat64SameValue>()),
            Opcode::CheckValueEqualsString => self.node_processor.process((*node).cast_mut::<CheckValueEqualsString>()),
            Opcode::CheckInstanceType => self.node_processor.process((*node).cast_mut::<CheckInstanceType>()),
            Opcode::Dead => self.node_processor.process((*node).cast_mut::<Dead>()),
            Opcode::DebugBreak => self.node_processor.process((*node).cast_mut::<DebugBreak>()),
            Opcode::Retain => self.node_processor.process((*node).cast_mut::<Retain>()),
            Opcode::MajorGCForCompilerTesting => {
                self.node_processor.process((*node).cast_mut::<MajorGCForCompilerTesting>())
            }
            Opcode::FunctionEntryStackCheck => {
                self.node_processor.process((*node).cast_mut::<FunctionEntryStackCheck>())
            }
            Opcode::GeneratorStore => self.node_processor.process((*node).cast_mut::<GeneratorStore>()),
            Opcode::StoreMap => self.node_processor.process((*node).cast_mut::<StoreMap>()),
            Opcode::StoreFixedArrayElementWithWriteBarrier => {
                self.node_processor.process((*node).cast_mut::<StoreFixedArrayElementWithWriteBarrier>())
            }
            Opcode::StoreFixedArrayElementNoWriteBarrier => {
                self.node_processor.process((*node).cast_mut::<StoreFixedArrayElementNoWriteBarrier>())
            }
            Opcode::StoreFixedDoubleArrayElement => {
                self.node_processor.process((*node).cast_mut::<StoreFixedDoubleArrayElement>())
            }
            Opcode::StoreFixedDoubleArrayHole => {
                self.node_processor.process((*node).cast_mut::<StoreFixedDoubleArrayHole>())
            }
            Opcode::StoreFixedHoleyDoubleArrayElement => {
                self.node_processor.process((*node).cast_mut::<StoreFixedHoleyDoubleArrayElement>())
            }
            Opcode::StoreInt32 => self.node_processor.process((*node).cast_mut::<StoreInt32>()),
            Opcode::StoreFloat64 => self.node_processor.process((*node).cast_mut::<StoreFloat64>()),
            Opcode::StoreIntTypedArrayElement => {
                self.node_processor.process((*node).cast_mut::<StoreIntTypedArrayElement>())
            }
            Opcode::StoreDoubleTypedArrayElement => {
                self.node_processor.process((*node).cast_mut::<StoreDoubleTypedArrayElement>())
            }
            Opcode::StoreIntConstantTypedArrayElement => {
                self.node_processor.process((*node).cast_mut::<StoreIntConstantTypedArrayElement>())
            }
            Opcode::StoreDoubleConstantTypedArrayElement => {
                self.node_processor.process((*node).cast_mut::<StoreDoubleConstantTypedArrayElement>())
            }
            Opcode::StoreInt32DataViewElement => {
                self.node_processor.process((*node).cast_mut::<StoreInt32DataViewElement>())
            }
            Opcode::StoreDoubleDataViewElement => {
                self.node_processor.process((*node).cast_mut::<StoreDoubleDataViewElement>())
            }
            Opcode::StoreTaggedFieldNoWriteBarrier => {
                self.node_processor.process((*node).cast_mut::<StoreTaggedFieldNoWriteBarrier>())
            }
            Opcode::StoreTaggedFieldWithWriteBarrier => {
                self.node_processor.process((*node).cast_mut::<StoreTaggedFieldWithWriteBarrier>())
            }
            Opcode::StoreSmiContextCell => self.node_processor.process((*node).cast_mut::<StoreSmiContextCell>()),
            Opcode::StoreInt32ContextCell => self.node_processor.process((*node).cast_mut::<StoreInt32ContextCell>()),
            Opcode::StoreFloat64ContextCell => {
                self.node_processor.process((*node).cast_mut::<StoreFloat64ContextCell>())
            }
            Opcode::StoreContextSlotWithWriteBarrier => {
                self.node_processor.process((*node).cast_mut::<StoreContextSlotWithWriteBarrier>())
            }
            Opcode::StoreTrustedPointerFieldWithWriteBarrier => {
                self.node_processor.process((*node).cast_mut::<StoreTrustedPointerFieldWithWriteBarrier>())
            }
            Opcode::HandleNoHeapWritesInterrupt => {
                self.node_processor.process((*node).cast_mut::<HandleNoHeapWritesInterrupt>())
            }
            Opcode::ReduceInterruptBudgetForLoop => {
                self.node_processor.process((*node).cast_mut::<ReduceInterruptBudgetForLoop>())
            }
            Opcode::ReduceInterruptBudgetForReturn => {
                self.node_processor.process((*node).cast_mut::<ReduceInterruptBudgetForReturn>())
            }
            Opcode::ThrowReferenceErrorIfTdzHole => {
                self.node_processor.process((*node).cast_mut::<ThrowReferenceErrorIfTdzHole>())
            }
            Opcode::ThrowSuperNotCalledIfTdzHole => {
                self.node_processor.process((*node).cast_mut::<ThrowSuperNotCalledIfTdzHole>())
            }
            Opcode::ThrowSuperAlreadyCalledIfNotTdzHole => {
                self.node_processor.process((*node).cast_mut::<ThrowSuperAlreadyCalledIfNotTdzHole>())
            }
            Opcode::ThrowIfNotCallable => self.node_processor.process((*node).cast_mut::<ThrowIfNotCallable>()),
            Opcode::ThrowIfNotSuperConstructor => {
                self.node_processor.process((*node).cast_mut::<ThrowIfNotSuperConstructor>())
            }
            Opcode::TransitionElementsKindOrCheckMap => {
                self.node_processor.process((*node).cast_mut::<TransitionElementsKindOrCheckMap>())
            }
            Opcode::SetContinuationPreservedEmbedderData => {
                self.node_processor.process((*node).cast_mut::<SetContinuationPreservedEmbedderData>())
            }
            Opcode::FulfillPromise => self.node_processor.process((*node).cast_mut::<FulfillPromise>()),
            Opcode::CheckMaglevType => self.node_processor.process((*node).cast_mut::<CheckMaglevType>()),
            Opcode::Trap => self.node_processor.process((*node).cast_mut::<Trap>()),
            Opcode::ConstantGapMove => self.node_processor.process((*node).cast_mut::<ConstantGapMove>()),
            Opcode::GapMove => self.node_processor.process((*node).cast_mut::<GapMove>()),
            Opcode::TransitionAndStoreArrayElement => {
                self.node_processor.process((*node).cast_mut::<TransitionAndStoreArrayElement>())
            }
            Opcode::TurbofanStaticAssert => self.node_processor.process((*node).cast_mut::<TurbofanStaticAssert>()),
            Opcode::AssertPeeled => self.node_processor.process((*node).cast_mut::<AssertPeeled>()),
            Opcode::AssertEscapeAnalysisElided => {
                self.node_processor.process((*node).cast_mut::<AssertEscapeAnalysisElided>())
            }
            Opcode::AssumeMap => self.node_processor.process((*node).cast_mut::<AssumeMap>()),
            Opcode::AssumeType => self.node_processor.process((*node).cast_mut::<AssumeType>()),
            Opcode::Identity => self.node_processor.process((*node).cast_mut::<Identity>()),
            Opcode::DeadValue => self.node_processor.process((*node).cast_mut::<DeadValue>()),
            Opcode::AllocationBlock => self.node_processor.process((*node).cast_mut::<AllocationBlock>()),
            Opcode::ArgumentsElements => self.node_processor.process((*node).cast_mut::<ArgumentsElements>()),
            Opcode::ArgumentsLength => self.node_processor.process((*node).cast_mut::<ArgumentsLength>()),
            Opcode::RestLength => self.node_processor.process((*node).cast_mut::<RestLength>()),
            Opcode::Call => self.node_processor.process((*node).cast_mut::<Call>()),
            Opcode::CallBuiltin => self.node_processor.process((*node).cast_mut::<CallBuiltin>()),
            Opcode::CallForwardVarargs => self.node_processor.process((*node).cast_mut::<CallForwardVarargs>()),
            Opcode::CallRuntime => self.node_processor.process((*node).cast_mut::<CallRuntime>()),
            Opcode::CallWithArrayLike => self.node_processor.process((*node).cast_mut::<CallWithArrayLike>()),
            Opcode::CallWithSpread => self.node_processor.process((*node).cast_mut::<CallWithSpread>()),
            Opcode::CallKnownApiFunction => self.node_processor.process((*node).cast_mut::<CallKnownApiFunction>()),
            Opcode::CallKnownBuiltin => self.node_processor.process((*node).cast_mut::<CallKnownBuiltin>()),
            Opcode::CallKnownJSFunction => self.node_processor.process((*node).cast_mut::<CallKnownJSFunction>()),
            Opcode::CallSelf => self.node_processor.process((*node).cast_mut::<CallSelf>()),
            Opcode::Construct => self.node_processor.process((*node).cast_mut::<Construct>()),
            Opcode::ConstructForwardVarargs => {
                self.node_processor.process((*node).cast_mut::<ConstructForwardVarargs>())
            }
            Opcode::CheckConstructResult => self.node_processor.process((*node).cast_mut::<CheckConstructResult>()),
            Opcode::CheckDerivedConstructResult => {
                self.node_processor.process((*node).cast_mut::<CheckDerivedConstructResult>())
            }
            Opcode::ConstructWithSpread => self.node_processor.process((*node).cast_mut::<ConstructWithSpread>()),
            Opcode::ConvertReceiver => self.node_processor.process((*node).cast_mut::<ConvertReceiver>()),
            Opcode::ConvertHoleToUndefined => self.node_processor.process((*node).cast_mut::<ConvertHoleToUndefined>()),
            Opcode::CreateArrayLiteral => self.node_processor.process((*node).cast_mut::<CreateArrayLiteral>()),
            Opcode::CreateShallowArrayLiteral => {
                self.node_processor.process((*node).cast_mut::<CreateShallowArrayLiteral>())
            }
            Opcode::CreateObjectLiteral => self.node_processor.process((*node).cast_mut::<CreateObjectLiteral>()),
            Opcode::CreateShallowObjectLiteral => {
                self.node_processor.process((*node).cast_mut::<CreateShallowObjectLiteral>())
            }
            Opcode::CreateFunctionContext => self.node_processor.process((*node).cast_mut::<CreateFunctionContext>()),
            Opcode::CreateClosure => self.node_processor.process((*node).cast_mut::<CreateClosure>()),
            Opcode::FastCreateClosure => self.node_processor.process((*node).cast_mut::<FastCreateClosure>()),
            Opcode::CreateRegExpLiteral => self.node_processor.process((*node).cast_mut::<CreateRegExpLiteral>()),
            Opcode::DeleteProperty => self.node_processor.process((*node).cast_mut::<DeleteProperty>()),
            Opcode::EnsureWritableFastElements => {
                self.node_processor.process((*node).cast_mut::<EnsureWritableFastElements>())
            }
            Opcode::ExtendPropertiesBackingStore => {
                self.node_processor.process((*node).cast_mut::<ExtendPropertiesBackingStore>())
            }
            Opcode::InlinedAllocation => self.node_processor.process((*node).cast_mut::<InlinedAllocation>()),
            Opcode::ForInPrepare => self.node_processor.process((*node).cast_mut::<ForInPrepare>()),
            Opcode::ForInNext => self.node_processor.process((*node).cast_mut::<ForInNext>()),
            Opcode::GeneratorRestoreRegister => {
                self.node_processor.process((*node).cast_mut::<GeneratorRestoreRegister>())
            }
            Opcode::GetIterator => self.node_processor.process((*node).cast_mut::<GetIterator>()),
            Opcode::GetSecondReturnedValue => self.node_processor.process((*node).cast_mut::<GetSecondReturnedValue>()),
            Opcode::GetTemplateObject => self.node_processor.process((*node).cast_mut::<GetTemplateObject>()),
            Opcode::HasInPrototypeChain => self.node_processor.process((*node).cast_mut::<HasInPrototypeChain>()),
            Opcode::InitialValue => self.node_processor.process((*node).cast_mut::<InitialValue>()),
            Opcode::LoadTaggedField => self.node_processor.process((*node).cast_mut::<LoadTaggedField>()),
            Opcode::LoadContextSlotNoCells => self.node_processor.process((*node).cast_mut::<LoadContextSlotNoCells>()),
            Opcode::LoadContextSlot => self.node_processor.process((*node).cast_mut::<LoadContextSlot>()),
            Opcode::LoadFloat64 => self.node_processor.process((*node).cast_mut::<LoadFloat64>()),
            Opcode::LoadInt32 => self.node_processor.process((*node).cast_mut::<LoadInt32>()),
            Opcode::LoadTaggedFieldByFieldIndex => {
                self.node_processor.process((*node).cast_mut::<LoadTaggedFieldByFieldIndex>())
            }
            Opcode::LoadFixedArrayElement => self.node_processor.process((*node).cast_mut::<LoadFixedArrayElement>()),
            Opcode::LoadFixedDoubleArrayElement => {
                self.node_processor.process((*node).cast_mut::<LoadFixedDoubleArrayElement>())
            }
            Opcode::LoadHoleyFixedDoubleArrayElement => {
                self.node_processor.process((*node).cast_mut::<LoadHoleyFixedDoubleArrayElement>())
            }
            Opcode::LoadInt32DataViewElement => {
                self.node_processor.process((*node).cast_mut::<LoadInt32DataViewElement>())
            }
            Opcode::LoadUint32DataViewElement => {
                self.node_processor.process((*node).cast_mut::<LoadUint32DataViewElement>())
            }
            Opcode::LoadDoubleDataViewElement => {
                self.node_processor.process((*node).cast_mut::<LoadDoubleDataViewElement>())
            }
            Opcode::LoadTypedArrayLength => self.node_processor.process((*node).cast_mut::<LoadTypedArrayLength>()),
            Opcode::LoadDataViewByteLength => self.node_processor.process((*node).cast_mut::<LoadDataViewByteLength>()),
            Opcode::LoadDataViewDataPointer => {
                self.node_processor.process((*node).cast_mut::<LoadDataViewDataPointer>())
            }
            Opcode::LoadSignedIntTypedArrayElement => {
                self.node_processor.process((*node).cast_mut::<LoadSignedIntTypedArrayElement>())
            }
            Opcode::LoadUnsignedIntTypedArrayElement => {
                self.node_processor.process((*node).cast_mut::<LoadUnsignedIntTypedArrayElement>())
            }
            Opcode::LoadDoubleTypedArrayElement => {
                self.node_processor.process((*node).cast_mut::<LoadDoubleTypedArrayElement>())
            }
            Opcode::LoadSignedIntConstantTypedArrayElement => {
                self.node_processor.process((*node).cast_mut::<LoadSignedIntConstantTypedArrayElement>())
            }
            Opcode::LoadUnsignedIntConstantTypedArrayElement => {
                self.node_processor.process((*node).cast_mut::<LoadUnsignedIntConstantTypedArrayElement>())
            }
            Opcode::LoadDoubleConstantTypedArrayElement => {
                self.node_processor.process((*node).cast_mut::<LoadDoubleConstantTypedArrayElement>())
            }
            Opcode::LoadEnumCacheLength => self.node_processor.process((*node).cast_mut::<LoadEnumCacheLength>()),
            Opcode::LoadGlobal => self.node_processor.process((*node).cast_mut::<LoadGlobal>()),
            Opcode::LoadNamedGeneric => self.node_processor.process((*node).cast_mut::<LoadNamedGeneric>()),
            Opcode::LoadNamedFromSuperGeneric => {
                self.node_processor.process((*node).cast_mut::<LoadNamedFromSuperGeneric>())
            }
            Opcode::LoadDictionaryField => self.node_processor.process((*node).cast_mut::<LoadDictionaryField>()),
            Opcode::MaybeGrowFastElements => self.node_processor.process((*node).cast_mut::<MaybeGrowFastElements>()),
            Opcode::MigrateMapIfNeeded => self.node_processor.process((*node).cast_mut::<MigrateMapIfNeeded>()),
            Opcode::SetNamedGeneric => self.node_processor.process((*node).cast_mut::<SetNamedGeneric>()),
            Opcode::DefineNamedOwnGeneric => self.node_processor.process((*node).cast_mut::<DefineNamedOwnGeneric>()),
            Opcode::StoreInArrayLiteralGeneric => {
                self.node_processor.process((*node).cast_mut::<StoreInArrayLiteralGeneric>())
            }
            Opcode::StoreGlobal => self.node_processor.process((*node).cast_mut::<StoreGlobal>()),
            Opcode::GetKeyedGeneric => self.node_processor.process((*node).cast_mut::<GetKeyedGeneric>()),
            Opcode::SetKeyedGeneric => self.node_processor.process((*node).cast_mut::<SetKeyedGeneric>()),
            Opcode::DefineKeyedOwnGeneric => self.node_processor.process((*node).cast_mut::<DefineKeyedOwnGeneric>()),
            Opcode::Phi => self.node_processor.process((*node).cast_mut::<Phi>()),
            Opcode::RegisterInput => self.node_processor.process((*node).cast_mut::<RegisterInput>()),
            Opcode::CheckedInternalizedString => {
                self.node_processor.process((*node).cast_mut::<CheckedInternalizedString>())
            }
            Opcode::TruncateCheckedNumberAsSafeIntToInt32 => {
                self.node_processor.process((*node).cast_mut::<TruncateCheckedNumberAsSafeIntToInt32>())
            }
            Opcode::TruncateUnsafeNumberAsSafeIntToInt32 => {
                self.node_processor.process((*node).cast_mut::<TruncateUnsafeNumberAsSafeIntToInt32>())
            }
            Opcode::TruncateFloat64AsSafeIntToInt32 => {
                self.node_processor.process((*node).cast_mut::<TruncateFloat64AsSafeIntToInt32>())
            }
            Opcode::TruncateHoleyFloat64AsSafeIntToInt32 => {
                self.node_processor.process((*node).cast_mut::<TruncateHoleyFloat64AsSafeIntToInt32>())
            }
            Opcode::TruncateCheckedNumberOrOddballToInt32 => {
                self.node_processor.process((*node).cast_mut::<TruncateCheckedNumberOrOddballToInt32>())
            }
            Opcode::TruncateUnsafeNumberOrOddballToInt32 => {
                self.node_processor.process((*node).cast_mut::<TruncateUnsafeNumberOrOddballToInt32>())
            }
            Opcode::TruncateFloat64ToInt32 => self.node_processor.process((*node).cast_mut::<TruncateFloat64ToInt32>()),
            Opcode::TruncateHoleyFloat64ToInt32 => {
                self.node_processor.process((*node).cast_mut::<TruncateHoleyFloat64ToInt32>())
            }
            Opcode::TruncateUint32ToInt32 => self.node_processor.process((*node).cast_mut::<TruncateUint32ToInt32>()),
            Opcode::Int32ToUint8Clamped => self.node_processor.process((*node).cast_mut::<Int32ToUint8Clamped>()),
            Opcode::Uint32ToUint8Clamped => self.node_processor.process((*node).cast_mut::<Uint32ToUint8Clamped>()),
            Opcode::Float64ToUint8Clamped => self.node_processor.process((*node).cast_mut::<Float64ToUint8Clamped>()),
            Opcode::CheckedNumberOrOddballToUint8Clamped => {
                self.node_processor.process((*node).cast_mut::<CheckedNumberOrOddballToUint8Clamped>())
            }
            Opcode::Int32CountLeadingZeros => self.node_processor.process((*node).cast_mut::<Int32CountLeadingZeros>()),
            Opcode::TaggedCountLeadingZeros => {
                self.node_processor.process((*node).cast_mut::<TaggedCountLeadingZeros>())
            }
            Opcode::Float64CountLeadingZeros => {
                self.node_processor.process((*node).cast_mut::<Float64CountLeadingZeros>())
            }
            Opcode::IntPtrToBoolean => self.node_processor.process((*node).cast_mut::<IntPtrToBoolean>()),
            Opcode::CheckedNumberOrOddballToFloat64 => {
                self.node_processor.process((*node).cast_mut::<CheckedNumberOrOddballToFloat64>())
            }
            Opcode::CheckedNumberOrOddballToHoleyFloat64 => {
                self.node_processor.process((*node).cast_mut::<CheckedNumberOrOddballToHoleyFloat64>())
            }
            Opcode::UnsafeNumberOrOddballToFloat64 => {
                self.node_processor.process((*node).cast_mut::<UnsafeNumberOrOddballToFloat64>())
            }
            Opcode::UnsafeNumberOrOddballToHoleyFloat64 => {
                self.node_processor.process((*node).cast_mut::<UnsafeNumberOrOddballToHoleyFloat64>())
            }
            Opcode::UnsafeHoleyFloat64ToFloat64 => {
                self.node_processor.process((*node).cast_mut::<UnsafeHoleyFloat64ToFloat64>())
            }
            Opcode::UnsafeFloat64ToHoleyFloat64 => {
                self.node_processor.process((*node).cast_mut::<UnsafeFloat64ToHoleyFloat64>())
            }
            Opcode::Float64ToSilencedFloat64 => {
                self.node_processor.process((*node).cast_mut::<Float64ToSilencedFloat64>())
            }
            Opcode::HoleyFloat64IsUndefinedOrHole => {
                self.node_processor.process((*node).cast_mut::<HoleyFloat64IsUndefinedOrHole>())
            }
            Opcode::LogicalNot => self.node_processor.process((*node).cast_mut::<LogicalNot>()),
            Opcode::SetPendingMessage => self.node_processor.process((*node).cast_mut::<SetPendingMessage>()),
            Opcode::StringAt => self.node_processor.process((*node).cast_mut::<StringAt>()),
            Opcode::StringEqual => self.node_processor.process((*node).cast_mut::<StringEqual>()),
            Opcode::StringLength => self.node_processor.process((*node).cast_mut::<StringLength>()),
            Opcode::StringConcat => self.node_processor.process((*node).cast_mut::<StringConcat>()),
            Opcode::StringIndexOf => self.node_processor.process((*node).cast_mut::<StringIndexOf>()),
            Opcode::StringLocaleCompareIntl => {
                self.node_processor.process((*node).cast_mut::<StringLocaleCompareIntl>())
            }
            Opcode::ConsStringMap => self.node_processor.process((*node).cast_mut::<ConsStringMap>()),
            Opcode::UnwrapStringWrapper => self.node_processor.process((*node).cast_mut::<UnwrapStringWrapper>()),
            Opcode::ToBoolean => self.node_processor.process((*node).cast_mut::<ToBoolean>()),
            Opcode::ToBooleanLogicalNot => self.node_processor.process((*node).cast_mut::<ToBooleanLogicalNot>()),
            Opcode::AllocateElementsArray => self.node_processor.process((*node).cast_mut::<AllocateElementsArray>()),
            Opcode::TaggedEqual => self.node_processor.process((*node).cast_mut::<TaggedEqual>()),
            Opcode::TaggedNotEqual => self.node_processor.process((*node).cast_mut::<TaggedNotEqual>()),
            Opcode::TestInstanceOf => self.node_processor.process((*node).cast_mut::<TestInstanceOf>()),
            Opcode::TestUndetectable => self.node_processor.process((*node).cast_mut::<TestUndetectable>()),
            Opcode::TestTypeOf => self.node_processor.process((*node).cast_mut::<TestTypeOf>()),
            Opcode::ToName => self.node_processor.process((*node).cast_mut::<ToName>()),
            Opcode::ToNumberOrNumeric => self.node_processor.process((*node).cast_mut::<ToNumberOrNumeric>()),
            Opcode::ToObject => self.node_processor.process((*node).cast_mut::<ToObject>()),
            Opcode::ToString => self.node_processor.process((*node).cast_mut::<ToString>()),
            Opcode::TransitionElementsKind => self.node_processor.process((*node).cast_mut::<TransitionElementsKind>()),
            Opcode::Int32ToString => self.node_processor.process((*node).cast_mut::<Int32ToString>()),
            Opcode::Float64ToString => self.node_processor.process((*node).cast_mut::<Float64ToString>()),
            Opcode::SmiToString => self.node_processor.process((*node).cast_mut::<SmiToString>()),
            Opcode::NumberToString => self.node_processor.process((*node).cast_mut::<NumberToString>()),
            Opcode::UpdateJSArrayLength => self.node_processor.process((*node).cast_mut::<UpdateJSArrayLength>()),
            Opcode::VirtualObject => self.node_processor.process((*node).cast_mut::<VirtualObject>()),
            Opcode::GetContinuationPreservedEmbedderData => {
                self.node_processor.process((*node).cast_mut::<GetContinuationPreservedEmbedderData>())
            }
            Opcode::ReturnedValue => self.node_processor.process((*node).cast_mut::<ReturnedValue>()),
            Opcode::StringSlice => self.node_processor.process((*node).cast_mut::<StringSlice>()),
            Opcode::StringSubstring => self.node_processor.process((*node).cast_mut::<StringSubstring>()),
            Opcode::HeapConstant => self.node_processor.process((*node).cast_mut::<HeapConstant>()),
            Opcode::Float64Constant => self.node_processor.process((*node).cast_mut::<Float64Constant>()),
            Opcode::HoleyFloat64Constant => self.node_processor.process((*node).cast_mut::<HoleyFloat64Constant>()),
            Opcode::Int32Constant => self.node_processor.process((*node).cast_mut::<Int32Constant>()),
            Opcode::Uint32Constant => self.node_processor.process((*node).cast_mut::<Uint32Constant>()),
            Opcode::IntPtrConstant => self.node_processor.process((*node).cast_mut::<IntPtrConstant>()),
            Opcode::RootConstant => self.node_processor.process((*node).cast_mut::<RootConstant>()),
            Opcode::SmiConstant => self.node_processor.process((*node).cast_mut::<SmiConstant>()),
            Opcode::TaggedIndexConstant => self.node_processor.process((*node).cast_mut::<TaggedIndexConstant>()),
            Opcode::TrustedConstant => self.node_processor.process((*node).cast_mut::<TrustedConstant>()),
            Opcode::ChangeInt32ToFloat64 => self.node_processor.process((*node).cast_mut::<ChangeInt32ToFloat64>()),
            Opcode::ChangeInt32ToHoleyFloat64 => {
                self.node_processor.process((*node).cast_mut::<ChangeInt32ToHoleyFloat64>())
            }
            Opcode::ChangeIntPtrToFloat64 => self.node_processor.process((*node).cast_mut::<ChangeIntPtrToFloat64>()),
            Opcode::ChangeUint32ToFloat64 => self.node_processor.process((*node).cast_mut::<ChangeUint32ToFloat64>()),
            Opcode::ChangeUint32ToHoleyFloat64 => {
                self.node_processor.process((*node).cast_mut::<ChangeUint32ToHoleyFloat64>())
            }
            Opcode::ChangeFloat64ToHoleyFloat64 => {
                self.node_processor.process((*node).cast_mut::<ChangeFloat64ToHoleyFloat64>())
            }
            Opcode::CheckedFloat64ToInt32 => self.node_processor.process((*node).cast_mut::<CheckedFloat64ToInt32>()),
            Opcode::CheckedFloat64ToUint32 => self.node_processor.process((*node).cast_mut::<CheckedFloat64ToUint32>()),
            Opcode::CheckedFloat64ToSmiSizedInt32 => {
                self.node_processor.process((*node).cast_mut::<CheckedFloat64ToSmiSizedInt32>())
            }
            Opcode::CheckedHoleyFloat64ToSmiSizedInt32 => {
                self.node_processor.process((*node).cast_mut::<CheckedHoleyFloat64ToSmiSizedInt32>())
            }
            Opcode::CheckedHoleyFloat64ToInt32 => {
                self.node_processor.process((*node).cast_mut::<CheckedHoleyFloat64ToInt32>())
            }
            Opcode::CheckedHoleyFloat64ToUint32 => {
                self.node_processor.process((*node).cast_mut::<CheckedHoleyFloat64ToUint32>())
            }
            Opcode::CheckedHoleyFloat64ToFloat64 => {
                self.node_processor.process((*node).cast_mut::<CheckedHoleyFloat64ToFloat64>())
            }
            Opcode::CheckedInt32ToUint32 => self.node_processor.process((*node).cast_mut::<CheckedInt32ToUint32>()),
            Opcode::CheckedIntPtrToInt32 => self.node_processor.process((*node).cast_mut::<CheckedIntPtrToInt32>()),
            Opcode::CheckedIntPtrToUint32 => self.node_processor.process((*node).cast_mut::<CheckedIntPtrToUint32>()),
            Opcode::CheckedObjectToIndex => self.node_processor.process((*node).cast_mut::<CheckedObjectToIndex>()),
            Opcode::CheckedNumberToInt32 => self.node_processor.process((*node).cast_mut::<CheckedNumberToInt32>()),
            Opcode::CheckedNumberToFloat64 => self.node_processor.process((*node).cast_mut::<CheckedNumberToFloat64>()),
            Opcode::CheckedSmiSizedInt32 => self.node_processor.process((*node).cast_mut::<CheckedSmiSizedInt32>()),
            Opcode::CheckedSmiTagFloat64 => self.node_processor.process((*node).cast_mut::<CheckedSmiTagFloat64>()),
            Opcode::CheckedSmiTagHoleyFloat64 => {
                self.node_processor.process((*node).cast_mut::<CheckedSmiTagHoleyFloat64>())
            }
            Opcode::CheckedSmiTagInt32 => self.node_processor.process((*node).cast_mut::<CheckedSmiTagInt32>()),
            Opcode::CheckedSmiTagIntPtr => self.node_processor.process((*node).cast_mut::<CheckedSmiTagIntPtr>()),
            Opcode::CheckedSmiTagUint32 => self.node_processor.process((*node).cast_mut::<CheckedSmiTagUint32>()),
            Opcode::CheckedSmiUntag => self.node_processor.process((*node).cast_mut::<CheckedSmiUntag>()),
            Opcode::CheckedUint32ToInt32 => self.node_processor.process((*node).cast_mut::<CheckedUint32ToInt32>()),
            Opcode::Float64ToTagged => self.node_processor.process((*node).cast_mut::<Float64ToTagged>()),
            Opcode::HoleyFloat64ToTagged => self.node_processor.process((*node).cast_mut::<HoleyFloat64ToTagged>()),
            Opcode::Int32ToNumber => self.node_processor.process((*node).cast_mut::<Int32ToNumber>()),
            Opcode::IntPtrToNumber => self.node_processor.process((*node).cast_mut::<IntPtrToNumber>()),
            Opcode::Uint32ToNumber => self.node_processor.process((*node).cast_mut::<Uint32ToNumber>()),
            Opcode::UnsafeFloat64ToInt32 => self.node_processor.process((*node).cast_mut::<UnsafeFloat64ToInt32>()),
            Opcode::UnsafeHoleyFloat64ToInt32 => {
                self.node_processor.process((*node).cast_mut::<UnsafeHoleyFloat64ToInt32>())
            }
            Opcode::UnsafeInt32ToUint32 => self.node_processor.process((*node).cast_mut::<UnsafeInt32ToUint32>()),
            Opcode::UnsafeNumberToFloat64 => self.node_processor.process((*node).cast_mut::<UnsafeNumberToFloat64>()),
            Opcode::UnsafeSmiTagInt32 => self.node_processor.process((*node).cast_mut::<UnsafeSmiTagInt32>()),
            Opcode::UnsafeSmiTagFloat64 => self.node_processor.process((*node).cast_mut::<UnsafeSmiTagFloat64>()),
            Opcode::UnsafeSmiTagHoleyFloat64 => {
                self.node_processor.process((*node).cast_mut::<UnsafeSmiTagHoleyFloat64>())
            }
            Opcode::UnsafeSmiTagIntPtr => self.node_processor.process((*node).cast_mut::<UnsafeSmiTagIntPtr>()),
            Opcode::UnsafeSmiTagUint32 => self.node_processor.process((*node).cast_mut::<UnsafeSmiTagUint32>()),
            Opcode::UnsafeSmiUntag => self.node_processor.process((*node).cast_mut::<UnsafeSmiUntag>()),
            Opcode::Int32BitwiseAnd => self.node_processor.process((*node).cast_mut::<Int32BitwiseAnd>()),
            Opcode::Int32BitwiseOr => self.node_processor.process((*node).cast_mut::<Int32BitwiseOr>()),
            Opcode::Int32BitwiseXor => self.node_processor.process((*node).cast_mut::<Int32BitwiseXor>()),
            Opcode::Int32ShiftLeft => self.node_processor.process((*node).cast_mut::<Int32ShiftLeft>()),
            Opcode::Int32ShiftRight => self.node_processor.process((*node).cast_mut::<Int32ShiftRight>()),
            Opcode::Int32ShiftRightLogical => self.node_processor.process((*node).cast_mut::<Int32ShiftRightLogical>()),
            Opcode::Int32AbsWithOverflow => self.node_processor.process((*node).cast_mut::<Int32AbsWithOverflow>()),
            Opcode::Int32Add => self.node_processor.process((*node).cast_mut::<Int32Add>()),
            Opcode::Int32Subtract => self.node_processor.process((*node).cast_mut::<Int32Subtract>()),
            Opcode::Int32Multiply => self.node_processor.process((*node).cast_mut::<Int32Multiply>()),
            Opcode::Int32MultiplyOverflownBits => {
                self.node_processor.process((*node).cast_mut::<Int32MultiplyOverflownBits>())
            }
            Opcode::Int32Divide => self.node_processor.process((*node).cast_mut::<Int32Divide>()),
            Opcode::Int32Increment => self.node_processor.process((*node).cast_mut::<Int32Increment>()),
            Opcode::Int32Decrement => self.node_processor.process((*node).cast_mut::<Int32Decrement>()),
            Opcode::Int32AddWithOverflow => self.node_processor.process((*node).cast_mut::<Int32AddWithOverflow>()),
            Opcode::Int32SubtractWithOverflow => {
                self.node_processor.process((*node).cast_mut::<Int32SubtractWithOverflow>())
            }
            Opcode::Int32MultiplyWithOverflow => {
                self.node_processor.process((*node).cast_mut::<Int32MultiplyWithOverflow>())
            }
            Opcode::Int32DivideWithOverflow => {
                self.node_processor.process((*node).cast_mut::<Int32DivideWithOverflow>())
            }
            Opcode::Int32ModulusWithOverflow => {
                self.node_processor.process((*node).cast_mut::<Int32ModulusWithOverflow>())
            }
            Opcode::Int32BitwiseNot => self.node_processor.process((*node).cast_mut::<Int32BitwiseNot>()),
            Opcode::Int32NegateWithOverflow => {
                self.node_processor.process((*node).cast_mut::<Int32NegateWithOverflow>())
            }
            Opcode::Int32IncrementWithOverflow => {
                self.node_processor.process((*node).cast_mut::<Int32IncrementWithOverflow>())
            }
            Opcode::Int32DecrementWithOverflow => {
                self.node_processor.process((*node).cast_mut::<Int32DecrementWithOverflow>())
            }
            Opcode::Int32Compare => self.node_processor.process((*node).cast_mut::<Int32Compare>()),
            Opcode::Int32ToBoolean => self.node_processor.process((*node).cast_mut::<Int32ToBoolean>()),
            Opcode::Float64Abs => self.node_processor.process((*node).cast_mut::<Float64Abs>()),
            Opcode::Float64Add => self.node_processor.process((*node).cast_mut::<Float64Add>()),
            Opcode::Float64SpeculateSafeAdd => {
                self.node_processor.process((*node).cast_mut::<Float64SpeculateSafeAdd>())
            }
            Opcode::Float64Subtract => self.node_processor.process((*node).cast_mut::<Float64Subtract>()),
            Opcode::Float64Multiply => self.node_processor.process((*node).cast_mut::<Float64Multiply>()),
            Opcode::Float64Divide => self.node_processor.process((*node).cast_mut::<Float64Divide>()),
            Opcode::Float64Exponentiate => self.node_processor.process((*node).cast_mut::<Float64Exponentiate>()),
            Opcode::Float64Modulus => self.node_processor.process((*node).cast_mut::<Float64Modulus>()),
            Opcode::Float64Negate => self.node_processor.process((*node).cast_mut::<Float64Negate>()),
            Opcode::Float64Max => self.node_processor.process((*node).cast_mut::<Float64Max>()),
            Opcode::Float64Min => self.node_processor.process((*node).cast_mut::<Float64Min>()),
            Opcode::Float64RoundToFloat32 => self.node_processor.process((*node).cast_mut::<Float64RoundToFloat32>()),
            Opcode::Float64Round => self.node_processor.process((*node).cast_mut::<Float64Round>()),
            Opcode::Float64Compare => self.node_processor.process((*node).cast_mut::<Float64Compare>()),
            Opcode::Float64SameValue => self.node_processor.process((*node).cast_mut::<Float64SameValue>()),
            Opcode::Float64ToBoolean => self.node_processor.process((*node).cast_mut::<Float64ToBoolean>()),
            Opcode::Float64Ieee754Unary => self.node_processor.process((*node).cast_mut::<Float64Ieee754Unary>()),
            Opcode::Float64Ieee754Binary => self.node_processor.process((*node).cast_mut::<Float64Ieee754Binary>()),
            Opcode::Float64Sqrt => self.node_processor.process((*node).cast_mut::<Float64Sqrt>()),
            Opcode::CheckedSmiIncrement => self.node_processor.process((*node).cast_mut::<CheckedSmiIncrement>()),
            Opcode::CheckedSmiDecrement => self.node_processor.process((*node).cast_mut::<CheckedSmiDecrement>()),
            Opcode::GenericAdd => self.node_processor.process((*node).cast_mut::<GenericAdd>()),
            Opcode::GenericSubtract => self.node_processor.process((*node).cast_mut::<GenericSubtract>()),
            Opcode::GenericMultiply => self.node_processor.process((*node).cast_mut::<GenericMultiply>()),
            Opcode::GenericDivide => self.node_processor.process((*node).cast_mut::<GenericDivide>()),
            Opcode::GenericModulus => self.node_processor.process((*node).cast_mut::<GenericModulus>()),
            Opcode::GenericExponentiate => self.node_processor.process((*node).cast_mut::<GenericExponentiate>()),
            Opcode::GenericBitwiseAnd => self.node_processor.process((*node).cast_mut::<GenericBitwiseAnd>()),
            Opcode::GenericBitwiseOr => self.node_processor.process((*node).cast_mut::<GenericBitwiseOr>()),
            Opcode::GenericBitwiseXor => self.node_processor.process((*node).cast_mut::<GenericBitwiseXor>()),
            Opcode::GenericShiftLeft => self.node_processor.process((*node).cast_mut::<GenericShiftLeft>()),
            Opcode::GenericShiftRight => self.node_processor.process((*node).cast_mut::<GenericShiftRight>()),
            Opcode::GenericShiftRightLogical => {
                self.node_processor.process((*node).cast_mut::<GenericShiftRightLogical>())
            }
            Opcode::GenericBitwiseNot => self.node_processor.process((*node).cast_mut::<GenericBitwiseNot>()),
            Opcode::GenericNegate => self.node_processor.process((*node).cast_mut::<GenericNegate>()),
            Opcode::GenericIncrement => self.node_processor.process((*node).cast_mut::<GenericIncrement>()),
            Opcode::GenericDecrement => self.node_processor.process((*node).cast_mut::<GenericDecrement>()),
            Opcode::GenericEqual => self.node_processor.process((*node).cast_mut::<GenericEqual>()),
            Opcode::GenericStrictEqual => self.node_processor.process((*node).cast_mut::<GenericStrictEqual>()),
            Opcode::GenericLessThan => self.node_processor.process((*node).cast_mut::<GenericLessThan>()),
            Opcode::GenericLessThanOrEqual => self.node_processor.process((*node).cast_mut::<GenericLessThanOrEqual>()),
            Opcode::GenericGreaterThan => self.node_processor.process((*node).cast_mut::<GenericGreaterThan>()),
            Opcode::GenericGreaterThanOrEqual => {
                self.node_processor.process((*node).cast_mut::<GenericGreaterThanOrEqual>())
            }
            Opcode::BigIntBinaryOperation => self.node_processor.process((*node).cast_mut::<BigIntBinaryOperation>()),
            Opcode::BigIntCompare => self.node_processor.process((*node).cast_mut::<BigIntCompare>()),
            Opcode::BigIntNegate => self.node_processor.process((*node).cast_mut::<BigIntNegate>()),
            Opcode::BuiltinStringFromCharCode => {
                self.node_processor.process((*node).cast_mut::<BuiltinStringFromCharCode>())
            }
            Opcode::BuiltinStringPrototypeCharCodeOrCodePointAt => {
                self.node_processor.process((*node).cast_mut::<BuiltinStringPrototypeCharCodeOrCodePointAt>())
            }
            Opcode::CreateFastArrayElements => {
                self.node_processor.process((*node).cast_mut::<CreateFastArrayElements>())
            }
            Opcode::NewConsString => self.node_processor.process((*node).cast_mut::<NewConsString>()),
            Opcode::MapPrototypeGet => self.node_processor.process((*node).cast_mut::<MapPrototypeGet>()),
            Opcode::MapPrototypeGetInt32Key => {
                self.node_processor.process((*node).cast_mut::<MapPrototypeGetInt32Key>())
            }
            Opcode::SetPrototypeHas => self.node_processor.process((*node).cast_mut::<SetPrototypeHas>()),
            Opcode::WeakMapPrototypeGet => self.node_processor.process((*node).cast_mut::<WeakMapPrototypeGet>()),
            Opcode::ObjectIsArray => self.node_processor.process((*node).cast_mut::<ObjectIsArray>()),
            Opcode::ProcessWasmArgument => self.node_processor.process((*node).cast_mut::<ProcessWasmArgument>()),
            Opcode::Abort => self.node_processor.process((*node).cast_mut::<Abort>()),
            Opcode::Return => self.node_processor.process((*node).cast_mut::<Return>()),
            Opcode::Deopt => self.node_processor.process((*node).cast_mut::<Deopt>()),
            Opcode::Throw => self.node_processor.process((*node).cast_mut::<Throw>()),
            Opcode::Switch => self.node_processor.process((*node).cast_mut::<Switch>()),
            Opcode::BranchIfSmi => self.node_processor.process((*node).cast_mut::<BranchIfSmi>()),
            Opcode::BranchIfRootConstant => self.node_processor.process((*node).cast_mut::<BranchIfRootConstant>()),
            Opcode::BranchIfToBooleanTrue => self.node_processor.process((*node).cast_mut::<BranchIfToBooleanTrue>()),
            Opcode::BranchIfInt32ToBooleanTrue => {
                self.node_processor.process((*node).cast_mut::<BranchIfInt32ToBooleanTrue>())
            }
            Opcode::BranchIfInt32BitwiseAndNonZero => {
                self.node_processor.process((*node).cast_mut::<BranchIfInt32BitwiseAndNonZero>())
            }
            Opcode::BranchIfIntPtrToBooleanTrue => {
                self.node_processor.process((*node).cast_mut::<BranchIfIntPtrToBooleanTrue>())
            }
            Opcode::BranchIfFloat64ToBooleanTrue => {
                self.node_processor.process((*node).cast_mut::<BranchIfFloat64ToBooleanTrue>())
            }
            Opcode::BranchIfHoleyFloat64ToBooleanTrue => {
                self.node_processor.process((*node).cast_mut::<BranchIfHoleyFloat64ToBooleanTrue>())
            }
            Opcode::BranchIfFloat64IsHole => self.node_processor.process((*node).cast_mut::<BranchIfFloat64IsHole>()),
            Opcode::BranchIfFloat64IsUndefinedOrHole => {
                self.node_processor.process((*node).cast_mut::<BranchIfFloat64IsUndefinedOrHole>())
            }
            Opcode::BranchIfReferenceEqual => self.node_processor.process((*node).cast_mut::<BranchIfReferenceEqual>()),
            Opcode::BranchIfInt32Compare => self.node_processor.process((*node).cast_mut::<BranchIfInt32Compare>()),
            Opcode::BranchIfUint32Compare => self.node_processor.process((*node).cast_mut::<BranchIfUint32Compare>()),
            Opcode::BranchIfFloat64Compare => self.node_processor.process((*node).cast_mut::<BranchIfFloat64Compare>()),
            Opcode::BranchIfUndefinedOrNull => {
                self.node_processor.process((*node).cast_mut::<BranchIfUndefinedOrNull>())
            }
            Opcode::BranchIfUndetectable => self.node_processor.process((*node).cast_mut::<BranchIfUndetectable>()),
            Opcode::BranchIfJSReceiver => self.node_processor.process((*node).cast_mut::<BranchIfJSReceiver>()),
            Opcode::BranchIfTypedArrayBounds => {
                self.node_processor.process((*node).cast_mut::<BranchIfTypedArrayBounds>())
            }
            Opcode::Jump => self.node_processor.process((*node).cast_mut::<Jump>()),
            Opcode::CheckpointedJump => self.node_processor.process((*node).cast_mut::<CheckpointedJump>()),
            Opcode::JumpLoop => self.node_processor.process((*node).cast_mut::<JumpLoop>()),
        }
    }
}

impl NodeMultiProcessor0 {
    #[inline(always)]
    pub unsafe fn process_node_base(&self, node: Ptr<NodeBase>) -> ProcessResult { ProcessResult::Continue }
}

impl NodeMultiProcessor<FirstBackwardProcessor, SecondBackwardProcessor> {
    #[inline]
    pub unsafe fn pre_process_graph_first_backward_processor(&self, graph: Ptr<Graph>) {
        self.processor.pre_process_graph(graph);
        NodeMultiProcessor1::<SecondBackwardProcessor>::pre_process_graph(self, graph);
    }

    #[inline]
    pub unsafe fn post_process_graph_first_backward_processor(&self, graph: Ptr<Graph>) {
        // Post process in reverse order because that kind of makes sense.
        NodeMultiProcessor1::<SecondBackwardProcessor>::post_process_graph(self, graph);
        self.processor.post_process_graph(graph);
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        let post_action = NodeMultiProcessor1::<SecondBackwardProcessor>::post_process_basic_block(self, block);
        match post_action {
            BlockProcessResult::Continue => self.processor.post_process_basic_block(block),
            BlockProcessResult::RevisitLoop => {
                // TODO(dmercadier): How to combine this with multiple processors
                // depends on the needs of the actual processors. Implement once needed.
                unreachable!()
            }
            BlockProcessResult::Skip => {
                // The block has already been processed, there is nothing to skip.
                unreachable!()
            }
        }
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        let res = self.processor.pre_process_basic_block(block);
        match res {
            BlockProcessResult::Continue => {
                NodeMultiProcessor1::<SecondBackwardProcessor>::pre_process_basic_block(self, block)
            }
            BlockProcessResult::Skip => res,
            BlockProcessResult::RevisitLoop => unreachable!(),
        }
    }
}

impl NodeMultiProcessor1<SecondBackwardProcessor> {
    #[inline]
    pub unsafe fn pre_process_graph(&self, graph: Ptr<Graph>) { self.processor.pre_process_graph(graph); }

    #[inline]
    pub unsafe fn post_process_graph(&self, graph: Ptr<Graph>) {
        // Post process in reverse order because that kind of makes sense.
        self.processor.post_process_graph(graph);
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        let post_action = NodeMultiProcessor0::post_process_basic_block(self, block);
        match post_action {
            BlockProcessResult::Continue => self.processor.post_process_basic_block(block),
            BlockProcessResult::RevisitLoop => {
                // TODO(dmercadier): How to combine this with multiple processors
                // depends on the needs of the actual processors. Implement once needed.
                unreachable!()
            }
            BlockProcessResult::Skip => {
                // The block has already been processed, there is nothing to skip.
                unreachable!()
            }
        }
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        let res = self.processor.pre_process_basic_block(block);
        match res {
            BlockProcessResult::Continue => NodeMultiProcessor0::pre_process_basic_block(self, block),
            BlockProcessResult::Skip => res,
            BlockProcessResult::RevisitLoop => unreachable!(),
        }
    }
}
