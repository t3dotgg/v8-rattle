// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dead-code-elimination-reducer.h

use crate::src::compiler::turboshaft::dead_code_elimination_reducer::{DeadCodeAnalysis, OperationState};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V_None_};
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
    Simd256ConstantOp, Simd256Extract128LaneOp, Simd256LoadTransformOp, Simd256ShiftOp, Simd256ShufdOp,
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
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable_Liveness, SparseOpIndexSideTable_BlockIndex};
use crate::src::copies::lib::__optional::optional::optional_FixedOpIndexSidetable_Liveness;
use crate::src::copies::lib::__utility::pair::pair_ddc6;
use crate::src::copies::lib::tuple::{tie_a287, tuple_98a2};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_9421, Assembler_GraphVisitor_1320, EmitProjectionReducer_6aec,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::copying_phase::GraphVisitor_a699;
use crate::test_::unittests::copies::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_033b, UniformReducerAdapter_ca78,
    UniformReducerAdapter_ca78_ReduceAbortCSADcheckContinuation, UniformReducerAdapter_ca78_ReduceAllocateContinuation,
    UniformReducerAdapter_ca78_ReduceAnyConvertExternContinuation,
    UniformReducerAdapter_ca78_ReduceArgumentsLengthContinuation,
    UniformReducerAdapter_ca78_ReduceArrayAtomicRMWContinuation, UniformReducerAdapter_ca78_ReduceArrayGetContinuation,
    UniformReducerAdapter_ca78_ReduceArrayLengthContinuation, UniformReducerAdapter_ca78_ReduceArraySetContinuation,
    UniformReducerAdapter_ca78_ReduceAssertNotNullContinuation, UniformReducerAdapter_ca78_ReduceAssumeMapContinuation,
    UniformReducerAdapter_ca78_ReduceAtomicRMWContinuation,
    UniformReducerAdapter_ca78_ReduceAtomicWord32PairContinuation,
    UniformReducerAdapter_ca78_ReduceBigIntBinopContinuation,
    UniformReducerAdapter_ca78_ReduceBigIntComparisonContinuation,
    UniformReducerAdapter_ca78_ReduceBigIntUnaryContinuation,
    UniformReducerAdapter_ca78_ReduceBitcastWord32PairToFloat64Continuation,
    UniformReducerAdapter_ca78_ReduceCallContinuation, UniformReducerAdapter_ca78_ReduceCatchBlockBeginContinuation,
    UniformReducerAdapter_ca78_ReduceChangeContinuation, UniformReducerAdapter_ca78_ReduceChangeOrDeoptContinuation,
    UniformReducerAdapter_ca78_ReduceCheckEqualsInternalizedStringContinuation,
    UniformReducerAdapter_ca78_ReduceCheckExceptionContinuation,
    UniformReducerAdapter_ca78_ReduceCheckHomomorphicContinuation,
    UniformReducerAdapter_ca78_ReduceCheckMaglevTypeContinuation,
    UniformReducerAdapter_ca78_ReduceCheckMapsContinuation,
    UniformReducerAdapter_ca78_ReduceCheckTurboshaftTypeOfContinuation,
    UniformReducerAdapter_ca78_ReduceCheckedClosureContinuation, UniformReducerAdapter_ca78_ReduceCommentContinuation,
    UniformReducerAdapter_ca78_ReduceCompareMapsContinuation, UniformReducerAdapter_ca78_ReduceComparisonContinuation,
    UniformReducerAdapter_ca78_ReduceConstantContinuation, UniformReducerAdapter_ca78_ReduceConvertContinuation,
    UniformReducerAdapter_ca78_ReduceConvertJSPrimitiveToObjectContinuation,
    UniformReducerAdapter_ca78_ReduceConvertJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_ca78_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation,
    UniformReducerAdapter_ca78_ReduceConvertUntaggedToJSPrimitiveContinuation,
    UniformReducerAdapter_ca78_ReduceConvertWordToSmiOrDeoptContinuation,
    UniformReducerAdapter_ca78_ReduceDeadContinuation, UniformReducerAdapter_ca78_ReduceDebugBreakContinuation,
    UniformReducerAdapter_ca78_ReduceDebugPrintContinuation, UniformReducerAdapter_ca78_ReduceDeoptimizeContinuation,
    UniformReducerAdapter_ca78_ReduceDeoptimizeIfContinuation, UniformReducerAdapter_ca78_ReduceDidntThrowContinuation,
    UniformReducerAdapter_ca78_ReduceDoubleArrayMinMaxContinuation,
    UniformReducerAdapter_ca78_ReduceEnsureWritableFastElementsContinuation,
    UniformReducerAdapter_ca78_ReduceExternConvertAnyContinuation,
    UniformReducerAdapter_ca78_ReduceFastApiCallContinuation,
    UniformReducerAdapter_ca78_ReduceFindOrderedHashEntryContinuation,
    UniformReducerAdapter_ca78_ReduceFloat64SameValueContinuation,
    UniformReducerAdapter_ca78_ReduceFloatBinopContinuation, UniformReducerAdapter_ca78_ReduceFloatIsContinuation,
    UniformReducerAdapter_ca78_ReduceFloatUnaryContinuation,
    UniformReducerAdapter_ca78_ReduceFrameConstantContinuation,
    UniformReducerAdapter_ca78_ReduceFrameStateContinuation, UniformReducerAdapter_ca78_ReduceGenericBinopContinuation,
    UniformReducerAdapter_ca78_ReduceGenericUnopContinuation,
    UniformReducerAdapter_ca78_ReduceGetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_ca78_ReduceGlobalGetContinuation, UniformReducerAdapter_ca78_ReduceGlobalSetContinuation,
    UniformReducerAdapter_ca78_ReduceIsNullContinuation, UniformReducerAdapter_ca78_ReduceIsRootConstantContinuation,
    UniformReducerAdapter_ca78_ReduceJSStackCheckContinuation, UniformReducerAdapter_ca78_ReduceLoadContinuation,
    UniformReducerAdapter_ca78_ReduceLoadDataViewElementContinuation,
    UniformReducerAdapter_ca78_ReduceLoadDictionaryFieldContinuation,
    UniformReducerAdapter_ca78_ReduceLoadExternalPointerContinuation,
    UniformReducerAdapter_ca78_ReduceLoadFieldByIndexContinuation,
    UniformReducerAdapter_ca78_ReduceLoadMessageContinuation,
    UniformReducerAdapter_ca78_ReduceLoadRootRegisterContinuation,
    UniformReducerAdapter_ca78_ReduceLoadStackArgumentContinuation,
    UniformReducerAdapter_ca78_ReduceLoadStackPointerContinuation,
    UniformReducerAdapter_ca78_ReduceLoadTrustedPointerContinuation,
    UniformReducerAdapter_ca78_ReduceLoadTypedElementContinuation,
    UniformReducerAdapter_ca78_ReduceMajorGCForCompilerTestingContinuation,
    UniformReducerAdapter_ca78_ReduceMakeTupleContinuation,
    UniformReducerAdapter_ca78_ReduceMaybeGrowFastElementsContinuation,
    UniformReducerAdapter_ca78_ReduceMemoryBarrierContinuation,
    UniformReducerAdapter_ca78_ReduceMemoryCopyContinuation, UniformReducerAdapter_ca78_ReduceMemoryFillContinuation,
    UniformReducerAdapter_ca78_ReduceNewArgumentsElementsContinuation,
    UniformReducerAdapter_ca78_ReduceNewArrayContinuation, UniformReducerAdapter_ca78_ReduceNewConsStringContinuation,
    UniformReducerAdapter_ca78_ReduceNullContinuation, UniformReducerAdapter_ca78_ReduceObjectIsContinuation,
    UniformReducerAdapter_ca78_ReduceObjectIsNumericValueContinuation,
    UniformReducerAdapter_ca78_ReduceOsrValueContinuation,
    UniformReducerAdapter_ca78_ReduceOverflowCheckedBinopContinuation,
    UniformReducerAdapter_ca78_ReduceOverflowCheckedUnaryContinuation,
    UniformReducerAdapter_ca78_ReduceParameterContinuation, UniformReducerAdapter_ca78_ReducePauseContinuation,
    UniformReducerAdapter_ca78_ReducePendingLoopPhiContinuation, UniformReducerAdapter_ca78_ReducePhiContinuation,
    UniformReducerAdapter_ca78_ReducePrepareForLoopContinuation,
    UniformReducerAdapter_ca78_ReduceProcessWasmArgumentContinuation,
    UniformReducerAdapter_ca78_ReduceProjectionContinuation, UniformReducerAdapter_ca78_ReduceRetainContinuation,
    UniformReducerAdapter_ca78_ReduceReturnContinuation, UniformReducerAdapter_ca78_ReduceRootConstantContinuation,
    UniformReducerAdapter_ca78_ReduceRttCanonContinuation, UniformReducerAdapter_ca78_ReduceRuntimeAbortContinuation,
    UniformReducerAdapter_ca78_ReduceSameValueContinuation, UniformReducerAdapter_ca78_ReduceSelectContinuation,
    UniformReducerAdapter_ca78_ReduceSetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_ca78_ReduceSetStackPointerContinuation, UniformReducerAdapter_ca78_ReduceShiftContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128BinopContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128ConstantContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128ExtractLaneContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128LaneMemoryContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128LoadPairDeinterleaveContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128LoadTransformContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128MoveLaneContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128ReduceContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128ReplaceLaneContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128ShiftContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128ShuffleContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128SplatContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128TernaryContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128TestContinuation,
    UniformReducerAdapter_ca78_ReduceSimd128UnaryContinuation,
    UniformReducerAdapter_ca78_ReduceSimd256BinopContinuation,
    UniformReducerAdapter_ca78_ReduceSimd256ConstantContinuation,
    UniformReducerAdapter_ca78_ReduceSimd256Extract128LaneContinuation,
    UniformReducerAdapter_ca78_ReduceSimd256LoadTransformContinuation,
    UniformReducerAdapter_ca78_ReduceSimd256ShiftContinuation,
    UniformReducerAdapter_ca78_ReduceSimd256ShufdContinuation,
    UniformReducerAdapter_ca78_ReduceSimd256ShufpsContinuation,
    UniformReducerAdapter_ca78_ReduceSimd256SplatContinuation,
    UniformReducerAdapter_ca78_ReduceSimd256TernaryContinuation,
    UniformReducerAdapter_ca78_ReduceSimd256UnaryContinuation,
    UniformReducerAdapter_ca78_ReduceSimd256UnpackContinuation,
    UniformReducerAdapter_ca78_ReduceSimdPack128To256Continuation,
    UniformReducerAdapter_ca78_ReduceStackPointerGreaterThanContinuation,
    UniformReducerAdapter_ca78_ReduceStackSlotContinuation, UniformReducerAdapter_ca78_ReduceStaticAssertContinuation,
    UniformReducerAdapter_ca78_ReduceStoreContinuation,
    UniformReducerAdapter_ca78_ReduceStoreDataViewElementContinuation,
    UniformReducerAdapter_ca78_ReduceStoreMessageContinuation,
    UniformReducerAdapter_ca78_ReduceStoreTypedElementContinuation,
    UniformReducerAdapter_ca78_ReduceStringAsWtf16Continuation, UniformReducerAdapter_ca78_ReduceStringAtContinuation,
    UniformReducerAdapter_ca78_ReduceStringComparisonContinuation,
    UniformReducerAdapter_ca78_ReduceStringConcatContinuation,
    UniformReducerAdapter_ca78_ReduceStringFromCodePointAtContinuation,
    UniformReducerAdapter_ca78_ReduceStringIndexOfContinuation,
    UniformReducerAdapter_ca78_ReduceStringLengthContinuation,
    UniformReducerAdapter_ca78_ReduceStringLocaleCompareIntlContinuation,
    UniformReducerAdapter_ca78_ReduceStringOrOddballStrictEqualContinuation,
    UniformReducerAdapter_ca78_ReduceStringPrepareForGetCodeUnitContinuation,
    UniformReducerAdapter_ca78_ReduceStringSliceContinuation,
    UniformReducerAdapter_ca78_ReduceStringSubstringContinuation,
    UniformReducerAdapter_ca78_ReduceStringToCaseIntlContinuation,
    UniformReducerAdapter_ca78_ReduceStructAtomicRMWContinuation,
    UniformReducerAdapter_ca78_ReduceStructGetContinuation, UniformReducerAdapter_ca78_ReduceStructSetContinuation,
    UniformReducerAdapter_ca78_ReduceSwitchContinuation, UniformReducerAdapter_ca78_ReduceTaggedBitcastContinuation,
    UniformReducerAdapter_ca78_ReduceTailCallContinuation,
    UniformReducerAdapter_ca78_ReduceToNumberOrNumericContinuation,
    UniformReducerAdapter_ca78_ReduceTransitionAndStoreArrayElementContinuation,
    UniformReducerAdapter_ca78_ReduceTransitionElementsKindContinuation,
    UniformReducerAdapter_ca78_ReduceTransitionElementsKindOrCheckMapContinuation,
    UniformReducerAdapter_ca78_ReduceTrapIfContinuation,
    UniformReducerAdapter_ca78_ReduceTruncateJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_ca78_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation,
    UniformReducerAdapter_ca78_ReduceTryChangeContinuation,
    UniformReducerAdapter_ca78_ReduceTypedArrayLengthContinuation,
    UniformReducerAdapter_ca78_ReduceUnreachableContinuation,
    UniformReducerAdapter_ca78_ReduceWasmAllocateArrayContinuation,
    UniformReducerAdapter_ca78_ReduceWasmAllocateStructContinuation,
    UniformReducerAdapter_ca78_ReduceWasmFXArgBufferContinuation,
    UniformReducerAdapter_ca78_ReduceWasmIncCoverageCounterContinuation,
    UniformReducerAdapter_ca78_ReduceWasmRefFuncContinuation,
    UniformReducerAdapter_ca78_ReduceWasmStackCheckContinuation, UniformReducerAdapter_ca78_ReduceWasmTrapContinuation,
    UniformReducerAdapter_ca78_ReduceWasmTypeAnnotationContinuation,
    UniformReducerAdapter_ca78_ReduceWasmTypeCastContinuation,
    UniformReducerAdapter_ca78_ReduceWasmTypeCheckContinuation,
    UniformReducerAdapter_ca78_ReduceWeakCollectionGetContinuation,
    UniformReducerAdapter_ca78_ReduceWord32PairBinopContinuation,
    UniformReducerAdapter_ca78_ReduceWord64Add3Continuation,
    UniformReducerAdapter_ca78_ReduceWord64AddSub128BinopContinuation,
    UniformReducerAdapter_ca78_ReduceWord64MulWideContinuation, UniformReducerAdapter_ca78_ReduceWordBinopContinuation,
    UniformReducerAdapter_ca78_ReduceWordBinopDeoptOnOverflowContinuation,
    UniformReducerAdapter_ca78_ReduceWordUnaryContinuation,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationReducer_8db1 {
    pub base: UniformReducerAdapter_ca78,
    pub liveness_: optional_FixedOpIndexSidetable_Liveness,
    pub branch_rewrite_targets_: SparseOpIndexSideTable_BlockIndex,
    pub analyzer_: DeadCodeAnalysis,
}

impl DeadCodeEliminationReducer_8db1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UniformReducerAdapter_ca78::ctor(this as *mut UniformReducerAdapter_ca78);
        (*this).liveness_ = optional_FixedOpIndexSidetable_Liveness::new();
        SparseOpIndexSideTable_BlockIndex::ctor(
            &raw mut (*this).branch_rewrite_targets_,
            Assembler_GraphVisitor_1320::phase_zone(Self::Asm(this)),
            Assembler_GraphVisitor_1320::input_graph(Self::Asm(this)),
        );
        DeadCodeAnalysis::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_1320::modifiable_input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_1320::phase_zone(Self::Asm(this)),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeadCodeAnalysis::dtor(&raw mut (*this).analyzer_);
        SparseOpIndexSideTable_BlockIndex::dtor(&raw mut (*this).branch_rewrite_targets_);
        optional_FixedOpIndexSidetable_Liveness::dtor(&raw mut (*this).liveness_);
        UniformReducerAdapter_ca78::dtor(this as *mut UniformReducerAdapter_ca78);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_1320 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_1320
    }

    // DeadCodeElimination can change the control flow in somewhat unexpected ways
    // (ie, a block with a single predecessor in the input graph can end up with
    // multiple predecessors in the output graph), so we prevent the CopyingPhase
    // from automatically inlining blocks with a single predecessor when we run
    // the DeadCodeEliminationReducer.
    #[inline]
    pub unsafe fn CanAutoInlineBlocksWithSinglePredecessor(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        // TODO(nicohartmann@): We might want to make this a flag.
        {
            rt::temp!(t_1, pair_ddc6);
            DeadCodeAnalysis::Run_0(t_1.p(), &raw mut (*this).analyzer_);
            let a_2 = t_1.live();
            tuple_98a2::op_assign_eca1(
                &mut tie_a287(&raw mut (*this).liveness_, &raw mut (*this).branch_rewrite_targets_),
                a_2,
            )
        };
    }

    #[inline]
    pub unsafe fn ReduceInputGraphBranch(this: *mut Self, ig_index: V_None_, branch: *const BranchOp) -> V_None_ {
        if Self::TryRewriteBranch(this, ig_index.base) {
            return V_None_::Invalid();
        }
        V_None_::new_OpIndex(UniformReducerAdapter_033b::ReduceInputGraphBranch(
            this as *mut UniformReducerAdapter_033b,
            ig_index.base,
            branch,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphGoto(this: *mut Self, ig_index: V_None_, gto: *const GotoOp) -> V_None_ {
        if Self::TryRewriteBranch(this, ig_index.base) {
            return V_None_::new();
        }
        V_None_::new_OpIndex(UniformReducerAdapter_033b::ReduceInputGraphGoto(
            this as *mut UniformReducerAdapter_033b,
            ig_index.base,
            gto,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AbortCSADcheckOp_d775(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AbortCSADcheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceAbortCSADcheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceAbortCSADcheckContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AllocateOp_2191(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AllocateOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceAllocateContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceAllocateContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f1ac(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AnyConvertExternOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceAnyConvertExternContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceAnyConvertExternContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_48bf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArgumentsLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceArgumentsLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceArgumentsLengthContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayAtomicRMWOp_f71a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayAtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceArrayAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceArrayAtomicRMWContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayGetOp_22ce(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceArrayGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceArrayGetContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayLengthOp_cc4b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceArrayLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceArrayLengthContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArraySetOp_8690(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArraySetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceArraySetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceArraySetContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AssertNotNullOp_00c3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AssertNotNullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceAssertNotNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceAssertNotNullContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AssumeMapOp_770d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AssumeMapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceAssumeMapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceAssumeMapContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AtomicRMWOp_c809(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceAtomicRMWContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_39f7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AtomicWord32PairOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceAtomicWord32PairContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceAtomicWord32PairContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntBinopOp_df4c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceBigIntBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceBigIntBinopContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_dbdb(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceBigIntComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceBigIntComparisonContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntUnaryOp_4296(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceBigIntUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceBigIntUnaryContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b9e1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceBitcastWord32PairToFloat64Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceBitcastWord32PairToFloat64Continuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CallOp_ReduceCallContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceCallContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ff00(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CatchBlockBeginOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceCatchBlockBeginContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceCatchBlockBeginContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ChangeOp_3ba1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceChangeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceChangeContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ChangeOrDeoptOp_6247(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceChangeOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceChangeOrDeoptContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_2bd5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceCheckEqualsInternalizedStringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceCheckEqualsInternalizedStringContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckExceptionOp_0dc0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckExceptionOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceCheckExceptionContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceCheckExceptionContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_98fd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckHomomorphicOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceCheckHomomorphicContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceCheckHomomorphicContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e4ea(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckMaglevTypeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceCheckMaglevTypeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceCheckMaglevTypeContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckMapsOp_a49f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckMapsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceCheckMapsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceCheckMapsContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b200(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckTurboshaftTypeOfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceCheckTurboshaftTypeOfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceCheckTurboshaftTypeOfContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckedClosureOp_32fb(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckedClosureOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceCheckedClosureContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceCheckedClosureContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CommentOp_faf8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CommentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceCommentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceCommentContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CompareMapsOp_2e20(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CompareMapsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceCompareMapsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceCompareMapsContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ComparisonOp_0e4d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceComparisonContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ConstantOp_ab26(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceConstantContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_cc59(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceConvertJSPrimitiveToObjectContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceConvertJSPrimitiveToObjectContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0aab(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceConvertJSPrimitiveToUntaggedContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceConvertJSPrimitiveToUntaggedContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_96b7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ConvertOp_e22c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceConvertContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceConvertContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fd26(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceConvertUntaggedToJSPrimitiveContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceConvertUntaggedToJSPrimitiveContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3639(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceConvertWordToSmiOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceConvertWordToSmiOrDeoptContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeadOp_ReduceDeadContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeadOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceDeadContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceDeadContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DebugBreakOp_6b57(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DebugBreakOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceDebugBreakContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceDebugBreakContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DebugPrintOp_9de6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DebugPrintOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceDebugPrintContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceDebugPrintContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeIfOp_1f63(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeoptimizeIfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceDeoptimizeIfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceDeoptimizeIfContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeOp_56ef(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeoptimizeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceDeoptimizeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceDeoptimizeContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DidntThrowOp_138e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DidntThrowOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceDidntThrowContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceDidntThrowContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d383(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceDoubleArrayMinMaxContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceDoubleArrayMinMaxContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_800b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceEnsureWritableFastElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceEnsureWritableFastElementsContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6a7d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ExternConvertAnyOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceExternConvertAnyContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceExternConvertAnyContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FastApiCallOp_68f2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FastApiCallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceFastApiCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceFastApiCallContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0ed1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceFindOrderedHashEntryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceFindOrderedHashEntryContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b419(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Float64SameValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceFloat64SameValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceFloat64SameValueContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatBinopOp_b449(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceFloatBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceFloatBinopContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatIsOp_ad01(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatIsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceFloatIsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceFloatIsContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatUnaryOp_accf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceFloatUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceFloatUnaryContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameConstantOp_6317(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FrameConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceFrameConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceFrameConstantContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameStateOp_a970(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FrameStateOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceFrameStateContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceFrameStateContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericBinopOp_667d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GenericBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceGenericBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceGenericBinopContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericUnopOp_805c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GenericUnopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceGenericUnopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceGenericUnopContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1480(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceGetContinuationPreservedEmbedderDataContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceGetContinuationPreservedEmbedderDataContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GlobalGetOp_fb95(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GlobalGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceGlobalGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceGlobalGetContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GlobalSetOp_622c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GlobalSetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceGlobalSetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceGlobalSetContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_IsNullOp_ba26(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const IsNullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceIsNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceIsNullContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_IsRootConstantOp_c3f1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const IsRootConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceIsRootConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceIsRootConstantContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_JSStackCheckOp_fb4e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const JSStackCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceJSStackCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceJSStackCheckContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e1ff(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDataViewElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceLoadDataViewElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceLoadDataViewElementContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6767(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDictionaryFieldOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceLoadDictionaryFieldContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceLoadDictionaryFieldContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_dff9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadExternalPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceLoadExternalPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceLoadExternalPointerContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_02b8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceLoadFieldByIndexContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceLoadFieldByIndexContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_LoadMessageOp_4fe8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadMessageOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceLoadMessageContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceLoadMessageContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_LoadOp_ReduceLoadContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceLoadContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceLoadContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6ac6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadRootRegisterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceLoadRootRegisterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceLoadRootRegisterContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6d87(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadStackArgumentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceLoadStackArgumentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceLoadStackArgumentContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3901(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadStackPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceLoadStackPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceLoadStackPointerContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d83f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceLoadTrustedPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceLoadTrustedPointerContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8042(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTypedElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceLoadTypedElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceLoadTypedElementContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b062(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceMajorGCForCompilerTestingContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceMajorGCForCompilerTestingContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MakeTupleOp_0480(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MakeTupleOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceMakeTupleContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceMakeTupleContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_dac2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceMaybeGrowFastElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceMaybeGrowFastElementsContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryBarrierOp_2cc4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryBarrierOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceMemoryBarrierContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceMemoryBarrierContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryCopyOp_eb84(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryCopyOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceMemoryCopyContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceMemoryCopyContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryFillOp_7382(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryFillOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceMemoryFillContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceMemoryFillContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_112e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceNewArgumentsElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceNewArgumentsElementsContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NewArrayOp_e7d7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArrayOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceNewArrayContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceNewArrayContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NewConsStringOp_9440(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewConsStringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceNewConsStringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceNewConsStringContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NullOp_ReduceNullContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceNullContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_38e7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ObjectIsNumericValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceObjectIsNumericValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceObjectIsNumericValueContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ObjectIsOp_bec2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ObjectIsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceObjectIsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceObjectIsContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_OsrValueOp_f576(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OsrValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceOsrValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceOsrValueContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a5d9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OverflowCheckedBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceOverflowCheckedBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceOverflowCheckedBinopContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d68f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OverflowCheckedUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceOverflowCheckedUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceOverflowCheckedUnaryContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ParameterOp_3d7a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ParameterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceParameterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceParameterContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PauseOp_ReducePauseContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PauseOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReducePauseContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReducePauseContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PendingLoopPhiOp_a2ae(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PendingLoopPhiOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReducePendingLoopPhiContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReducePendingLoopPhiContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PhiOp_ReducePhiContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PhiOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReducePhiContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReducePhiContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PrepareForLoopOp_55bd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PrepareForLoopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReducePrepareForLoopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReducePrepareForLoopContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_515d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ProcessWasmArgumentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceProcessWasmArgumentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceProcessWasmArgumentContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ProjectionOp_e210(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ProjectionOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceProjectionContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceProjectionContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RetainOp_1cd6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RetainOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceRetainContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceRetainContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ReturnOp_6a5b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ReturnOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceReturnContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceReturnContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RootConstantOp_8b0b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RootConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceRootConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceRootConstantContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RttCanonOp_848f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RttCanonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceRttCanonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceRttCanonContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RuntimeAbortOp_b4c0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RuntimeAbortOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceRuntimeAbortContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceRuntimeAbortContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SameValueOp_395d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SameValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSameValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSameValueContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SelectOp_cff5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SelectOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSelectContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSelectContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_cacc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSetContinuationPreservedEmbedderDataContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSetContinuationPreservedEmbedderDataContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_72ec(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SetStackPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSetStackPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSetStackPointerContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ShiftOp_ReduceShiftContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceShiftContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128BinopOp_6d4e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128BinopContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7522(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128ConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128ConstantContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4096(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ExtractLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128ExtractLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128ExtractLaneContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_bf09(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LaneMemoryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128LaneMemoryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128LaneMemoryContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d9a0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128LoadPairDeinterleaveContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128LoadPairDeinterleaveContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0ce6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128LoadTransformContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128LoadTransformContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c288(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128MoveLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128MoveLaneContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ReduceOp_0acd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ReduceOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128ReduceContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128ReduceContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f3d3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128ReplaceLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128ReplaceLaneContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShiftOp_695b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128ShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128ShiftContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShuffleOp_c73c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ShuffleOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128ShuffleContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128ShuffleContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128SplatOp_fce0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128SplatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128SplatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128SplatContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TernaryOp_ea1e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128TernaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128TernaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128TernaryContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TestOp_a907(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128TestOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128TestContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128TestContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128UnaryOp_40a0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128UnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd128UnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd128UnaryContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256BinopOp_713d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd256BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd256BinopContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_2f46(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd256ConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd256ConstantContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1c16(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256Extract128LaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd256Extract128LaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd256Extract128LaneContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d2c9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd256LoadTransformContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd256LoadTransformContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShiftOp_e504(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd256ShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd256ShiftContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufdOp_f989(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShufdOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd256ShufdContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd256ShufdContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufpsOp_60d7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShufpsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd256ShufpsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd256ShufpsContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256SplatOp_1edc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256SplatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd256SplatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd256SplatContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256TernaryOp_1e6c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256TernaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd256TernaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd256TernaryContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnaryOp_6289(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256UnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd256UnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd256UnaryContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnpackOp_1e25(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256UnpackOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimd256UnpackContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimd256UnpackContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a5db(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SimdPack128To256Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSimdPack128To256Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSimdPack128To256Continuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_db40(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StackPointerGreaterThanOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStackPointerGreaterThanContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStackPointerGreaterThanContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StackSlotOp_96b6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StackSlotOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStackSlotContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStackSlotContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StaticAssertOp_219f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StaticAssertOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStaticAssertContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStaticAssertContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fb50(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreDataViewElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStoreDataViewElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStoreDataViewElementContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StoreMessageOp_f1fe(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreMessageOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStoreMessageContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStoreMessageContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StoreOp_ReduceStoreContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStoreContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStoreContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6ba5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreTypedElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStoreTypedElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStoreTypedElementContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAsWtf16Op_3477(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAsWtf16Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStringAsWtf16Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStringAsWtf16Continuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAtOp_7c9f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAtOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStringAtContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStringAtContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_09c4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStringComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStringComparisonContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringConcatOp_323a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringConcatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStringConcatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStringConcatContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1042(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStringFromCodePointAtContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStringFromCodePointAtContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringIndexOfOp_a6e3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringIndexOfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStringIndexOfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStringIndexOfContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringLengthOp_4d79(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStringLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStringLengthContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e9f5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLocaleCompareIntlOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStringLocaleCompareIntlContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStringLocaleCompareIntlContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_de40(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStringOrOddballStrictEqualContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStringOrOddballStrictEqualContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3fa4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStringPrepareForGetCodeUnitContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStringPrepareForGetCodeUnitContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringSliceOp_6109(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSliceOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStringSliceContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStringSliceContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8c90(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSubstringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStringSubstringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStringSubstringContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a8ee(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringToCaseIntlOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStringToCaseIntlContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStringToCaseIntlContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_dc2b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructAtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStructAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStructAtomicRMWContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructGetOp_8497(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStructGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStructGetContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructSetOp_d277(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructSetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceStructSetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceStructSetContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SwitchOp_80c3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SwitchOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceSwitchContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceSwitchContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TaggedBitcastOp_ba38(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TaggedBitcastOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceTaggedBitcastContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceTaggedBitcastContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TailCallOp_f50e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TailCallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceTailCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceTailCallContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ab49(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ToNumberOrNumericOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceToNumberOrNumericContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceToNumberOrNumericContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d69f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceTransitionAndStoreArrayElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceTransitionAndStoreArrayElementContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5843(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionElementsKindOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceTransitionElementsKindContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceTransitionElementsKindContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_844e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceTransitionElementsKindOrCheckMapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceTransitionElementsKindOrCheckMapContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TrapIfOp_32fe(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TrapIfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceTrapIfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceTrapIfContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4fcc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceTruncateJSPrimitiveToUntaggedContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceTruncateJSPrimitiveToUntaggedContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_403f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TryChangeOp_1185(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TryChangeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceTryChangeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceTryChangeContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a892(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TypedArrayLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceTypedArrayLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceTypedArrayLengthContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_UnreachableOp_6bbf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const UnreachableOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceUnreachableContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceUnreachableContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e1ea(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmAllocateArrayOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWasmAllocateArrayContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWasmAllocateArrayContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5962(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmAllocateStructOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWasmAllocateStructContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWasmAllocateStructContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e8f2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmFXArgBufferOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWasmFXArgBufferContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWasmFXArgBufferContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b387(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmIncCoverageCounterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWasmIncCoverageCounterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWasmIncCoverageCounterContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmRefFuncOp_08d2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmRefFuncOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWasmRefFuncContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWasmRefFuncContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmStackCheckOp_ba78(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmStackCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWasmStackCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWasmStackCheckContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTrapOp_29f2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTrapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWasmTrapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWasmTrapContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1add(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeAnnotationOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWasmTypeAnnotationContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWasmTypeAnnotationContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCastOp_aadb(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeCastOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWasmTypeCastContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWasmTypeCastContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCheckOp_edb2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWasmTypeCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWasmTypeCheckContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_21ac(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WeakCollectionGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWeakCollectionGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWeakCollectionGetContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a517(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word32PairBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWord32PairBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWord32PairBinopContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64Add3Op_1be5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64Add3Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWord64Add3Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWord64Add3Continuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d26d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWord64AddSub128BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWord64AddSub128BinopContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64MulWideOp_9102(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64MulWideOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWord64MulWideContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWord64MulWideContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a0aa(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWordBinopDeoptOnOverflowContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWordBinopDeoptOnOverflowContinuation::new(
                this as *mut EmitProjectionReducer_6aec,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordBinopOp_7e2e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWordBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWordBinopContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordUnaryOp_01ef(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_ca78_ReduceWordUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_ca78_ReduceWordUnaryContinuation::new(this as *mut EmitProjectionReducer_6aec),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn TryRewriteBranch(this: *mut Self, index: OpIndex) -> bool {
        let mut goto_target = std::ptr::null::<BlockIndex>();
        if SparseOpIndexSideTable_BlockIndex::contains(
            &raw const (*this).branch_rewrite_targets_,
            index,
            &raw mut goto_target,
        ) {
            AssemblerOpInterface_9421::Goto(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_a699.base.base.base.base.base.base.base.base,
                GraphVisitor_a699::MapToNewGraph(
                    &raw const (*Self::Asm(this)).base_GraphVisitor_a699,
                    Graph::Get_BlockIndex_const(
                        Assembler_GraphVisitor_1320::input_graph(Self::Asm(this)),
                        *goto_target,
                    ),
                ),
            );
            return true;
        }
        false
    }
}
