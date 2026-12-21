// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dead-code-elimination-reducer.h

use crate::lib::optional::{OptionalMoveBaseOperationStateLiveness, optional};
use crate::src::base::template_meta_programming::list::List1;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::{DeadCodeEliminationReducer, OperationStateLiveness};
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp,
    ArraySetOp, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicWord32PairOp, BigIntBinopOp, BigIntComparisonOp,
    BigIntUnaryOp, BitcastWord32PairToFloat64Op, BranchOp, CallOp, CatchBlockBeginOp, ChangeOp, ChangeOrDeoptOp,
    CheckEqualsInternalizedStringOp, CheckExceptionOp, CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp,
    CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp, CompareMapsOp, ComparisonOp, ConstantOp,
    ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertOp,
    ConvertUntaggedToJSPrimitiveOp, ConvertWordToSmiOrDeoptOp, DeadOp, DebugBreakOp, DebugPrintOp, DeoptimizeIfOp,
    DeoptimizeOp, DidntThrowOp, DoubleArrayMinMaxOp, EnsureWritableFastElementsOp, ExternConvertAnyOp, FastApiCallOp,
    FindOrderedHashEntryOp, Float64SameValueOp, FloatBinopOp, FloatIsOp, FloatUnaryOp, FrameConstantOp, FrameStateOp,
    GenericBinopOp, GenericUnopOp, GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, GotoOp, IsNullOp,
    IsRootConstantOp, JSStackCheckOp, LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp,
    LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp,
    LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp,
    MemoryBarrierOp, MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp, NewArrayOp, NewConsStringOp, NullOp,
    ObjectIsNumericValueOp, ObjectIsOp, OsrValueOp, OverflowCheckedBinopOp, OverflowCheckedUnaryOp, ParameterOp,
    PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp, ProjectionOp, RetainOp, ReturnOp,
    RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SelectOp, SetContinuationPreservedEmbedderDataOp,
    SetStackPointerOp, ShiftOp, Simd128BinopOp, Simd128ConstantOp, Simd128ExtractLaneOp, Simd128LaneMemoryOp,
    Simd128LoadPairDeinterleaveOp, Simd128LoadTransformOp, Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReplaceLaneOp,
    Simd128ShiftOp, Simd128ShuffleOp, Simd128SplatOp, Simd128TernaryOp, Simd128TestOp, Simd128UnaryOp, Simd256BinopOp,
    Simd256ConstantOp, Simd256Extract128LaneOp, Simd256LoadTransformOp, Simd256PermqOp, Simd256ShiftOp, Simd256ShufdOp,
    Simd256ShufpsOp, Simd256SplatOp, Simd256TernaryOp, Simd256UnaryOp, Simd256UnpackOp, SimdPack128To256Op,
    StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp, StoreDataViewElementOp, StoreMessageOp, StoreOp,
    StoreTypedElementOp, StringAsWtf16Op, StringAtOp, StringComparisonOp, StringConcatOp, StringFromCodePointAtOp,
    StringIndexOfOp, StringLengthOp, StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp,
    StringPrepareForGetCodeUnitOp, StringSliceOp, StringSubstringOp, StringToCaseIntlOp, StructAtomicRMWOp,
    StructGetOp, StructSetOp, SwitchOp, TaggedBitcastOp, TailCallOp, ToNumberOrNumericOp,
    TransitionAndStoreArrayElementOp, TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp,
    TruncateJSPrimitiveToUntaggedOp, TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TypedArrayLengthOp,
    UnreachableOp, WasmAllocateArrayOp, WasmAllocateStructOp, WasmFXArgBufferOp, WasmIncCoverageCounterOp,
    WasmRefFuncOp, WasmStackCheckOp, WasmTrapOp, WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp,
    WeakCollectionGetOp, Word32PairBinopOp, Word64Add3Op, Word64AddSub128BinopOp, Word64MulWideOp,
    WordBinopDeoptOnOverflowOp, WordBinopOp, WordUnaryOp,
};
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAbortCSADcheckContinuation_2, ReduceAllocateContinuation_2, ReduceAnyConvertExternContinuation_2,
    ReduceArgumentsLengthContinuation_2, ReduceArrayAtomicRMWContinuation_2, ReduceArrayGetContinuation_2,
    ReduceArrayLengthContinuation_2, ReduceArraySetContinuation_2, ReduceAssertNotNullContinuation_2,
    ReduceAssumeMapContinuation_2, ReduceAtomicRMWContinuation_2, ReduceAtomicWord32PairContinuation_2,
    ReduceBigIntBinopContinuation_2, ReduceBigIntComparisonContinuation_2, ReduceBigIntUnaryContinuation_2,
    ReduceBitcastWord32PairToFloat64Continuation_2, ReduceCallContinuation_2, ReduceCatchBlockBeginContinuation_2,
    ReduceChangeContinuation_2, ReduceChangeOrDeoptContinuation_2, ReduceCheckEqualsInternalizedStringContinuation_2,
    ReduceCheckExceptionContinuation_2, ReduceCheckHomomorphicContinuation_2, ReduceCheckMaglevTypeContinuation_2,
    ReduceCheckMapsContinuation_2, ReduceCheckTurboshaftTypeOfContinuation_2, ReduceCheckedClosureContinuation_2,
    ReduceCommentContinuation_2, ReduceCompareMapsContinuation_2, ReduceComparisonContinuation_2,
    ReduceConstantContinuation_2, ReduceConvertContinuation_2, ReduceConvertJSPrimitiveToObjectContinuation_2,
    ReduceConvertJSPrimitiveToUntaggedContinuation_2, ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2,
    ReduceConvertUntaggedToJSPrimitiveContinuation_2, ReduceConvertWordToSmiOrDeoptContinuation_2,
    ReduceDeadContinuation_2, ReduceDebugBreakContinuation_2, ReduceDebugPrintContinuation_2,
    ReduceDeoptimizeContinuation_2, ReduceDeoptimizeIfContinuation_2, ReduceDidntThrowContinuation_2,
    ReduceDoubleArrayMinMaxContinuation_2, ReduceEnsureWritableFastElementsContinuation_2,
    ReduceExternConvertAnyContinuation_2, ReduceFastApiCallContinuation_2, ReduceFindOrderedHashEntryContinuation_2,
    ReduceFloat64SameValueContinuation_2, ReduceFloatBinopContinuation_2, ReduceFloatIsContinuation_2,
    ReduceFloatUnaryContinuation_2, ReduceFrameConstantContinuation_2, ReduceFrameStateContinuation_2,
    ReduceGenericBinopContinuation_2, ReduceGenericUnopContinuation_2,
    ReduceGetContinuationPreservedEmbedderDataContinuation_2, ReduceGlobalGetContinuation_2,
    ReduceGlobalSetContinuation_2, ReduceIsNullContinuation_2, ReduceIsRootConstantContinuation_2,
    ReduceJSStackCheckContinuation_2, ReduceLoadContinuation_2, ReduceLoadDataViewElementContinuation_2,
    ReduceLoadDictionaryFieldContinuation_2, ReduceLoadExternalPointerContinuation_2,
    ReduceLoadFieldByIndexContinuation_2, ReduceLoadMessageContinuation_2, ReduceLoadRootRegisterContinuation_2,
    ReduceLoadStackArgumentContinuation_2, ReduceLoadStackPointerContinuation_2,
    ReduceLoadTrustedPointerContinuation_2, ReduceLoadTypedElementContinuation_2,
    ReduceMajorGCForCompilerTestingContinuation_2, ReduceMakeTupleContinuation_2,
    ReduceMaybeGrowFastElementsContinuation_2, ReduceMemoryBarrierContinuation_2, ReduceMemoryCopyContinuation_2,
    ReduceMemoryFillContinuation_2, ReduceNewArgumentsElementsContinuation_2, ReduceNewArrayContinuation_2,
    ReduceNewConsStringContinuation_2, ReduceNullContinuation_2, ReduceObjectIsContinuation_2,
    ReduceObjectIsNumericValueContinuation_2, ReduceOsrValueContinuation_2, ReduceOverflowCheckedBinopContinuation_2,
    ReduceOverflowCheckedUnaryContinuation_2, ReduceParameterContinuation_2, ReducePauseContinuation_2,
    ReducePendingLoopPhiContinuation_2, ReducePhiContinuation_2, ReducePrepareForLoopContinuation_2,
    ReduceProcessWasmArgumentContinuation_2, ReduceProjectionContinuation_2, ReduceRetainContinuation_2,
    ReduceReturnContinuation_2, ReduceRootConstantContinuation_2, ReduceRttCanonContinuation_2,
    ReduceRuntimeAbortContinuation_2, ReduceSameValueContinuation_2, ReduceSelectContinuation_2,
    ReduceSetContinuationPreservedEmbedderDataContinuation_2, ReduceSetStackPointerContinuation_2,
    ReduceShiftContinuation_2, ReduceSimd128BinopContinuation_2, ReduceSimd128ConstantContinuation_2,
    ReduceSimd128ExtractLaneContinuation_2, ReduceSimd128LaneMemoryContinuation_2,
    ReduceSimd128LoadPairDeinterleaveContinuation_2, ReduceSimd128LoadTransformContinuation_2,
    ReduceSimd128MoveLaneContinuation_2, ReduceSimd128ReduceContinuation_2, ReduceSimd128ReplaceLaneContinuation_2,
    ReduceSimd128ShiftContinuation_2, ReduceSimd128ShuffleContinuation_2, ReduceSimd128SplatContinuation_2,
    ReduceSimd128TernaryContinuation_2, ReduceSimd128TestContinuation_2, ReduceSimd128UnaryContinuation_2,
    ReduceSimd256BinopContinuation_2, ReduceSimd256ConstantContinuation_2, ReduceSimd256Extract128LaneContinuation_2,
    ReduceSimd256LoadTransformContinuation_2, ReduceSimd256PermqContinuation_2, ReduceSimd256ShiftContinuation_2,
    ReduceSimd256ShufdContinuation_2, ReduceSimd256ShufpsContinuation_2, ReduceSimd256SplatContinuation_2,
    ReduceSimd256TernaryContinuation_2, ReduceSimd256UnaryContinuation_2, ReduceSimd256UnpackContinuation_2,
    ReduceSimdPack128To256Continuation_2, ReduceStackPointerGreaterThanContinuation_2, ReduceStackSlotContinuation_2,
    ReduceStaticAssertContinuation_2, ReduceStoreContinuation_2, ReduceStoreDataViewElementContinuation_2,
    ReduceStoreMessageContinuation_2, ReduceStoreTypedElementContinuation_2, ReduceStringAsWtf16Continuation_2,
    ReduceStringAtContinuation_2, ReduceStringComparisonContinuation_2, ReduceStringConcatContinuation_2,
    ReduceStringFromCodePointAtContinuation_2, ReduceStringIndexOfContinuation_2, ReduceStringLengthContinuation_2,
    ReduceStringLocaleCompareIntlContinuation_2, ReduceStringOrOddballStrictEqualContinuation_2,
    ReduceStringPrepareForGetCodeUnitContinuation_2, ReduceStringSliceContinuation_2,
    ReduceStringSubstringContinuation_2, ReduceStringToCaseIntlContinuation_2, ReduceStructAtomicRMWContinuation_2,
    ReduceStructGetContinuation_2, ReduceStructSetContinuation_2, ReduceSwitchContinuation_2,
    ReduceTaggedBitcastContinuation_2, ReduceTailCallContinuation_2, ReduceToNumberOrNumericContinuation_2,
    ReduceTransitionAndStoreArrayElementContinuation_2, ReduceTransitionElementsKindContinuation_2,
    ReduceTransitionElementsKindOrCheckMapContinuation_2, ReduceTrapIfContinuation_2,
    ReduceTruncateJSPrimitiveToUntaggedContinuation_2, ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2,
    ReduceTryChangeContinuation_2, ReduceTypedArrayLengthContinuation_2, ReduceUnreachableContinuation_2,
    ReduceWasmAllocateArrayContinuation_2, ReduceWasmAllocateStructContinuation_2, ReduceWasmFXArgBufferContinuation_2,
    ReduceWasmIncCoverageCounterContinuation_2, ReduceWasmRefFuncContinuation_2, ReduceWasmStackCheckContinuation_2,
    ReduceWasmTrapContinuation_2, ReduceWasmTypeAnnotationContinuation_2, ReduceWasmTypeCastContinuation_2,
    ReduceWasmTypeCheckContinuation_2, ReduceWeakCollectionGetContinuation_2, ReduceWord32PairBinopContinuation_2,
    ReduceWord64Add3Continuation_2, ReduceWord64AddSub128BinopContinuation_2, ReduceWord64MulWideContinuation_2,
    ReduceWordBinopContinuation_2, ReduceWordBinopDeoptOnOverflowContinuation_2, ReduceWordUnaryContinuation_2,
    UniformReducerAdapter,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerDeadCodeEliminationReducer;
use rt::{Place as _, Ptr, Text as _};

impl DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn construct(&self) {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::construct(self);
        self.m().liveness =
            optional::<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>::new();
        self.branch_rewrite_targets.construct(
            self.asm::<AssemblerDeadCodeEliminationReducer>().phase_zone(),
            self.asm::<AssemblerDeadCodeEliminationReducer>().input_graph(),
        );
        self.analyzer.construct(
            self.asm::<AssemblerDeadCodeEliminationReducer>().modifiable_input_graph(),
            self.asm::<AssemblerDeadCodeEliminationReducer>().phase_zone(),
        );
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(&self, ig_index: V<None_>, branch: Ptr<BranchOp>) -> V<None_> {
        if self.try_rewrite_branch(ig_index.base) {
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::reduce_input_graph_branch_dead_code_elimination_reducer(self, ig_index.base, branch))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_goto(&self, ig_index: V<None_>, gto: Ptr<GotoOp>) -> V<None_> {
        if self.try_rewrite_branch(ig_index.base) {
            return V::new();
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::reduce_input_graph_goto_2::<AssemblerDeadCodeEliminationReducer, List1, DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>>(self, ig_index.base, gto))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation(&self, ig_index: OpIndex, op: Ptr<AbortCSADcheckOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAbortCSADcheckContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_allocate_op(&self, ig_index: OpIndex, op: Ptr<AllocateOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAllocateContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_any_convert_extern_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<AnyConvertExternOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAnyConvertExternContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_arguments_length_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ArgumentsLengthOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceArgumentsLengthContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_atomic_rmw_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ArrayAtomicRMWOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceArrayAtomicRMWContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_get_op(&self, ig_index: OpIndex, op: Ptr<ArrayGetOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceArrayGetContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_length_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ArrayLengthOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceArrayLengthContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_set_op(&self, ig_index: OpIndex, op: Ptr<ArraySetOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceArraySetContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assert_not_null_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<AssertNotNullOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAssertNotNullContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assume_map_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<AssumeMapOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAssumeMapContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_rmw_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<AtomicRMWOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAtomicRMWContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_word32_pair_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<AtomicWord32PairOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAtomicWord32PairContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_binop_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<BigIntBinopOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceBigIntBinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_comparison_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<BigIntComparisonOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceBigIntComparisonContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_unary_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<BigIntUnaryOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceBigIntUnaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bitcast_word32_pair_to_float64_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<BitcastWord32PairToFloat64Op>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceBitcastWord32PairToFloat64Continuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_call_op(&self, ig_index: OpIndex, op: Ptr<CallOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCallContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_catch_block_begin_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<CatchBlockBeginOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCatchBlockBeginContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_op(&self, ig_index: OpIndex, op: Ptr<ChangeOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceChangeContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_or_deopt_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ChangeOrDeoptOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceChangeOrDeoptContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_equals_internalized_string_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckEqualsInternalizedStringOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckEqualsInternalizedStringContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_exception_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckExceptionOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckExceptionContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_homomorphic_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckHomomorphicOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckHomomorphicContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maglev_type_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckMaglevTypeOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckMaglevTypeContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maps_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckMapsOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckMapsContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_turboshaft_type_of_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckTurboshaftTypeOfOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckTurboshaftTypeOfContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_checked_closure_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckedClosureOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckedClosureContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comment_op(&self, ig_index: OpIndex, op: Ptr<CommentOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCommentContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_compare_maps_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<CompareMapsOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCompareMapsContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comparison_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ComparisonOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceComparisonContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_constant_op(&self, ig_index: OpIndex, op: Ptr<ConstantOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConstantContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_object_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ConvertJSPrimitiveToObjectOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConvertJSPrimitiveToObjectContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ConvertJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConvertJSPrimitiveToUntaggedContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_or_deopt_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_op(&self, ig_index: OpIndex, op: Ptr<ConvertOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConvertContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_untagged_to_js_primitive_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ConvertUntaggedToJSPrimitiveOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConvertUntaggedToJSPrimitiveContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_word_to_smi_or_deopt_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ConvertWordToSmiOrDeoptOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConvertWordToSmiOrDeoptContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_dead_op(&self, ig_index: OpIndex, op: Ptr<DeadOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDeadContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_break_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<DebugBreakOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDebugBreakContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_print_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<DebugPrintOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDebugPrintContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_if_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDeoptimizeIfContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<DeoptimizeOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDeoptimizeContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_didnt_throw_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<DidntThrowOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDidntThrowContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_double_array_min_max_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<DoubleArrayMinMaxOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDoubleArrayMinMaxContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_ensure_writable_fast_elements_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<EnsureWritableFastElementsOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceEnsureWritableFastElementsContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_extern_convert_any_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ExternConvertAnyOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceExternConvertAnyContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_fast_api_call_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<FastApiCallOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFastApiCallContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_find_ordered_hash_entry_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<FindOrderedHashEntryOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFindOrderedHashEntryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float64_same_value_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Float64SameValueOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFloat64SameValueContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_binop_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<FloatBinopOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFloatBinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_is_op(&self, ig_index: OpIndex, op: Ptr<FloatIsOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFloatIsContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_unary_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<FloatUnaryOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFloatUnaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_constant_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<FrameConstantOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFrameConstantContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_state_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<FrameStateOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFrameStateContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_generic_binop_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<GenericBinopOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceGenericBinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_generic_unop_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<GenericUnopOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceGenericUnopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_get_continuation_preserved_embedder_data_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<GetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceGetContinuationPreservedEmbedderDataContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_get_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<GlobalGetOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceGlobalGetContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_set_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<GlobalSetOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceGlobalSetContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_null_op(&self, ig_index: OpIndex, op: Ptr<IsNullOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceIsNullContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_root_constant_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<IsRootConstantOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceIsRootConstantContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_js_stack_check_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<JSStackCheckOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceJSStackCheckContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_data_view_element_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadDataViewElementOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadDataViewElementContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_dictionary_field_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadDictionaryFieldOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadDictionaryFieldContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_external_pointer_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadExternalPointerOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadExternalPointerContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_field_by_index_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadFieldByIndexOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadFieldByIndexContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_message_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadMessageOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadMessageContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_op(&self, ig_index: OpIndex, op: Ptr<LoadOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_root_register_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadRootRegisterOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadRootRegisterContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_argument_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadStackArgumentOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadStackArgumentContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_pointer_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadStackPointerOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadStackPointerContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_trusted_pointer_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadTrustedPointerOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadTrustedPointerContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_typed_element_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadTypedElementOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadTypedElementContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_major_gc_for_compiler_testing_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<MajorGCForCompilerTestingOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceMajorGCForCompilerTestingContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_make_tuple_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<MakeTupleOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceMakeTupleContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_maybe_grow_fast_elements_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<MaybeGrowFastElementsOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceMaybeGrowFastElementsContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_barrier_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<MemoryBarrierOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceMemoryBarrierContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_copy_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<MemoryCopyOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceMemoryCopyContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_fill_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<MemoryFillOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceMemoryFillContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_arguments_elements_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<NewArgumentsElementsOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceNewArgumentsElementsContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_array_op(&self, ig_index: OpIndex, op: Ptr<NewArrayOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceNewArrayContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_cons_string_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<NewConsStringOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceNewConsStringContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_null_op(&self, ig_index: OpIndex, op: Ptr<NullOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceNullContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_numeric_value_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ObjectIsNumericValueOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceObjectIsNumericValueContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_op(&self, ig_index: OpIndex, op: Ptr<ObjectIsOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceObjectIsContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_osr_value_op(&self, ig_index: OpIndex, op: Ptr<OsrValueOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceOsrValueContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_binop_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<OverflowCheckedBinopOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceOverflowCheckedBinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_unary_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<OverflowCheckedUnaryOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceOverflowCheckedUnaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_parameter_op(&self, ig_index: OpIndex, op: Ptr<ParameterOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceParameterContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_pause_op(&self, ig_index: OpIndex, op: Ptr<PauseOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReducePauseContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_pending_loop_phi_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<PendingLoopPhiOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReducePendingLoopPhiContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_phi_op(&self, ig_index: OpIndex, op: Ptr<PhiOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReducePhiContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_prepare_for_loop_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<PrepareForLoopOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReducePrepareForLoopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_process_wasm_argument_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ProcessWasmArgumentOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceProcessWasmArgumentContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_projection_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ProjectionOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceProjectionContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_retain_op(&self, ig_index: OpIndex, op: Ptr<RetainOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceRetainContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_return_op(&self, ig_index: OpIndex, op: Ptr<ReturnOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceReturnContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_root_constant_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<RootConstantOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceRootConstantContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_rtt_canon_op(&self, ig_index: OpIndex, op: Ptr<RttCanonOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceRttCanonContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_runtime_abort_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<RuntimeAbortOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceRuntimeAbortContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_same_value_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<SameValueOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSameValueContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_op(&self, ig_index: OpIndex, op: Ptr<SelectOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSelectContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_continuation_preserved_embedder_data_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<SetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSetContinuationPreservedEmbedderDataContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_stack_pointer_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<SetStackPointerOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSetStackPointerContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_shift_op(&self, ig_index: OpIndex, op: Ptr<ShiftOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceShiftContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_binop_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128BinopOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128BinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_constant_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128ConstantOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128ConstantContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_extract_lane_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128ExtractLaneOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128ExtractLaneContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_lane_memory_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128LaneMemoryOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128LaneMemoryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_pair_deinterleave_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128LoadPairDeinterleaveOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128LoadPairDeinterleaveContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_transform_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128LoadTransformOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128LoadTransformContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_move_lane_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128MoveLaneOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128MoveLaneContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_reduce_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128ReduceOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128ReduceContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_replace_lane_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128ReplaceLaneOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128ReplaceLaneContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shift_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128ShiftOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128ShiftContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shuffle_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128ShuffleOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128ShuffleContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_splat_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128SplatOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128SplatContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_ternary_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128TernaryOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128TernaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_test_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128TestOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128TestContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_unary_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128UnaryOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128UnaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_binop_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256BinopOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256BinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_constant_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256ConstantOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256ConstantContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_extract128_lane_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256Extract128LaneOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256Extract128LaneContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_load_transform_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256LoadTransformOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256LoadTransformContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_permq_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256PermqOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256PermqContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shift_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256ShiftOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256ShiftContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufd_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256ShufdOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256ShufdContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufps_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256ShufpsOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256ShufpsContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_splat_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256SplatOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256SplatContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_ternary_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256TernaryOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256TernaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unary_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256UnaryOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256UnaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unpack_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256UnpackOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256UnpackContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd_pack128_to256_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<SimdPack128To256Op>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimdPack128To256Continuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_pointer_greater_than_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StackPointerGreaterThanOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStackPointerGreaterThanContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_slot_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StackSlotOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStackSlotContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_static_assert_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StaticAssertOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStaticAssertContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_data_view_element_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StoreDataViewElementOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStoreDataViewElementContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_message_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StoreMessageOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStoreMessageContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_op(&self, ig_index: OpIndex, op: Ptr<StoreOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStoreContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_typed_element_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StoreTypedElementOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStoreTypedElementContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_as_wtf16_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringAsWtf16Op>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringAsWtf16Continuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_at_op(&self, ig_index: OpIndex, op: Ptr<StringAtOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringAtContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_comparison_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringComparisonOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringComparisonContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_concat_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringConcatOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringConcatContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_from_code_point_at_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringFromCodePointAtOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringFromCodePointAtContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_index_of_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringIndexOfOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringIndexOfContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_length_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringLengthOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringLengthContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_locale_compare_intl_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringLocaleCompareIntlOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringLocaleCompareIntlContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_or_oddball_strict_equal_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringOrOddballStrictEqualOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringOrOddballStrictEqualContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_prepare_for_get_code_unit_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringPrepareForGetCodeUnitOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringPrepareForGetCodeUnitContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_slice_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringSliceOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringSliceContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_substring_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringSubstringOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringSubstringContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_to_case_intl_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringToCaseIntlOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringToCaseIntlContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_atomic_rmw_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StructAtomicRMWOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStructAtomicRMWContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_get_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StructGetOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStructGetContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_set_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StructSetOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStructSetContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_switch_op(&self, ig_index: OpIndex, op: Ptr<SwitchOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSwitchContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tagged_bitcast_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<TaggedBitcastOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTaggedBitcastContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tail_call_op(&self, ig_index: OpIndex, op: Ptr<TailCallOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTailCallContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_to_number_or_numeric_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<ToNumberOrNumericOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceToNumberOrNumericContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_and_store_array_element_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<TransitionAndStoreArrayElementOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTransitionAndStoreArrayElementContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<TransitionElementsKindOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTransitionElementsKindContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_or_check_map_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<TransitionElementsKindOrCheckMapOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTransitionElementsKindOrCheckMapContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_trap_if_op(&self, ig_index: OpIndex, op: Ptr<TrapIfOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTrapIfContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_untagged_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<TruncateJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTruncateJSPrimitiveToUntaggedContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_word32_or_deopt_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<TruncateJSPrimitiveToWord32OrDeoptOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_try_change_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<TryChangeOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTryChangeContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_typed_array_length_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<TypedArrayLengthOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTypedArrayLengthContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_unreachable_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<UnreachableOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceUnreachableContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_array_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmAllocateArrayOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmAllocateArrayContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_struct_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmAllocateStructOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmAllocateStructContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_fx_arg_buffer_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmFXArgBufferOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmFXArgBufferContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_inc_coverage_counter_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmIncCoverageCounterOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmIncCoverageCounterContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_ref_func_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmRefFuncOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmRefFuncContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_stack_check_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmStackCheckOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmStackCheckContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_trap_op(&self, ig_index: OpIndex, op: Ptr<WasmTrapOp>) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmTrapContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_annotation_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmTypeAnnotationOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmTypeAnnotationContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_cast_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmTypeCastOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmTypeCastContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_check_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmTypeCheckOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmTypeCheckContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_weak_collection_get_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<WeakCollectionGetOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWeakCollectionGetContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word32_pair_binop_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Word32PairBinopOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWord32PairBinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add3_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Word64Add3Op>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWord64Add3Continuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add_sub128_binop_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Word64AddSub128BinopOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWord64AddSub128BinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_mul_wide_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<Word64MulWideOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWord64MulWideContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_deopt_on_overflow_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<WordBinopDeoptOnOverflowOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWordBinopDeoptOnOverflowContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<WordBinopOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWordBinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_graph_visitor(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_unary_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<WordUnaryOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWordUnaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn try_rewrite_branch(&self, index: OpIndex) -> bool {
        let mut goto_target = Ptr::<BlockIndex>::null();
        if self.branch_rewrite_targets.contains(index, goto_target.p()) {
            rt::base_after!(
                self.asm::<AssemblerDeadCodeEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor
            )
            .goto(
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducer>(),
                    AssemblerData,
                    GraphVisitor<
                        DeadCodeEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
                        >,
                    >
                )
                .map_to_new_graph(
                    self.asm::<AssemblerDeadCodeEliminationReducer>().input_graph().get_block_index(*goto_target),
                ),
            );
            return true;
        }
        false
    }
}
