// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dead-code-elimination-reducer.h

use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_FixedOpIndexSidetable_Liveness_0};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer_6aec, GraphEmitter_a5d8, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::{
    DeadCodeAnalysis, DeadCodeEliminationReducer, OperationState,
};
use crate::src::compiler::turboshaft::graph::Graph;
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
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable, SparseOpIndexSideTable};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, UniformReducerAdapter_033b,
    turboshaft_UniformReducerAdapter_ReduceAbortCSADcheckContinuation_e6c81,
    turboshaft_UniformReducerAdapter_ReduceAllocateContinuation_f50dd,
    turboshaft_UniformReducerAdapter_ReduceAnyConvertExternContinuation_a76df,
    turboshaft_UniformReducerAdapter_ReduceArgumentsLengthContinuation_448db,
    turboshaft_UniformReducerAdapter_ReduceArrayAtomicRMWContinuation_85fc7,
    turboshaft_UniformReducerAdapter_ReduceArrayGetContinuation_83f85,
    turboshaft_UniformReducerAdapter_ReduceArrayLengthContinuation_97941,
    turboshaft_UniformReducerAdapter_ReduceArraySetContinuation_77f83,
    turboshaft_UniformReducerAdapter_ReduceAssertNotNullContinuation_d43b7,
    turboshaft_UniformReducerAdapter_ReduceAssumeMapContinuation_7d909,
    turboshaft_UniformReducerAdapter_ReduceAtomicRMWContinuation_ab503,
    turboshaft_UniformReducerAdapter_ReduceAtomicWord32PairContinuation_dc369,
    turboshaft_UniformReducerAdapter_ReduceBigIntBinopContinuation_4f309,
    turboshaft_UniformReducerAdapter_ReduceBigIntComparisonContinuation_2d5bf,
    turboshaft_UniformReducerAdapter_ReduceBigIntUnaryContinuation_6a27f,
    turboshaft_UniformReducerAdapter_ReduceBitcastWord32PairToFloat64Continuation_a318b,
    turboshaft_UniformReducerAdapter_ReduceCallContinuation_21ad3,
    turboshaft_UniformReducerAdapter_ReduceCatchBlockBeginContinuation_670c7,
    turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8be59,
    turboshaft_UniformReducerAdapter_ReduceChangeOrDeoptContinuation_e99bd,
    turboshaft_UniformReducerAdapter_ReduceCheckEqualsInternalizedStringContinuation_0ee83,
    turboshaft_UniformReducerAdapter_ReduceCheckExceptionContinuation_e06db,
    turboshaft_UniformReducerAdapter_ReduceCheckHomomorphicContinuation_a1133,
    turboshaft_UniformReducerAdapter_ReduceCheckMaglevTypeContinuation_33319,
    turboshaft_UniformReducerAdapter_ReduceCheckMapsContinuation_00479,
    turboshaft_UniformReducerAdapter_ReduceCheckTurboshaftTypeOfContinuation_03ab3,
    turboshaft_UniformReducerAdapter_ReduceCheckedClosureContinuation_c4fd1,
    turboshaft_UniformReducerAdapter_ReduceCommentContinuation_17ba7,
    turboshaft_UniformReducerAdapter_ReduceCompareMapsContinuation_36805,
    turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_ccaf3,
    turboshaft_UniformReducerAdapter_ReduceConstantContinuation_2e475,
    turboshaft_UniformReducerAdapter_ReduceConvertContinuation_07a99,
    turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToObjectContinuation_df231,
    turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedContinuation_3828d,
    turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_16c19,
    turboshaft_UniformReducerAdapter_ReduceConvertUntaggedToJSPrimitiveContinuation_016a7,
    turboshaft_UniformReducerAdapter_ReduceConvertWordToSmiOrDeoptContinuation_f0a5f,
    turboshaft_UniformReducerAdapter_ReduceDeadContinuation_7b6a3,
    turboshaft_UniformReducerAdapter_ReduceDebugBreakContinuation_3ac7b,
    turboshaft_UniformReducerAdapter_ReduceDebugPrintContinuation_817f3,
    turboshaft_UniformReducerAdapter_ReduceDeoptimizeContinuation_878e5,
    turboshaft_UniformReducerAdapter_ReduceDeoptimizeIfContinuation_049e9,
    turboshaft_UniformReducerAdapter_ReduceDidntThrowContinuation_3b99f,
    turboshaft_UniformReducerAdapter_ReduceDoubleArrayMinMaxContinuation_70fd3,
    turboshaft_UniformReducerAdapter_ReduceEnsureWritableFastElementsContinuation_838c3,
    turboshaft_UniformReducerAdapter_ReduceExternConvertAnyContinuation_6feb9,
    turboshaft_UniformReducerAdapter_ReduceFastApiCallContinuation_dc979,
    turboshaft_UniformReducerAdapter_ReduceFindOrderedHashEntryContinuation_4dfc1,
    turboshaft_UniformReducerAdapter_ReduceFloat64SameValueContinuation_75c09,
    turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_b38ff,
    turboshaft_UniformReducerAdapter_ReduceFloatIsContinuation_86e41,
    turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_b4d9b,
    turboshaft_UniformReducerAdapter_ReduceFrameConstantContinuation_19b19,
    turboshaft_UniformReducerAdapter_ReduceFrameStateContinuation_213ef,
    turboshaft_UniformReducerAdapter_ReduceGenericBinopContinuation_54329,
    turboshaft_UniformReducerAdapter_ReduceGenericUnopContinuation_efc1d,
    turboshaft_UniformReducerAdapter_ReduceGetContinuationPreservedEmbedderDataContinuation_cd1d3,
    turboshaft_UniformReducerAdapter_ReduceGlobalGetContinuation_59a81,
    turboshaft_UniformReducerAdapter_ReduceGlobalSetContinuation_80279,
    turboshaft_UniformReducerAdapter_ReduceIsNullContinuation_15e71,
    turboshaft_UniformReducerAdapter_ReduceIsRootConstantContinuation_ef7ad,
    turboshaft_UniformReducerAdapter_ReduceJSStackCheckContinuation_dd137,
    turboshaft_UniformReducerAdapter_ReduceLoadContinuation_96033,
    turboshaft_UniformReducerAdapter_ReduceLoadDataViewElementContinuation_c1aab,
    turboshaft_UniformReducerAdapter_ReduceLoadDictionaryFieldContinuation_861fd,
    turboshaft_UniformReducerAdapter_ReduceLoadExternalPointerContinuation_58d6b,
    turboshaft_UniformReducerAdapter_ReduceLoadFieldByIndexContinuation_07661,
    turboshaft_UniformReducerAdapter_ReduceLoadMessageContinuation_0b2b3,
    turboshaft_UniformReducerAdapter_ReduceLoadRootRegisterContinuation_de319,
    turboshaft_UniformReducerAdapter_ReduceLoadStackArgumentContinuation_de8f7,
    turboshaft_UniformReducerAdapter_ReduceLoadStackPointerContinuation_af479,
    turboshaft_UniformReducerAdapter_ReduceLoadTrustedPointerContinuation_4f31f,
    turboshaft_UniformReducerAdapter_ReduceLoadTypedElementContinuation_6669d,
    turboshaft_UniformReducerAdapter_ReduceMajorGCForCompilerTestingContinuation_32ecf,
    turboshaft_UniformReducerAdapter_ReduceMakeTupleContinuation_73dd3,
    turboshaft_UniformReducerAdapter_ReduceMaybeGrowFastElementsContinuation_84ac5,
    turboshaft_UniformReducerAdapter_ReduceMemoryBarrierContinuation_151dd,
    turboshaft_UniformReducerAdapter_ReduceMemoryCopyContinuation_5e9b1,
    turboshaft_UniformReducerAdapter_ReduceMemoryFillContinuation_c5ed1,
    turboshaft_UniformReducerAdapter_ReduceNewArgumentsElementsContinuation_cfd77,
    turboshaft_UniformReducerAdapter_ReduceNewArrayContinuation_646cd,
    turboshaft_UniformReducerAdapter_ReduceNewConsStringContinuation_96b59,
    turboshaft_UniformReducerAdapter_ReduceNullContinuation_18ced,
    turboshaft_UniformReducerAdapter_ReduceObjectIsContinuation_1a0ab,
    turboshaft_UniformReducerAdapter_ReduceObjectIsNumericValueContinuation_95415,
    turboshaft_UniformReducerAdapter_ReduceOsrValueContinuation_bfb87,
    turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_217f3,
    turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_3e7d5,
    turboshaft_UniformReducerAdapter_ReduceParameterContinuation_e579f,
    turboshaft_UniformReducerAdapter_ReducePauseContinuation_7bd63,
    turboshaft_UniformReducerAdapter_ReducePendingLoopPhiContinuation_0f961,
    turboshaft_UniformReducerAdapter_ReducePhiContinuation_b6d6d,
    turboshaft_UniformReducerAdapter_ReducePrepareForLoopContinuation_f16af,
    turboshaft_UniformReducerAdapter_ReduceProcessWasmArgumentContinuation_18d3b,
    turboshaft_UniformReducerAdapter_ReduceProjectionContinuation_b4d1b,
    turboshaft_UniformReducerAdapter_ReduceRetainContinuation_8f4e9,
    turboshaft_UniformReducerAdapter_ReduceReturnContinuation_f5b43,
    turboshaft_UniformReducerAdapter_ReduceRootConstantContinuation_76e63,
    turboshaft_UniformReducerAdapter_ReduceRttCanonContinuation_8e437,
    turboshaft_UniformReducerAdapter_ReduceRuntimeAbortContinuation_33617,
    turboshaft_UniformReducerAdapter_ReduceSameValueContinuation_16a73,
    turboshaft_UniformReducerAdapter_ReduceSelectContinuation_60dcf,
    turboshaft_UniformReducerAdapter_ReduceSetContinuationPreservedEmbedderDataContinuation_d9251,
    turboshaft_UniformReducerAdapter_ReduceSetStackPointerContinuation_5d309,
    turboshaft_UniformReducerAdapter_ReduceShiftContinuation_e76c7,
    turboshaft_UniformReducerAdapter_ReduceSimd128BinopContinuation_f941f,
    turboshaft_UniformReducerAdapter_ReduceSimd128ConstantContinuation_294ef,
    turboshaft_UniformReducerAdapter_ReduceSimd128ExtractLaneContinuation_95c9b,
    turboshaft_UniformReducerAdapter_ReduceSimd128LaneMemoryContinuation_b80d3,
    turboshaft_UniformReducerAdapter_ReduceSimd128LoadPairDeinterleaveContinuation_696ef,
    turboshaft_UniformReducerAdapter_ReduceSimd128LoadTransformContinuation_fca2d,
    turboshaft_UniformReducerAdapter_ReduceSimd128MoveLaneContinuation_eca37,
    turboshaft_UniformReducerAdapter_ReduceSimd128ReduceContinuation_39a69,
    turboshaft_UniformReducerAdapter_ReduceSimd128ReplaceLaneContinuation_52a9b,
    turboshaft_UniformReducerAdapter_ReduceSimd128ShiftContinuation_6607b,
    turboshaft_UniformReducerAdapter_ReduceSimd128ShuffleContinuation_ee637,
    turboshaft_UniformReducerAdapter_ReduceSimd128SplatContinuation_88f47,
    turboshaft_UniformReducerAdapter_ReduceSimd128TernaryContinuation_8d769,
    turboshaft_UniformReducerAdapter_ReduceSimd128TestContinuation_d2091,
    turboshaft_UniformReducerAdapter_ReduceSimd128UnaryContinuation_b7823,
    turboshaft_UniformReducerAdapter_ReduceSimd256BinopContinuation_d2989,
    turboshaft_UniformReducerAdapter_ReduceSimd256ConstantContinuation_2f711,
    turboshaft_UniformReducerAdapter_ReduceSimd256Extract128LaneContinuation_4df77,
    turboshaft_UniformReducerAdapter_ReduceSimd256LoadTransformContinuation_119cf,
    turboshaft_UniformReducerAdapter_ReduceSimd256ShiftContinuation_297bd,
    turboshaft_UniformReducerAdapter_ReduceSimd256ShufdContinuation_47ee9,
    turboshaft_UniformReducerAdapter_ReduceSimd256ShufpsContinuation_cdc61,
    turboshaft_UniformReducerAdapter_ReduceSimd256SplatContinuation_362db,
    turboshaft_UniformReducerAdapter_ReduceSimd256TernaryContinuation_46e43,
    turboshaft_UniformReducerAdapter_ReduceSimd256UnaryContinuation_39997,
    turboshaft_UniformReducerAdapter_ReduceSimd256UnpackContinuation_5ab4d,
    turboshaft_UniformReducerAdapter_ReduceSimdPack128To256Continuation_18bf9,
    turboshaft_UniformReducerAdapter_ReduceStackPointerGreaterThanContinuation_49bcb,
    turboshaft_UniformReducerAdapter_ReduceStackSlotContinuation_a2dfb,
    turboshaft_UniformReducerAdapter_ReduceStaticAssertContinuation_305b7,
    turboshaft_UniformReducerAdapter_ReduceStoreContinuation_ba27b,
    turboshaft_UniformReducerAdapter_ReduceStoreDataViewElementContinuation_a0f13,
    turboshaft_UniformReducerAdapter_ReduceStoreMessageContinuation_c7ac7,
    turboshaft_UniformReducerAdapter_ReduceStoreTypedElementContinuation_485ef,
    turboshaft_UniformReducerAdapter_ReduceStringAsWtf16Continuation_b5a0d,
    turboshaft_UniformReducerAdapter_ReduceStringAtContinuation_d1601,
    turboshaft_UniformReducerAdapter_ReduceStringComparisonContinuation_f0027,
    turboshaft_UniformReducerAdapter_ReduceStringConcatContinuation_dc893,
    turboshaft_UniformReducerAdapter_ReduceStringFromCodePointAtContinuation_260ef,
    turboshaft_UniformReducerAdapter_ReduceStringIndexOfContinuation_b942b,
    turboshaft_UniformReducerAdapter_ReduceStringLengthContinuation_18e2d,
    turboshaft_UniformReducerAdapter_ReduceStringLocaleCompareIntlContinuation_27b6f,
    turboshaft_UniformReducerAdapter_ReduceStringOrOddballStrictEqualContinuation_0c6af,
    turboshaft_UniformReducerAdapter_ReduceStringPrepareForGetCodeUnitContinuation_0caf1,
    turboshaft_UniformReducerAdapter_ReduceStringSliceContinuation_6b935,
    turboshaft_UniformReducerAdapter_ReduceStringSubstringContinuation_5452b,
    turboshaft_UniformReducerAdapter_ReduceStringToCaseIntlContinuation_94e89,
    turboshaft_UniformReducerAdapter_ReduceStructAtomicRMWContinuation_2ce35,
    turboshaft_UniformReducerAdapter_ReduceStructGetContinuation_2f6d3,
    turboshaft_UniformReducerAdapter_ReduceStructSetContinuation_9b43b,
    turboshaft_UniformReducerAdapter_ReduceSwitchContinuation_f2dad,
    turboshaft_UniformReducerAdapter_ReduceTaggedBitcastContinuation_a3fb1,
    turboshaft_UniformReducerAdapter_ReduceTailCallContinuation_ee79b,
    turboshaft_UniformReducerAdapter_ReduceToNumberOrNumericContinuation_63175,
    turboshaft_UniformReducerAdapter_ReduceTransitionAndStoreArrayElementContinuation_f6a23,
    turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindContinuation_baf95,
    turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindOrCheckMapContinuation_9bb17,
    turboshaft_UniformReducerAdapter_ReduceTrapIfContinuation_d92b1,
    turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToUntaggedContinuation_6670f,
    turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_29773,
    turboshaft_UniformReducerAdapter_ReduceTryChangeContinuation_03549,
    turboshaft_UniformReducerAdapter_ReduceTypedArrayLengthContinuation_89139,
    turboshaft_UniformReducerAdapter_ReduceUnreachableContinuation_d6b2d,
    turboshaft_UniformReducerAdapter_ReduceWasmAllocateArrayContinuation_cda63,
    turboshaft_UniformReducerAdapter_ReduceWasmAllocateStructContinuation_8e079,
    turboshaft_UniformReducerAdapter_ReduceWasmFXArgBufferContinuation_ad209,
    turboshaft_UniformReducerAdapter_ReduceWasmIncCoverageCounterContinuation_37a85,
    turboshaft_UniformReducerAdapter_ReduceWasmRefFuncContinuation_50ceb,
    turboshaft_UniformReducerAdapter_ReduceWasmStackCheckContinuation_8da75,
    turboshaft_UniformReducerAdapter_ReduceWasmTrapContinuation_ac741,
    turboshaft_UniformReducerAdapter_ReduceWasmTypeAnnotationContinuation_c3769,
    turboshaft_UniformReducerAdapter_ReduceWasmTypeCastContinuation_20019,
    turboshaft_UniformReducerAdapter_ReduceWasmTypeCheckContinuation_cdae7,
    turboshaft_UniformReducerAdapter_ReduceWeakCollectionGetContinuation_dcf65,
    turboshaft_UniformReducerAdapter_ReduceWord32PairBinopContinuation_4937b,
    turboshaft_UniformReducerAdapter_ReduceWord64Add3Continuation_e4b6d,
    turboshaft_UniformReducerAdapter_ReduceWord64AddSub128BinopContinuation_6b3f1,
    turboshaft_UniformReducerAdapter_ReduceWord64MulWideContinuation_a2595,
    turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_9c15f,
    turboshaft_UniformReducerAdapter_ReduceWordBinopDeoptOnOverflowContinuation_c23e5,
    turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_49967,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_GraphVisitor_1320;

impl DeadCodeEliminationReducer<EmitProjectionReducer_6aec> {
    #[inline]
    pub unsafe fn turboshaft_ctor_d83d7(this: *mut Self) {
        UniformReducerAdapter::<EmitProjectionReducer_6aec>::turboshaft_ctor_96233(
            this as *mut UniformReducerAdapter<EmitProjectionReducer_6aec>,
        );
        (*this).liveness_ = __Cr_optional_695cf::<
            FixedOpIndexSidetable<u8>,
            __optional_move_base_FixedOpIndexSidetable_Liveness_0,
        >::__Cr_new_5e35f();
        SparseOpIndexSideTable::<BlockIndex>::turboshaft_ctor_Zone_ptr_Graph_ptr_26066(
            &raw mut (*this).branch_rewrite_targets_,
            Assembler_GraphVisitor_1320::phase_zone(Self::Asm::<Assembler_GraphVisitor_1320>(this)),
            Assembler_GraphVisitor_1320::input_graph(Self::Asm::<Assembler_GraphVisitor_1320>(this)),
        );
        DeadCodeAnalysis::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_1320::modifiable_input_graph(Self::Asm::<Assembler_GraphVisitor_1320>(this)),
            Assembler_GraphVisitor_1320::phase_zone(Self::Asm::<Assembler_GraphVisitor_1320>(this)),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_76372(this: *mut Self) {
        DeadCodeAnalysis::dtor(&raw mut (*this).analyzer_);
        SparseOpIndexSideTable::<BlockIndex>::turboshaft_dtor_8d9b7(&raw mut (*this).branch_rewrite_targets_);
        __Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_dtor_c5995(&raw mut (*this).liveness_);
        UniformReducerAdapter::<EmitProjectionReducer_6aec>::turboshaft_dtor_3d681(
            this as *mut UniformReducerAdapter<EmitProjectionReducer_6aec>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphBranch_V_None__BranchOp_ref_f4347(
        this: *mut Self,
        ig_index: V<None_>,
        branch: *const BranchOp,
    ) -> V<None_> {
        if Self::turboshaft_TryRewriteBranch_OpIndex_1a65c(this, ig_index.base) {
            return V::<None_>::Invalid();
        }
        V::<None_>::new_OpIndex(
            UniformReducerAdapter_033b::turboshaft_ReduceInputGraphBranch_OpIndex_BranchOp_ref_74c9e(
                this as *mut UniformReducerAdapter_033b,
                ig_index.base,
                branch,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphGoto_V_None__GotoOp_ref_b5cd6(
        this: *mut Self,
        ig_index: V<None_>,
        gto: *const GotoOp,
    ) -> V<None_> {
        if Self::turboshaft_TryRewriteBranch_OpIndex_1a65c(this, ig_index.base) {
            return V::<None_>::new();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter_033b::turboshaft_ReduceInputGraphGoto_OpIndex_GotoOp_ref_2faef(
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAbortCSADcheckContinuation_e6c81::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_AbortCSADcheckOp_ref_557aa(&mut turboshaft_UniformReducerAdapter_ReduceAbortCSADcheckContinuation_e6c81::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AllocateOp_2191(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AllocateOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAllocateContinuation_f50dd::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_AllocateOp_ref_29d9d(&mut turboshaft_UniformReducerAdapter_ReduceAllocateContinuation_f50dd::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f1ac(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AnyConvertExternOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAnyConvertExternContinuation_a76df::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_AnyConvertExternOp_ref_09ad2(&mut turboshaft_UniformReducerAdapter_ReduceAnyConvertExternContinuation_a76df::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_48bf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArgumentsLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceArgumentsLengthContinuation_448db::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ArgumentsLengthOp_ref_1a2b7(&mut turboshaft_UniformReducerAdapter_ReduceArgumentsLengthContinuation_448db::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayAtomicRMWOp_f71a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayAtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceArrayAtomicRMWContinuation_85fc7::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ArrayAtomicRMWOp_ref_e0bf1(&mut turboshaft_UniformReducerAdapter_ReduceArrayAtomicRMWContinuation_85fc7::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayGetOp_22ce(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceArrayGetContinuation_83f85::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ArrayGetOp_ref_3e927(&mut turboshaft_UniformReducerAdapter_ReduceArrayGetContinuation_83f85::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayLengthOp_cc4b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceArrayLengthContinuation_97941::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ArrayLengthOp_ref_42115(&mut turboshaft_UniformReducerAdapter_ReduceArrayLengthContinuation_97941::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArraySetOp_8690(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArraySetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceArraySetContinuation_77f83::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ArraySetOp_ref_c69a3(&mut turboshaft_UniformReducerAdapter_ReduceArraySetContinuation_77f83::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AssertNotNullOp_00c3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AssertNotNullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAssertNotNullContinuation_d43b7::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_AssertNotNullOp_ref_3362f(&mut turboshaft_UniformReducerAdapter_ReduceAssertNotNullContinuation_d43b7::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AssumeMapOp_770d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AssumeMapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAssumeMapContinuation_7d909::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_AssumeMapOp_ref_b710e(&mut turboshaft_UniformReducerAdapter_ReduceAssumeMapContinuation_7d909::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AtomicRMWOp_c809(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAtomicRMWContinuation_ab503::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_AtomicRMWOp_ref_f5980(&mut turboshaft_UniformReducerAdapter_ReduceAtomicRMWContinuation_ab503::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_39f7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AtomicWord32PairOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAtomicWord32PairContinuation_dc369::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_AtomicWord32PairOp_ref_e8913(&mut turboshaft_UniformReducerAdapter_ReduceAtomicWord32PairContinuation_dc369::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntBinopOp_df4c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceBigIntBinopContinuation_4f309::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_BigIntBinopOp_ref_82b9e(&mut turboshaft_UniformReducerAdapter_ReduceBigIntBinopContinuation_4f309::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_dbdb(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceBigIntComparisonContinuation_2d5bf::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_BigIntComparisonOp_ref_d08f4(&mut turboshaft_UniformReducerAdapter_ReduceBigIntComparisonContinuation_2d5bf::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntUnaryOp_4296(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceBigIntUnaryContinuation_6a27f::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_BigIntUnaryOp_ref_c2a74(&mut turboshaft_UniformReducerAdapter_ReduceBigIntUnaryContinuation_6a27f::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b9e1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceBitcastWord32PairToFloat64Continuation_a318b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_BitcastWord32PairToFloat64Op_ref_badbb(&mut turboshaft_UniformReducerAdapter_ReduceBitcastWord32PairToFloat64Continuation_a318b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_CallOp_ReduceCallContinuation_OpIndex_CallOp_ref_454_eccd6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCallContinuation_21ad3::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_CallOp_ref_aafca(&mut turboshaft_UniformReducerAdapter_ReduceCallContinuation_21ad3::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ff00(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CatchBlockBeginOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCatchBlockBeginContinuation_670c7::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_CatchBlockBeginOp_ref_e4d83(&mut turboshaft_UniformReducerAdapter_ReduceCatchBlockBeginContinuation_670c7::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ChangeOp_3ba1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8be59::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ChangeOp_ref_f7709(&mut turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8be59::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ChangeOrDeoptOp_6247(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceChangeOrDeoptContinuation_e99bd::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ChangeOrDeoptOp_ref_7fa53(&mut turboshaft_UniformReducerAdapter_ReduceChangeOrDeoptContinuation_e99bd::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_2bd5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckEqualsInternalizedStringContinuation_0ee83::<
            EmitProjectionReducer_6aec,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckEqualsInternalizedStringOp_ref_b7645(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckEqualsInternalizedStringContinuation_0ee83::<
                EmitProjectionReducer_6aec,
            >::new(this as *mut EmitProjectionReducer_6aec),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckExceptionContinuation_e06db::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_CheckExceptionOp_ref_5829c(&mut turboshaft_UniformReducerAdapter_ReduceCheckExceptionContinuation_e06db::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_98fd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckHomomorphicOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckHomomorphicContinuation_a1133::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_CheckHomomorphicOp_ref_8c6fa(&mut turboshaft_UniformReducerAdapter_ReduceCheckHomomorphicContinuation_a1133::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e4ea(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckMaglevTypeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckMaglevTypeContinuation_33319::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_CheckMaglevTypeOp_ref_a3174(&mut turboshaft_UniformReducerAdapter_ReduceCheckMaglevTypeContinuation_33319::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckMapsOp_a49f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckMapsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckMapsContinuation_00479::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_CheckMapsOp_ref_d5c9a(&mut turboshaft_UniformReducerAdapter_ReduceCheckMapsContinuation_00479::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b200(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckTurboshaftTypeOfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckTurboshaftTypeOfContinuation_03ab3::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_CheckTurboshaftTypeOfOp_ref_38580(&mut turboshaft_UniformReducerAdapter_ReduceCheckTurboshaftTypeOfContinuation_03ab3::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckedClosureOp_32fb(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckedClosureOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckedClosureContinuation_c4fd1::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_CheckedClosureOp_ref_91784(&mut turboshaft_UniformReducerAdapter_ReduceCheckedClosureContinuation_c4fd1::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CommentOp_faf8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CommentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCommentContinuation_17ba7::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_CommentOp_ref_345dd(&mut turboshaft_UniformReducerAdapter_ReduceCommentContinuation_17ba7::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CompareMapsOp_2e20(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CompareMapsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCompareMapsContinuation_36805::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_CompareMapsOp_ref_8de6b(&mut turboshaft_UniformReducerAdapter_ReduceCompareMapsContinuation_36805::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ComparisonOp_0e4d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_ccaf3::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ComparisonOp_ref_e6657(&mut turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_ccaf3::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ConstantOp_ab26(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConstantContinuation_2e475::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ConstantOp_ref_eb566(&mut turboshaft_UniformReducerAdapter_ReduceConstantContinuation_2e475::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_cc59(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToObjectContinuation_df231::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToObjectOp_ref_18c2a(&mut turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToObjectContinuation_df231::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0aab(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedContinuation_3828d::<
            EmitProjectionReducer_6aec,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToUntaggedOp_ref_b2020(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedContinuation_3828d::<
                EmitProjectionReducer_6aec,
            >::new(this as *mut EmitProjectionReducer_6aec),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_16c19::<
            EmitProjectionReducer_6aec,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToUntaggedOrDeoptOp_r_6f330(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_16c19::<
                EmitProjectionReducer_6aec,
            >::new(this as *mut EmitProjectionReducer_6aec),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConvertContinuation_07a99::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ConvertOp_ref_c4ef4(&mut turboshaft_UniformReducerAdapter_ReduceConvertContinuation_07a99::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fd26(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConvertUntaggedToJSPrimitiveContinuation_016a7::<
            EmitProjectionReducer_6aec,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertUntaggedToJSPrimitiveOp_ref_5e8a5(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertUntaggedToJSPrimitiveContinuation_016a7::<
                EmitProjectionReducer_6aec,
            >::new(this as *mut EmitProjectionReducer_6aec),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConvertWordToSmiOrDeoptContinuation_f0a5f::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ConvertWordToSmiOrDeoptOp_ref_30742(&mut turboshaft_UniformReducerAdapter_ReduceConvertWordToSmiOrDeoptContinuation_f0a5f::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_DeadOp_ReduceDeadContinuation_OpIndex_DeadOp_ref_454_6bb0b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeadOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDeadContinuation_7b6a3::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_DeadOp_ref_a9eac(&mut turboshaft_UniformReducerAdapter_ReduceDeadContinuation_7b6a3::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DebugBreakOp_6b57(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DebugBreakOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDebugBreakContinuation_3ac7b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_DebugBreakOp_ref_145ea(&mut turboshaft_UniformReducerAdapter_ReduceDebugBreakContinuation_3ac7b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DebugPrintOp_9de6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DebugPrintOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDebugPrintContinuation_817f3::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_DebugPrintOp_ref_cc7a4(&mut turboshaft_UniformReducerAdapter_ReduceDebugPrintContinuation_817f3::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeIfOp_1f63(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeoptimizeIfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDeoptimizeIfContinuation_049e9::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_DeoptimizeIfOp_ref_c6633(&mut turboshaft_UniformReducerAdapter_ReduceDeoptimizeIfContinuation_049e9::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeOp_56ef(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeoptimizeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDeoptimizeContinuation_878e5::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_DeoptimizeOp_ref_69901(&mut turboshaft_UniformReducerAdapter_ReduceDeoptimizeContinuation_878e5::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DidntThrowOp_138e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DidntThrowOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDidntThrowContinuation_3b99f::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_DidntThrowOp_ref_51e0a(&mut turboshaft_UniformReducerAdapter_ReduceDidntThrowContinuation_3b99f::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d383(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDoubleArrayMinMaxContinuation_70fd3::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_DoubleArrayMinMaxOp_ref_b4863(&mut turboshaft_UniformReducerAdapter_ReduceDoubleArrayMinMaxContinuation_70fd3::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_800b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceEnsureWritableFastElementsContinuation_838c3::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_EnsureWritableFastElementsOp_ref_5c46f(&mut turboshaft_UniformReducerAdapter_ReduceEnsureWritableFastElementsContinuation_838c3::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6a7d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ExternConvertAnyOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceExternConvertAnyContinuation_6feb9::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ExternConvertAnyOp_ref_3729b(&mut turboshaft_UniformReducerAdapter_ReduceExternConvertAnyContinuation_6feb9::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FastApiCallOp_68f2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FastApiCallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFastApiCallContinuation_dc979::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_FastApiCallOp_ref_ce6ac(&mut turboshaft_UniformReducerAdapter_ReduceFastApiCallContinuation_dc979::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0ed1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFindOrderedHashEntryContinuation_4dfc1::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_FindOrderedHashEntryOp_ref_170e5(&mut turboshaft_UniformReducerAdapter_ReduceFindOrderedHashEntryContinuation_4dfc1::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b419(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Float64SameValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFloat64SameValueContinuation_75c09::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Float64SameValueOp_ref_3b0a5(&mut turboshaft_UniformReducerAdapter_ReduceFloat64SameValueContinuation_75c09::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatBinopOp_b449(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_b38ff::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_FloatBinopOp_ref_34639(&mut turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_b38ff::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatIsOp_ad01(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatIsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFloatIsContinuation_86e41::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_FloatIsOp_ref_36272(&mut turboshaft_UniformReducerAdapter_ReduceFloatIsContinuation_86e41::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatUnaryOp_accf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_b4d9b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_FloatUnaryOp_ref_6cab5(&mut turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_b4d9b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameConstantOp_6317(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FrameConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFrameConstantContinuation_19b19::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_FrameConstantOp_ref_9bcee(&mut turboshaft_UniformReducerAdapter_ReduceFrameConstantContinuation_19b19::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameStateOp_a970(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FrameStateOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFrameStateContinuation_213ef::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_FrameStateOp_ref_16ec9(&mut turboshaft_UniformReducerAdapter_ReduceFrameStateContinuation_213ef::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericBinopOp_667d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GenericBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceGenericBinopContinuation_54329::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_GenericBinopOp_ref_62f0b(&mut turboshaft_UniformReducerAdapter_ReduceGenericBinopContinuation_54329::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericUnopOp_805c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GenericUnopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceGenericUnopContinuation_efc1d::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_GenericUnopOp_ref_125ad(&mut turboshaft_UniformReducerAdapter_ReduceGenericUnopContinuation_efc1d::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1480(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceGetContinuationPreservedEmbedderDataContinuation_cd1d3::<
            EmitProjectionReducer_6aec,
        >::turboshaft_ReduceInputGraph_OpIndex_GetContinuationPreservedEmbedderDataOp__e7729(
            &mut turboshaft_UniformReducerAdapter_ReduceGetContinuationPreservedEmbedderDataContinuation_cd1d3::<
                EmitProjectionReducer_6aec,
            >::new(this as *mut EmitProjectionReducer_6aec),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceGlobalGetContinuation_59a81::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_GlobalGetOp_ref_16360(&mut turboshaft_UniformReducerAdapter_ReduceGlobalGetContinuation_59a81::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GlobalSetOp_622c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GlobalSetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceGlobalSetContinuation_80279::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_GlobalSetOp_ref_58e5c(&mut turboshaft_UniformReducerAdapter_ReduceGlobalSetContinuation_80279::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_IsNullOp_ba26(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const IsNullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceIsNullContinuation_15e71::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_IsNullOp_ref_592bc(&mut turboshaft_UniformReducerAdapter_ReduceIsNullContinuation_15e71::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_IsRootConstantOp_c3f1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const IsRootConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceIsRootConstantContinuation_ef7ad::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_IsRootConstantOp_ref_0bede(&mut turboshaft_UniformReducerAdapter_ReduceIsRootConstantContinuation_ef7ad::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_JSStackCheckOp_fb4e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const JSStackCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceJSStackCheckContinuation_dd137::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_JSStackCheckOp_ref_8dabf(&mut turboshaft_UniformReducerAdapter_ReduceJSStackCheckContinuation_dd137::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e1ff(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDataViewElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadDataViewElementContinuation_c1aab::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_LoadDataViewElementOp_ref_8f659(&mut turboshaft_UniformReducerAdapter_ReduceLoadDataViewElementContinuation_c1aab::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6767(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDictionaryFieldOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadDictionaryFieldContinuation_861fd::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_LoadDictionaryFieldOp_ref_61e06(&mut turboshaft_UniformReducerAdapter_ReduceLoadDictionaryFieldContinuation_861fd::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_dff9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadExternalPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadExternalPointerContinuation_58d6b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_LoadExternalPointerOp_ref_58938(&mut turboshaft_UniformReducerAdapter_ReduceLoadExternalPointerContinuation_58d6b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_02b8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadFieldByIndexContinuation_07661::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_LoadFieldByIndexOp_ref_29c7e(&mut turboshaft_UniformReducerAdapter_ReduceLoadFieldByIndexContinuation_07661::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_LoadMessageOp_4fe8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadMessageOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadMessageContinuation_0b2b3::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_LoadMessageOp_ref_7e25f(&mut turboshaft_UniformReducerAdapter_ReduceLoadMessageContinuation_0b2b3::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_LoadOp_ReduceLoadContinuation_OpIndex_LoadOp_ref_454_4c75c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadContinuation_96033::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_LoadOp_ref_4096a(&mut turboshaft_UniformReducerAdapter_ReduceLoadContinuation_96033::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6ac6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadRootRegisterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadRootRegisterContinuation_de319::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_LoadRootRegisterOp_ref_499ac(&mut turboshaft_UniformReducerAdapter_ReduceLoadRootRegisterContinuation_de319::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6d87(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadStackArgumentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadStackArgumentContinuation_de8f7::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_LoadStackArgumentOp_ref_5569f(&mut turboshaft_UniformReducerAdapter_ReduceLoadStackArgumentContinuation_de8f7::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3901(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadStackPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadStackPointerContinuation_af479::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_LoadStackPointerOp_ref_83237(&mut turboshaft_UniformReducerAdapter_ReduceLoadStackPointerContinuation_af479::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d83f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadTrustedPointerContinuation_4f31f::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_LoadTrustedPointerOp_ref_49b3a(&mut turboshaft_UniformReducerAdapter_ReduceLoadTrustedPointerContinuation_4f31f::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8042(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTypedElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadTypedElementContinuation_6669d::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_LoadTypedElementOp_ref_430af(&mut turboshaft_UniformReducerAdapter_ReduceLoadTypedElementContinuation_6669d::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b062(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceMajorGCForCompilerTestingContinuation_32ecf::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_MajorGCForCompilerTestingOp_ref_e1948(&mut turboshaft_UniformReducerAdapter_ReduceMajorGCForCompilerTestingContinuation_32ecf::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MakeTupleOp_0480(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MakeTupleOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceMakeTupleContinuation_73dd3::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_MakeTupleOp_ref_ed2cd(&mut turboshaft_UniformReducerAdapter_ReduceMakeTupleContinuation_73dd3::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_dac2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceMaybeGrowFastElementsContinuation_84ac5::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_MaybeGrowFastElementsOp_ref_d372b(&mut turboshaft_UniformReducerAdapter_ReduceMaybeGrowFastElementsContinuation_84ac5::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryBarrierOp_2cc4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryBarrierOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceMemoryBarrierContinuation_151dd::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_MemoryBarrierOp_ref_57406(&mut turboshaft_UniformReducerAdapter_ReduceMemoryBarrierContinuation_151dd::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryCopyOp_eb84(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryCopyOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceMemoryCopyContinuation_5e9b1::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_MemoryCopyOp_ref_26497(&mut turboshaft_UniformReducerAdapter_ReduceMemoryCopyContinuation_5e9b1::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryFillOp_7382(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryFillOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceMemoryFillContinuation_c5ed1::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_MemoryFillOp_ref_038cb(&mut turboshaft_UniformReducerAdapter_ReduceMemoryFillContinuation_c5ed1::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_112e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceNewArgumentsElementsContinuation_cfd77::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_NewArgumentsElementsOp_ref_ae804(&mut turboshaft_UniformReducerAdapter_ReduceNewArgumentsElementsContinuation_cfd77::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NewArrayOp_e7d7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArrayOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceNewArrayContinuation_646cd::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_NewArrayOp_ref_c88ad(&mut turboshaft_UniformReducerAdapter_ReduceNewArrayContinuation_646cd::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NewConsStringOp_9440(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewConsStringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceNewConsStringContinuation_96b59::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_NewConsStringOp_ref_644b4(&mut turboshaft_UniformReducerAdapter_ReduceNewConsStringContinuation_96b59::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_NullOp_ReduceNullContinuation_OpIndex_NullOp_ref_454_8ed20(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceNullContinuation_18ced::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_NullOp_ref_6e556(&mut turboshaft_UniformReducerAdapter_ReduceNullContinuation_18ced::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_38e7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ObjectIsNumericValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceObjectIsNumericValueContinuation_95415::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ObjectIsNumericValueOp_ref_2942a(&mut turboshaft_UniformReducerAdapter_ReduceObjectIsNumericValueContinuation_95415::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ObjectIsOp_bec2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ObjectIsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceObjectIsContinuation_1a0ab::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ObjectIsOp_ref_8e266(&mut turboshaft_UniformReducerAdapter_ReduceObjectIsContinuation_1a0ab::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_OsrValueOp_f576(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OsrValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceOsrValueContinuation_bfb87::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_OsrValueOp_ref_99487(&mut turboshaft_UniformReducerAdapter_ReduceOsrValueContinuation_bfb87::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a5d9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OverflowCheckedBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_217f3::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_OverflowCheckedBinopOp_ref_55cc7(&mut turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_217f3::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d68f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OverflowCheckedUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_3e7d5::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_OverflowCheckedUnaryOp_ref_c3f21(&mut turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_3e7d5::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ParameterOp_3d7a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ParameterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceParameterContinuation_e579f::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ParameterOp_ref_301b6(&mut turboshaft_UniformReducerAdapter_ReduceParameterContinuation_e579f::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_PauseOp_ReducePauseContinuation_OpIndex_PauseOp_ref_454_31519(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PauseOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReducePauseContinuation_7bd63::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_PauseOp_ref_8471e(&mut turboshaft_UniformReducerAdapter_ReducePauseContinuation_7bd63::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PendingLoopPhiOp_a2ae(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PendingLoopPhiOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReducePendingLoopPhiContinuation_0f961::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_PendingLoopPhiOp_ref_efdfa(&mut turboshaft_UniformReducerAdapter_ReducePendingLoopPhiContinuation_0f961::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_PhiOp_ReducePhiContinuation_OpIndex_PhiOp_ref_454_4f173(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PhiOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReducePhiContinuation_b6d6d::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_PhiOp_ref_a8018(&mut turboshaft_UniformReducerAdapter_ReducePhiContinuation_b6d6d::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PrepareForLoopOp_55bd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PrepareForLoopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReducePrepareForLoopContinuation_f16af::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_PrepareForLoopOp_ref_01288(&mut turboshaft_UniformReducerAdapter_ReducePrepareForLoopContinuation_f16af::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_515d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ProcessWasmArgumentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceProcessWasmArgumentContinuation_18d3b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ProcessWasmArgumentOp_ref_7975c(&mut turboshaft_UniformReducerAdapter_ReduceProcessWasmArgumentContinuation_18d3b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ProjectionOp_e210(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ProjectionOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceProjectionContinuation_b4d1b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ProjectionOp_ref_f1b5d(&mut turboshaft_UniformReducerAdapter_ReduceProjectionContinuation_b4d1b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RetainOp_1cd6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RetainOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceRetainContinuation_8f4e9::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_RetainOp_ref_0cd4e(&mut turboshaft_UniformReducerAdapter_ReduceRetainContinuation_8f4e9::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ReturnOp_6a5b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ReturnOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceReturnContinuation_f5b43::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ReturnOp_ref_5620f(&mut turboshaft_UniformReducerAdapter_ReduceReturnContinuation_f5b43::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RootConstantOp_8b0b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RootConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceRootConstantContinuation_76e63::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_RootConstantOp_ref_831b2(&mut turboshaft_UniformReducerAdapter_ReduceRootConstantContinuation_76e63::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RttCanonOp_848f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RttCanonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceRttCanonContinuation_8e437::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_RttCanonOp_ref_6d518(&mut turboshaft_UniformReducerAdapter_ReduceRttCanonContinuation_8e437::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RuntimeAbortOp_b4c0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RuntimeAbortOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceRuntimeAbortContinuation_33617::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_RuntimeAbortOp_ref_74c11(&mut turboshaft_UniformReducerAdapter_ReduceRuntimeAbortContinuation_33617::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SameValueOp_395d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SameValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSameValueContinuation_16a73::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_SameValueOp_ref_47b53(&mut turboshaft_UniformReducerAdapter_ReduceSameValueContinuation_16a73::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SelectOp_cff5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SelectOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSelectContinuation_60dcf::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_SelectOp_ref_45915(&mut turboshaft_UniformReducerAdapter_ReduceSelectContinuation_60dcf::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_cacc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSetContinuationPreservedEmbedderDataContinuation_d9251::<
            EmitProjectionReducer_6aec,
        >::turboshaft_ReduceInputGraph_OpIndex_SetContinuationPreservedEmbedderDataOp__451a5(
            &mut turboshaft_UniformReducerAdapter_ReduceSetContinuationPreservedEmbedderDataContinuation_d9251::<
                EmitProjectionReducer_6aec,
            >::new(this as *mut EmitProjectionReducer_6aec),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSetStackPointerContinuation_5d309::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_SetStackPointerOp_ref_88678(&mut turboshaft_UniformReducerAdapter_ReduceSetStackPointerContinuation_5d309::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_ShiftOp_ReduceShiftContinuation_OpIndex_ShiftOp_ref_454_74f35(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceShiftContinuation_e76c7::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ShiftOp_ref_bdaec(&mut turboshaft_UniformReducerAdapter_ReduceShiftContinuation_e76c7::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128BinopOp_6d4e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128BinopContinuation_f941f::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128BinopOp_ref_45c43(&mut turboshaft_UniformReducerAdapter_ReduceSimd128BinopContinuation_f941f::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7522(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128ConstantContinuation_294ef::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128ConstantOp_ref_f8a00(&mut turboshaft_UniformReducerAdapter_ReduceSimd128ConstantContinuation_294ef::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4096(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ExtractLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128ExtractLaneContinuation_95c9b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128ExtractLaneOp_ref_d63ff(&mut turboshaft_UniformReducerAdapter_ReduceSimd128ExtractLaneContinuation_95c9b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_bf09(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LaneMemoryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128LaneMemoryContinuation_b80d3::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128LaneMemoryOp_ref_514e4(&mut turboshaft_UniformReducerAdapter_ReduceSimd128LaneMemoryContinuation_b80d3::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d9a0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128LoadPairDeinterleaveContinuation_696ef::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128LoadPairDeinterleaveOp_ref_be769(&mut turboshaft_UniformReducerAdapter_ReduceSimd128LoadPairDeinterleaveContinuation_696ef::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0ce6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128LoadTransformContinuation_fca2d::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128LoadTransformOp_ref_005bd(&mut turboshaft_UniformReducerAdapter_ReduceSimd128LoadTransformContinuation_fca2d::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c288(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128MoveLaneContinuation_eca37::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128MoveLaneOp_ref_a057c(&mut turboshaft_UniformReducerAdapter_ReduceSimd128MoveLaneContinuation_eca37::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ReduceOp_0acd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ReduceOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128ReduceContinuation_39a69::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128ReduceOp_ref_68615(&mut turboshaft_UniformReducerAdapter_ReduceSimd128ReduceContinuation_39a69::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f3d3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128ReplaceLaneContinuation_52a9b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128ReplaceLaneOp_ref_9ac6e(&mut turboshaft_UniformReducerAdapter_ReduceSimd128ReplaceLaneContinuation_52a9b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShiftOp_695b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128ShiftContinuation_6607b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128ShiftOp_ref_77289(&mut turboshaft_UniformReducerAdapter_ReduceSimd128ShiftContinuation_6607b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShuffleOp_c73c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ShuffleOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128ShuffleContinuation_ee637::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128ShuffleOp_ref_9fbea(&mut turboshaft_UniformReducerAdapter_ReduceSimd128ShuffleContinuation_ee637::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128SplatOp_fce0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128SplatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128SplatContinuation_88f47::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128SplatOp_ref_926ea(&mut turboshaft_UniformReducerAdapter_ReduceSimd128SplatContinuation_88f47::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TernaryOp_ea1e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128TernaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128TernaryContinuation_8d769::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128TernaryOp_ref_f23f9(&mut turboshaft_UniformReducerAdapter_ReduceSimd128TernaryContinuation_8d769::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TestOp_a907(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128TestOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128TestContinuation_d2091::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128TestOp_ref_468d1(&mut turboshaft_UniformReducerAdapter_ReduceSimd128TestContinuation_d2091::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128UnaryOp_40a0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128UnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128UnaryContinuation_b7823::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd128UnaryOp_ref_1466b(&mut turboshaft_UniformReducerAdapter_ReduceSimd128UnaryContinuation_b7823::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256BinopOp_713d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256BinopContinuation_d2989::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd256BinopOp_ref_80a36(&mut turboshaft_UniformReducerAdapter_ReduceSimd256BinopContinuation_d2989::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_2f46(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256ConstantContinuation_2f711::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd256ConstantOp_ref_36cdf(&mut turboshaft_UniformReducerAdapter_ReduceSimd256ConstantContinuation_2f711::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1c16(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256Extract128LaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256Extract128LaneContinuation_4df77::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd256Extract128LaneOp_ref_255df(&mut turboshaft_UniformReducerAdapter_ReduceSimd256Extract128LaneContinuation_4df77::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d2c9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256LoadTransformContinuation_119cf::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd256LoadTransformOp_ref_ba586(&mut turboshaft_UniformReducerAdapter_ReduceSimd256LoadTransformContinuation_119cf::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShiftOp_e504(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256ShiftContinuation_297bd::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd256ShiftOp_ref_223d7(&mut turboshaft_UniformReducerAdapter_ReduceSimd256ShiftContinuation_297bd::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufdOp_f989(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShufdOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256ShufdContinuation_47ee9::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd256ShufdOp_ref_148f9(&mut turboshaft_UniformReducerAdapter_ReduceSimd256ShufdContinuation_47ee9::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufpsOp_60d7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShufpsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256ShufpsContinuation_cdc61::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd256ShufpsOp_ref_b697a(&mut turboshaft_UniformReducerAdapter_ReduceSimd256ShufpsContinuation_cdc61::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256SplatOp_1edc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256SplatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256SplatContinuation_362db::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd256SplatOp_ref_382d4(&mut turboshaft_UniformReducerAdapter_ReduceSimd256SplatContinuation_362db::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256TernaryOp_1e6c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256TernaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256TernaryContinuation_46e43::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd256TernaryOp_ref_87c64(&mut turboshaft_UniformReducerAdapter_ReduceSimd256TernaryContinuation_46e43::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnaryOp_6289(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256UnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256UnaryContinuation_39997::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd256UnaryOp_ref_1afd9(&mut turboshaft_UniformReducerAdapter_ReduceSimd256UnaryContinuation_39997::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnpackOp_1e25(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256UnpackOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256UnpackContinuation_5ab4d::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Simd256UnpackOp_ref_85b7e(&mut turboshaft_UniformReducerAdapter_ReduceSimd256UnpackContinuation_5ab4d::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a5db(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SimdPack128To256Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimdPack128To256Continuation_18bf9::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_SimdPack128To256Op_ref_86398(&mut turboshaft_UniformReducerAdapter_ReduceSimdPack128To256Continuation_18bf9::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_db40(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StackPointerGreaterThanOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStackPointerGreaterThanContinuation_49bcb::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StackPointerGreaterThanOp_ref_73827(&mut turboshaft_UniformReducerAdapter_ReduceStackPointerGreaterThanContinuation_49bcb::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StackSlotOp_96b6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StackSlotOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStackSlotContinuation_a2dfb::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StackSlotOp_ref_a7b5f(&mut turboshaft_UniformReducerAdapter_ReduceStackSlotContinuation_a2dfb::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StaticAssertOp_219f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StaticAssertOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStaticAssertContinuation_305b7::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StaticAssertOp_ref_b687a(&mut turboshaft_UniformReducerAdapter_ReduceStaticAssertContinuation_305b7::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fb50(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreDataViewElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStoreDataViewElementContinuation_a0f13::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StoreDataViewElementOp_ref_c68cd(&mut turboshaft_UniformReducerAdapter_ReduceStoreDataViewElementContinuation_a0f13::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StoreMessageOp_f1fe(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreMessageOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStoreMessageContinuation_c7ac7::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StoreMessageOp_ref_537ac(&mut turboshaft_UniformReducerAdapter_ReduceStoreMessageContinuation_c7ac7::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_StoreOp_ReduceStoreContinuation_OpIndex_StoreOp_ref_454_ee8e6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStoreContinuation_ba27b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StoreOp_ref_e76ca(&mut turboshaft_UniformReducerAdapter_ReduceStoreContinuation_ba27b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6ba5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreTypedElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStoreTypedElementContinuation_485ef::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StoreTypedElementOp_ref_416a4(&mut turboshaft_UniformReducerAdapter_ReduceStoreTypedElementContinuation_485ef::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAsWtf16Op_3477(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAsWtf16Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringAsWtf16Continuation_b5a0d::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StringAsWtf16Op_ref_6bbcc(&mut turboshaft_UniformReducerAdapter_ReduceStringAsWtf16Continuation_b5a0d::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAtOp_7c9f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAtOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringAtContinuation_d1601::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StringAtOp_ref_bfe53(&mut turboshaft_UniformReducerAdapter_ReduceStringAtContinuation_d1601::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_09c4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringComparisonContinuation_f0027::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StringComparisonOp_ref_2392d(&mut turboshaft_UniformReducerAdapter_ReduceStringComparisonContinuation_f0027::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringConcatOp_323a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringConcatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringConcatContinuation_dc893::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StringConcatOp_ref_4450e(&mut turboshaft_UniformReducerAdapter_ReduceStringConcatContinuation_dc893::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1042(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringFromCodePointAtContinuation_260ef::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StringFromCodePointAtOp_ref_d5721(&mut turboshaft_UniformReducerAdapter_ReduceStringFromCodePointAtContinuation_260ef::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringIndexOfOp_a6e3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringIndexOfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringIndexOfContinuation_b942b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StringIndexOfOp_ref_9811c(&mut turboshaft_UniformReducerAdapter_ReduceStringIndexOfContinuation_b942b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringLengthOp_4d79(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringLengthContinuation_18e2d::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StringLengthOp_ref_0ef2a(&mut turboshaft_UniformReducerAdapter_ReduceStringLengthContinuation_18e2d::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e9f5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLocaleCompareIntlOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringLocaleCompareIntlContinuation_27b6f::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StringLocaleCompareIntlOp_ref_aa350(&mut turboshaft_UniformReducerAdapter_ReduceStringLocaleCompareIntlContinuation_27b6f::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_de40(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringOrOddballStrictEqualContinuation_0c6af::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StringOrOddballStrictEqualOp_ref_dc1ba(&mut turboshaft_UniformReducerAdapter_ReduceStringOrOddballStrictEqualContinuation_0c6af::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3fa4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringPrepareForGetCodeUnitContinuation_0caf1::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StringPrepareForGetCodeUnitOp_ref_f999b(&mut turboshaft_UniformReducerAdapter_ReduceStringPrepareForGetCodeUnitContinuation_0caf1::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringSliceOp_6109(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSliceOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringSliceContinuation_6b935::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StringSliceOp_ref_65e42(&mut turboshaft_UniformReducerAdapter_ReduceStringSliceContinuation_6b935::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8c90(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSubstringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringSubstringContinuation_5452b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StringSubstringOp_ref_58c49(&mut turboshaft_UniformReducerAdapter_ReduceStringSubstringContinuation_5452b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a8ee(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringToCaseIntlOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringToCaseIntlContinuation_94e89::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StringToCaseIntlOp_ref_c79c5(&mut turboshaft_UniformReducerAdapter_ReduceStringToCaseIntlContinuation_94e89::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_dc2b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructAtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStructAtomicRMWContinuation_2ce35::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StructAtomicRMWOp_ref_88dc9(&mut turboshaft_UniformReducerAdapter_ReduceStructAtomicRMWContinuation_2ce35::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructGetOp_8497(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStructGetContinuation_2f6d3::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StructGetOp_ref_e9400(&mut turboshaft_UniformReducerAdapter_ReduceStructGetContinuation_2f6d3::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructSetOp_d277(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructSetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStructSetContinuation_9b43b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_StructSetOp_ref_c288d(&mut turboshaft_UniformReducerAdapter_ReduceStructSetContinuation_9b43b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SwitchOp_80c3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SwitchOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSwitchContinuation_f2dad::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_SwitchOp_ref_f2502(&mut turboshaft_UniformReducerAdapter_ReduceSwitchContinuation_f2dad::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TaggedBitcastOp_ba38(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TaggedBitcastOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTaggedBitcastContinuation_a3fb1::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_TaggedBitcastOp_ref_82103(&mut turboshaft_UniformReducerAdapter_ReduceTaggedBitcastContinuation_a3fb1::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TailCallOp_f50e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TailCallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTailCallContinuation_ee79b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_TailCallOp_ref_f2893(&mut turboshaft_UniformReducerAdapter_ReduceTailCallContinuation_ee79b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ab49(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ToNumberOrNumericOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceToNumberOrNumericContinuation_63175::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_ToNumberOrNumericOp_ref_80232(&mut turboshaft_UniformReducerAdapter_ReduceToNumberOrNumericContinuation_63175::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d69f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTransitionAndStoreArrayElementContinuation_f6a23::<
            EmitProjectionReducer_6aec,
        >::turboshaft_ReduceInputGraph_OpIndex_TransitionAndStoreArrayElementOp_ref_aea40(
            &mut turboshaft_UniformReducerAdapter_ReduceTransitionAndStoreArrayElementContinuation_f6a23::<
                EmitProjectionReducer_6aec,
            >::new(this as *mut EmitProjectionReducer_6aec),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindContinuation_baf95::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_TransitionElementsKindOp_ref_aba12(&mut turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindContinuation_baf95::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_844e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindOrCheckMapContinuation_9bb17::<
            EmitProjectionReducer_6aec,
        >::turboshaft_ReduceInputGraph_OpIndex_TransitionElementsKindOrCheckMapOp_ref_03438(
            &mut turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindOrCheckMapContinuation_9bb17::<
                EmitProjectionReducer_6aec,
            >::new(this as *mut EmitProjectionReducer_6aec),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTrapIfContinuation_d92b1::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_TrapIfOp_ref_be11a(&mut turboshaft_UniformReducerAdapter_ReduceTrapIfContinuation_d92b1::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4fcc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToUntaggedContinuation_6670f::<
            EmitProjectionReducer_6aec,
        >::turboshaft_ReduceInputGraph_OpIndex_TruncateJSPrimitiveToUntaggedOp_ref_acf04(
            &mut turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToUntaggedContinuation_6670f::<
                EmitProjectionReducer_6aec,
            >::new(this as *mut EmitProjectionReducer_6aec),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_29773::<
            EmitProjectionReducer_6aec,
        >::turboshaft_ReduceInputGraph_OpIndex_TruncateJSPrimitiveToWord32OrDeoptOp_re_556eb(
            &mut turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_29773::<
                EmitProjectionReducer_6aec,
            >::new(this as *mut EmitProjectionReducer_6aec),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTryChangeContinuation_03549::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_TryChangeOp_ref_23fa3(&mut turboshaft_UniformReducerAdapter_ReduceTryChangeContinuation_03549::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a892(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TypedArrayLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTypedArrayLengthContinuation_89139::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_TypedArrayLengthOp_ref_88c1a(&mut turboshaft_UniformReducerAdapter_ReduceTypedArrayLengthContinuation_89139::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_UnreachableOp_6bbf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const UnreachableOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceUnreachableContinuation_d6b2d::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_UnreachableOp_ref_7058a(&mut turboshaft_UniformReducerAdapter_ReduceUnreachableContinuation_d6b2d::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e1ea(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmAllocateArrayOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmAllocateArrayContinuation_cda63::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WasmAllocateArrayOp_ref_5291c(&mut turboshaft_UniformReducerAdapter_ReduceWasmAllocateArrayContinuation_cda63::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5962(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmAllocateStructOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmAllocateStructContinuation_8e079::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WasmAllocateStructOp_ref_ee9d8(&mut turboshaft_UniformReducerAdapter_ReduceWasmAllocateStructContinuation_8e079::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e8f2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmFXArgBufferOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmFXArgBufferContinuation_ad209::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WasmFXArgBufferOp_ref_fc265(&mut turboshaft_UniformReducerAdapter_ReduceWasmFXArgBufferContinuation_ad209::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b387(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmIncCoverageCounterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmIncCoverageCounterContinuation_37a85::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WasmIncCoverageCounterOp_ref_3790a(&mut turboshaft_UniformReducerAdapter_ReduceWasmIncCoverageCounterContinuation_37a85::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmRefFuncOp_08d2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmRefFuncOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmRefFuncContinuation_50ceb::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WasmRefFuncOp_ref_c7ddc(&mut turboshaft_UniformReducerAdapter_ReduceWasmRefFuncContinuation_50ceb::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmStackCheckOp_ba78(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmStackCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmStackCheckContinuation_8da75::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WasmStackCheckOp_ref_01af1(&mut turboshaft_UniformReducerAdapter_ReduceWasmStackCheckContinuation_8da75::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTrapOp_29f2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTrapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmTrapContinuation_ac741::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WasmTrapOp_ref_07de8(&mut turboshaft_UniformReducerAdapter_ReduceWasmTrapContinuation_ac741::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1add(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeAnnotationOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmTypeAnnotationContinuation_c3769::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WasmTypeAnnotationOp_ref_281bb(&mut turboshaft_UniformReducerAdapter_ReduceWasmTypeAnnotationContinuation_c3769::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCastOp_aadb(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeCastOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmTypeCastContinuation_20019::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WasmTypeCastOp_ref_712c3(&mut turboshaft_UniformReducerAdapter_ReduceWasmTypeCastContinuation_20019::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCheckOp_edb2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmTypeCheckContinuation_cdae7::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WasmTypeCheckOp_ref_a2cb8(&mut turboshaft_UniformReducerAdapter_ReduceWasmTypeCheckContinuation_cdae7::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_21ac(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WeakCollectionGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWeakCollectionGetContinuation_dcf65::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WeakCollectionGetOp_ref_b5d60(&mut turboshaft_UniformReducerAdapter_ReduceWeakCollectionGetContinuation_dcf65::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a517(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word32PairBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWord32PairBinopContinuation_4937b::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Word32PairBinopOp_ref_803b5(&mut turboshaft_UniformReducerAdapter_ReduceWord32PairBinopContinuation_4937b::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64Add3Op_1be5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64Add3Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWord64Add3Continuation_e4b6d::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Word64Add3Op_ref_1b8af(&mut turboshaft_UniformReducerAdapter_ReduceWord64Add3Continuation_e4b6d::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d26d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWord64AddSub128BinopContinuation_6b3f1::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Word64AddSub128BinopOp_ref_8bac6(&mut turboshaft_UniformReducerAdapter_ReduceWord64AddSub128BinopContinuation_6b3f1::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64MulWideOp_9102(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64MulWideOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWord64MulWideContinuation_a2595::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_Word64MulWideOp_ref_e16ca(&mut turboshaft_UniformReducerAdapter_ReduceWord64MulWideContinuation_a2595::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a0aa(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWordBinopDeoptOnOverflowContinuation_c23e5::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WordBinopDeoptOnOverflowOp_ref_65705(&mut turboshaft_UniformReducerAdapter_ReduceWordBinopDeoptOnOverflowContinuation_c23e5::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordBinopOp_7e2e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_9c15f::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WordBinopOp_ref_5434b(&mut turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_9c15f::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordUnaryOp_01ef(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_49967::<EmitProjectionReducer_6aec>::turboshaft_ReduceInputGraph_OpIndex_WordUnaryOp_ref_9d480(&mut turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_49967::<EmitProjectionReducer_6aec>::new(this as *mut EmitProjectionReducer_6aec), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_TryRewriteBranch_OpIndex_1a65c(this: *mut Self, index: OpIndex) -> bool {
        let mut goto_target = std::ptr::null::<BlockIndex>();
        if SparseOpIndexSideTable::<BlockIndex>::contains(
            &raw const (*this).branch_rewrite_targets_,
            index,
            &raw mut goto_target,
        ) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_a5d8>>::turboshaft_Goto_Block_ptr_5dc05(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_1320>(this))
                    .base_GraphVisitor_a699
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                GraphVisitor::<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>::MapToNewGraph(
                    &raw const (*Self::Asm::<Assembler_GraphVisitor_1320>(this)).base_GraphVisitor_a699,
                    Graph::Get_BlockIndex_const(
                        Assembler_GraphVisitor_1320::input_graph(Self::Asm::<Assembler_GraphVisitor_1320>(this)),
                        *goto_target,
                    ),
                ),
            );
            return true;
        }
        false
    }
}
