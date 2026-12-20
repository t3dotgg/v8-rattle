// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typed-optimizations-reducer.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, Assembler_GraphVisitor_c1bf, EmitProjectionReducer_511d, GraphEmitter_b305,
    ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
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
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducer;
use crate::src::compiler::turboshaft::typer::Typer;
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType, type_kind};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, turboshaft_UniformReducerAdapter_ReduceAbortCSADcheckContinuation_f6ccf,
    turboshaft_UniformReducerAdapter_ReduceAllocateContinuation_2172b,
    turboshaft_UniformReducerAdapter_ReduceAnyConvertExternContinuation_94b0d,
    turboshaft_UniformReducerAdapter_ReduceArgumentsLengthContinuation_a2d95,
    turboshaft_UniformReducerAdapter_ReduceArrayAtomicRMWContinuation_adfb1,
    turboshaft_UniformReducerAdapter_ReduceArrayGetContinuation_84bb9,
    turboshaft_UniformReducerAdapter_ReduceArrayLengthContinuation_9fd1f,
    turboshaft_UniformReducerAdapter_ReduceArraySetContinuation_d0399,
    turboshaft_UniformReducerAdapter_ReduceAssertNotNullContinuation_40bb1,
    turboshaft_UniformReducerAdapter_ReduceAssumeMapContinuation_e91df,
    turboshaft_UniformReducerAdapter_ReduceAtomicRMWContinuation_032db,
    turboshaft_UniformReducerAdapter_ReduceAtomicWord32PairContinuation_973d1,
    turboshaft_UniformReducerAdapter_ReduceBigIntBinopContinuation_3c4c5,
    turboshaft_UniformReducerAdapter_ReduceBigIntComparisonContinuation_d095f,
    turboshaft_UniformReducerAdapter_ReduceBigIntUnaryContinuation_e4d29,
    turboshaft_UniformReducerAdapter_ReduceBitcastWord32PairToFloat64Continuation_4b7ed,
    turboshaft_UniformReducerAdapter_ReduceBranchContinuation_e02ab,
    turboshaft_UniformReducerAdapter_ReduceCallContinuation_892a3,
    turboshaft_UniformReducerAdapter_ReduceCatchBlockBeginContinuation_7b033,
    turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35,
    turboshaft_UniformReducerAdapter_ReduceChangeOrDeoptContinuation_f8a27,
    turboshaft_UniformReducerAdapter_ReduceCheckEqualsInternalizedStringContinuation_f741f,
    turboshaft_UniformReducerAdapter_ReduceCheckExceptionContinuation_515a7,
    turboshaft_UniformReducerAdapter_ReduceCheckHomomorphicContinuation_b3ac3,
    turboshaft_UniformReducerAdapter_ReduceCheckMaglevTypeContinuation_795af,
    turboshaft_UniformReducerAdapter_ReduceCheckMapsContinuation_0f7f3,
    turboshaft_UniformReducerAdapter_ReduceCheckTurboshaftTypeOfContinuation_8f82b,
    turboshaft_UniformReducerAdapter_ReduceCheckedClosureContinuation_7bdfd,
    turboshaft_UniformReducerAdapter_ReduceCommentContinuation_a6e3f,
    turboshaft_UniformReducerAdapter_ReduceCompareMapsContinuation_43f13,
    turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647,
    turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3,
    turboshaft_UniformReducerAdapter_ReduceConvertContinuation_09593,
    turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToObjectContinuation_3fca1,
    turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedContinuation_581e9,
    turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_a7b35,
    turboshaft_UniformReducerAdapter_ReduceConvertUntaggedToJSPrimitiveContinuation_462f9,
    turboshaft_UniformReducerAdapter_ReduceConvertWordToSmiOrDeoptContinuation_63aa7,
    turboshaft_UniformReducerAdapter_ReduceDeadContinuation_0b941,
    turboshaft_UniformReducerAdapter_ReduceDebugBreakContinuation_02baf,
    turboshaft_UniformReducerAdapter_ReduceDebugPrintContinuation_2937d,
    turboshaft_UniformReducerAdapter_ReduceDeoptimizeContinuation_54491,
    turboshaft_UniformReducerAdapter_ReduceDeoptimizeIfContinuation_f8a79,
    turboshaft_UniformReducerAdapter_ReduceDidntThrowContinuation_d6273,
    turboshaft_UniformReducerAdapter_ReduceDoubleArrayMinMaxContinuation_a6479,
    turboshaft_UniformReducerAdapter_ReduceEnsureWritableFastElementsContinuation_8f37f,
    turboshaft_UniformReducerAdapter_ReduceExternConvertAnyContinuation_5113f,
    turboshaft_UniformReducerAdapter_ReduceFastApiCallContinuation_91e79,
    turboshaft_UniformReducerAdapter_ReduceFindOrderedHashEntryContinuation_41517,
    turboshaft_UniformReducerAdapter_ReduceFloat64SameValueContinuation_ba8cd,
    turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_d6a41,
    turboshaft_UniformReducerAdapter_ReduceFloatIsContinuation_0ef5b,
    turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_c28c5,
    turboshaft_UniformReducerAdapter_ReduceFrameConstantContinuation_888ab,
    turboshaft_UniformReducerAdapter_ReduceFrameStateContinuation_414e5,
    turboshaft_UniformReducerAdapter_ReduceGenericBinopContinuation_c19ef,
    turboshaft_UniformReducerAdapter_ReduceGenericUnopContinuation_26f99,
    turboshaft_UniformReducerAdapter_ReduceGetContinuationPreservedEmbedderDataContinuation_c794f,
    turboshaft_UniformReducerAdapter_ReduceGlobalGetContinuation_d5d41,
    turboshaft_UniformReducerAdapter_ReduceGlobalSetContinuation_9b12f,
    turboshaft_UniformReducerAdapter_ReduceGotoContinuation_8c871,
    turboshaft_UniformReducerAdapter_ReduceIsNullContinuation_e08ad,
    turboshaft_UniformReducerAdapter_ReduceIsRootConstantContinuation_77917,
    turboshaft_UniformReducerAdapter_ReduceJSStackCheckContinuation_350b9,
    turboshaft_UniformReducerAdapter_ReduceLoadContinuation_d54cf,
    turboshaft_UniformReducerAdapter_ReduceLoadDataViewElementContinuation_d9b03,
    turboshaft_UniformReducerAdapter_ReduceLoadDictionaryFieldContinuation_c8f35,
    turboshaft_UniformReducerAdapter_ReduceLoadExternalPointerContinuation_5a95b,
    turboshaft_UniformReducerAdapter_ReduceLoadFieldByIndexContinuation_30e5d,
    turboshaft_UniformReducerAdapter_ReduceLoadMessageContinuation_1b55b,
    turboshaft_UniformReducerAdapter_ReduceLoadRootRegisterContinuation_04fcd,
    turboshaft_UniformReducerAdapter_ReduceLoadStackArgumentContinuation_60343,
    turboshaft_UniformReducerAdapter_ReduceLoadStackPointerContinuation_c4b57,
    turboshaft_UniformReducerAdapter_ReduceLoadTrustedPointerContinuation_8ef8b,
    turboshaft_UniformReducerAdapter_ReduceLoadTypedElementContinuation_67f01,
    turboshaft_UniformReducerAdapter_ReduceMajorGCForCompilerTestingContinuation_51aff,
    turboshaft_UniformReducerAdapter_ReduceMakeTupleContinuation_29427,
    turboshaft_UniformReducerAdapter_ReduceMaybeGrowFastElementsContinuation_57bbf,
    turboshaft_UniformReducerAdapter_ReduceMemoryBarrierContinuation_585a7,
    turboshaft_UniformReducerAdapter_ReduceMemoryCopyContinuation_82259,
    turboshaft_UniformReducerAdapter_ReduceMemoryFillContinuation_16d5b,
    turboshaft_UniformReducerAdapter_ReduceNewArgumentsElementsContinuation_a4dd3,
    turboshaft_UniformReducerAdapter_ReduceNewArrayContinuation_8df7b,
    turboshaft_UniformReducerAdapter_ReduceNewConsStringContinuation_f9a01,
    turboshaft_UniformReducerAdapter_ReduceNullContinuation_e629f,
    turboshaft_UniformReducerAdapter_ReduceObjectIsContinuation_6a3d7,
    turboshaft_UniformReducerAdapter_ReduceObjectIsNumericValueContinuation_6548d,
    turboshaft_UniformReducerAdapter_ReduceOsrValueContinuation_eca33,
    turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_c5b6d,
    turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_f71db,
    turboshaft_UniformReducerAdapter_ReduceParameterContinuation_83809,
    turboshaft_UniformReducerAdapter_ReducePauseContinuation_33869,
    turboshaft_UniformReducerAdapter_ReducePendingLoopPhiContinuation_7c251,
    turboshaft_UniformReducerAdapter_ReducePhiContinuation_62059,
    turboshaft_UniformReducerAdapter_ReducePrepareForLoopContinuation_fa301,
    turboshaft_UniformReducerAdapter_ReduceProcessWasmArgumentContinuation_1a469,
    turboshaft_UniformReducerAdapter_ReduceProjectionContinuation_ffa27,
    turboshaft_UniformReducerAdapter_ReduceRetainContinuation_fb573,
    turboshaft_UniformReducerAdapter_ReduceReturnContinuation_36c61,
    turboshaft_UniformReducerAdapter_ReduceRootConstantContinuation_49705,
    turboshaft_UniformReducerAdapter_ReduceRttCanonContinuation_487b7,
    turboshaft_UniformReducerAdapter_ReduceRuntimeAbortContinuation_7c185,
    turboshaft_UniformReducerAdapter_ReduceSameValueContinuation_338c5,
    turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79,
    turboshaft_UniformReducerAdapter_ReduceSetContinuationPreservedEmbedderDataContinuation_8077b,
    turboshaft_UniformReducerAdapter_ReduceSetStackPointerContinuation_dcfd3,
    turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627,
    turboshaft_UniformReducerAdapter_ReduceSimd128BinopContinuation_4345b,
    turboshaft_UniformReducerAdapter_ReduceSimd128ConstantContinuation_83f1d,
    turboshaft_UniformReducerAdapter_ReduceSimd128ExtractLaneContinuation_b9fb7,
    turboshaft_UniformReducerAdapter_ReduceSimd128LaneMemoryContinuation_bbc5f,
    turboshaft_UniformReducerAdapter_ReduceSimd128LoadPairDeinterleaveContinuation_5f475,
    turboshaft_UniformReducerAdapter_ReduceSimd128LoadTransformContinuation_c213f,
    turboshaft_UniformReducerAdapter_ReduceSimd128MoveLaneContinuation_3c499,
    turboshaft_UniformReducerAdapter_ReduceSimd128ReduceContinuation_44f73,
    turboshaft_UniformReducerAdapter_ReduceSimd128ReplaceLaneContinuation_80efb,
    turboshaft_UniformReducerAdapter_ReduceSimd128ShiftContinuation_778c5,
    turboshaft_UniformReducerAdapter_ReduceSimd128ShuffleContinuation_488ef,
    turboshaft_UniformReducerAdapter_ReduceSimd128SplatContinuation_178eb,
    turboshaft_UniformReducerAdapter_ReduceSimd128TernaryContinuation_f480d,
    turboshaft_UniformReducerAdapter_ReduceSimd128TestContinuation_46313,
    turboshaft_UniformReducerAdapter_ReduceSimd128UnaryContinuation_ceb23,
    turboshaft_UniformReducerAdapter_ReduceSimd256BinopContinuation_6bb95,
    turboshaft_UniformReducerAdapter_ReduceSimd256ConstantContinuation_c91e3,
    turboshaft_UniformReducerAdapter_ReduceSimd256Extract128LaneContinuation_4bf23,
    turboshaft_UniformReducerAdapter_ReduceSimd256LoadTransformContinuation_3f4d7,
    turboshaft_UniformReducerAdapter_ReduceSimd256ShiftContinuation_66467,
    turboshaft_UniformReducerAdapter_ReduceSimd256ShufdContinuation_2e769,
    turboshaft_UniformReducerAdapter_ReduceSimd256ShufpsContinuation_d5995,
    turboshaft_UniformReducerAdapter_ReduceSimd256SplatContinuation_7e383,
    turboshaft_UniformReducerAdapter_ReduceSimd256TernaryContinuation_91263,
    turboshaft_UniformReducerAdapter_ReduceSimd256UnaryContinuation_07563,
    turboshaft_UniformReducerAdapter_ReduceSimd256UnpackContinuation_8a04d,
    turboshaft_UniformReducerAdapter_ReduceSimdPack128To256Continuation_946b5,
    turboshaft_UniformReducerAdapter_ReduceStackPointerGreaterThanContinuation_c6a63,
    turboshaft_UniformReducerAdapter_ReduceStackSlotContinuation_4f419,
    turboshaft_UniformReducerAdapter_ReduceStaticAssertContinuation_b5fc7,
    turboshaft_UniformReducerAdapter_ReduceStoreContinuation_a11f9,
    turboshaft_UniformReducerAdapter_ReduceStoreDataViewElementContinuation_6acb3,
    turboshaft_UniformReducerAdapter_ReduceStoreMessageContinuation_c2907,
    turboshaft_UniformReducerAdapter_ReduceStoreTypedElementContinuation_6e735,
    turboshaft_UniformReducerAdapter_ReduceStringAsWtf16Continuation_2e383,
    turboshaft_UniformReducerAdapter_ReduceStringAtContinuation_df29d,
    turboshaft_UniformReducerAdapter_ReduceStringComparisonContinuation_1de39,
    turboshaft_UniformReducerAdapter_ReduceStringConcatContinuation_0045f,
    turboshaft_UniformReducerAdapter_ReduceStringFromCodePointAtContinuation_a3261,
    turboshaft_UniformReducerAdapter_ReduceStringIndexOfContinuation_51ec5,
    turboshaft_UniformReducerAdapter_ReduceStringLengthContinuation_18ba9,
    turboshaft_UniformReducerAdapter_ReduceStringLocaleCompareIntlContinuation_fb631,
    turboshaft_UniformReducerAdapter_ReduceStringOrOddballStrictEqualContinuation_b9347,
    turboshaft_UniformReducerAdapter_ReduceStringPrepareForGetCodeUnitContinuation_b4bf1,
    turboshaft_UniformReducerAdapter_ReduceStringSliceContinuation_2666d,
    turboshaft_UniformReducerAdapter_ReduceStringSubstringContinuation_9ea99,
    turboshaft_UniformReducerAdapter_ReduceStringToCaseIntlContinuation_bdb6d,
    turboshaft_UniformReducerAdapter_ReduceStructAtomicRMWContinuation_d8659,
    turboshaft_UniformReducerAdapter_ReduceStructGetContinuation_84a37,
    turboshaft_UniformReducerAdapter_ReduceStructSetContinuation_19273,
    turboshaft_UniformReducerAdapter_ReduceSwitchContinuation_f3b33,
    turboshaft_UniformReducerAdapter_ReduceTaggedBitcastContinuation_d3561,
    turboshaft_UniformReducerAdapter_ReduceTailCallContinuation_bbf0d,
    turboshaft_UniformReducerAdapter_ReduceToNumberOrNumericContinuation_c4d65,
    turboshaft_UniformReducerAdapter_ReduceTransitionAndStoreArrayElementContinuation_3a4bf,
    turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindContinuation_53d65,
    turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindOrCheckMapContinuation_996cb,
    turboshaft_UniformReducerAdapter_ReduceTrapIfContinuation_f0b55,
    turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToUntaggedContinuation_1d223,
    turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_54647,
    turboshaft_UniformReducerAdapter_ReduceTryChangeContinuation_a746b,
    turboshaft_UniformReducerAdapter_ReduceTypedArrayLengthContinuation_e8d61,
    turboshaft_UniformReducerAdapter_ReduceUnreachableContinuation_8fa79,
    turboshaft_UniformReducerAdapter_ReduceWasmAllocateArrayContinuation_ac231,
    turboshaft_UniformReducerAdapter_ReduceWasmAllocateStructContinuation_7942f,
    turboshaft_UniformReducerAdapter_ReduceWasmFXArgBufferContinuation_cb8b3,
    turboshaft_UniformReducerAdapter_ReduceWasmIncCoverageCounterContinuation_2af8d,
    turboshaft_UniformReducerAdapter_ReduceWasmRefFuncContinuation_bd371,
    turboshaft_UniformReducerAdapter_ReduceWasmStackCheckContinuation_4153d,
    turboshaft_UniformReducerAdapter_ReduceWasmTrapContinuation_121e9,
    turboshaft_UniformReducerAdapter_ReduceWasmTypeAnnotationContinuation_2a3c1,
    turboshaft_UniformReducerAdapter_ReduceWasmTypeCastContinuation_7ab19,
    turboshaft_UniformReducerAdapter_ReduceWasmTypeCheckContinuation_04943,
    turboshaft_UniformReducerAdapter_ReduceWeakCollectionGetContinuation_d5e5f,
    turboshaft_UniformReducerAdapter_ReduceWord32PairBinopContinuation_3587b,
    turboshaft_UniformReducerAdapter_ReduceWord64Add3Continuation_343cf,
    turboshaft_UniformReducerAdapter_ReduceWord64AddSub128BinopContinuation_285d3,
    turboshaft_UniformReducerAdapter_ReduceWord64MulWideContinuation_3ac9d,
    turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_17761,
    turboshaft_UniformReducerAdapter_ReduceWordBinopDeoptOnOverflowContinuation_9ab05,
    turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_284a7,
};
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationsReducer_5b99 {
    pub base: UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducer_511d>>,
}

impl TypedOptimizationsReducer_5b99 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UniformReducerAdapter::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ctor_56c3e(
            this as *mut UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducer_511d>>,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UniformReducerAdapter::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_dtor_bb74b(
            this as *mut UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducer_511d>>,
        );
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_c1bf {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut Assembler_GraphVisitor_c1bf
    }

    #[inline]
    pub unsafe fn ReduceInputGraphBranch(this: *mut Self, ig_index: OpIndex, operation: *const BranchOp) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let mut condition_type = Self::GetType(this, BranchOp::condition(operation).base);
            if !Type::IsInvalid(&raw const condition_type) {
                if Type::IsNone(&raw const condition_type) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_f483
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                    );
                    return OpIndex::Invalid();
                }
                condition_type = Typer::TruncateWord32Input(
                    &raw const condition_type,
                    true,
                    Assembler_GraphVisitor_c1bf::graph_zone(Self::Asm(this)),
                )
                .base;
                let mut c =
                    WordType::<32>::turboshaft_try_get_constant_const_34f31(Type::AsWord32(&raw const condition_type));
                if c.__Cr_to_bool_const_b2e93() {
                    let goto_target: *mut Block = if *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut c) == 0 {
                        (*operation).if_false
                    } else {
                        (*operation).if_true
                    };
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Goto_Block_ptr_f7152(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_f483
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        GraphVisitor::<Self>::MapToNewGraph(
                            &raw const (*Self::Asm(this)).base_GraphVisitor_f483,
                            goto_target,
                        ),
                    );
                    return OpIndex::Invalid();
                }
            }
        }
        UniformReducerAdapter::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ReduceInputGraphBranch_OpIndex_BranchOp_ref_22380(this as *mut UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducer_511d>>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AbortCSADcheckOp_d4bb(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AbortCSADcheckOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceAbortCSADcheckContinuation_f6ccf::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_AbortCSADcheckOp_ref_f7d98(
            &mut turboshaft_UniformReducerAdapter_ReduceAbortCSADcheckContinuation_f6ccf::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AllocateOp_932f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AllocateOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceAllocateContinuation_2172b::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_AllocateOp_ref_8c024(
            &mut turboshaft_UniformReducerAdapter_ReduceAllocateContinuation_2172b::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f9e2(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AnyConvertExternOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceAnyConvertExternContinuation_94b0d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_AnyConvertExternOp_ref_dc6cd(
            &mut turboshaft_UniformReducerAdapter_ReduceAnyConvertExternContinuation_94b0d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f211(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArgumentsLengthOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceArgumentsLengthContinuation_a2d95::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ArgumentsLengthOp_ref_0f790(
            &mut turboshaft_UniformReducerAdapter_ReduceArgumentsLengthContinuation_a2d95::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayAtomicRMWOp_5d3b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayAtomicRMWOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceArrayAtomicRMWContinuation_adfb1::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ArrayAtomicRMWOp_ref_5b399(
            &mut turboshaft_UniformReducerAdapter_ReduceArrayAtomicRMWContinuation_adfb1::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayGetOp_ea04(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayGetOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceArrayGetContinuation_84bb9::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ArrayGetOp_ref_c7a00(
            &mut turboshaft_UniformReducerAdapter_ReduceArrayGetContinuation_84bb9::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayLengthOp_43f7(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayLengthOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceArrayLengthContinuation_9fd1f::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ArrayLengthOp_ref_f62fe(
            &mut turboshaft_UniformReducerAdapter_ReduceArrayLengthContinuation_9fd1f::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArraySetOp_12bd(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArraySetOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceArraySetContinuation_d0399::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ArraySetOp_ref_93d2b(
            &mut turboshaft_UniformReducerAdapter_ReduceArraySetContinuation_d0399::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AssertNotNullOp_5d42(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssertNotNullOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceAssertNotNullContinuation_40bb1::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_AssertNotNullOp_ref_d41fd(
            &mut turboshaft_UniformReducerAdapter_ReduceAssertNotNullContinuation_40bb1::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AssumeMapOp_91cd(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssumeMapOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceAssumeMapContinuation_e91df::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_AssumeMapOp_ref_a9476(
            &mut turboshaft_UniformReducerAdapter_ReduceAssumeMapContinuation_e91df::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AtomicRMWOp_1641(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicRMWOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceAtomicRMWContinuation_032db::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_AtomicRMWOp_ref_25774(
            &mut turboshaft_UniformReducerAdapter_ReduceAtomicRMWContinuation_032db::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_eaf9(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicWord32PairOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceAtomicWord32PairContinuation_973d1::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_AtomicWord32PairOp_ref_80637(
            &mut turboshaft_UniformReducerAdapter_ReduceAtomicWord32PairContinuation_973d1::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntBinopOp_f9ec(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntBinopOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceBigIntBinopContinuation_3c4c5::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_BigIntBinopOp_ref_75d44(
            &mut turboshaft_UniformReducerAdapter_ReduceBigIntBinopContinuation_3c4c5::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_129a(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntComparisonOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceBigIntComparisonContinuation_d095f::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_BigIntComparisonOp_ref_e9ffe(
            &mut turboshaft_UniformReducerAdapter_ReduceBigIntComparisonContinuation_d095f::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntUnaryOp_73ff(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntUnaryOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceBigIntUnaryContinuation_e4d29::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_BigIntUnaryOp_ref_8a7d5(
            &mut turboshaft_UniformReducerAdapter_ReduceBigIntUnaryContinuation_e4d29::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8479(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceBitcastWord32PairToFloat64Continuation_4b7ed::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_BitcastWord32PairToFloat64Op_ref_82c1b(
            &mut turboshaft_UniformReducerAdapter_ReduceBitcastWord32PairToFloat64Continuation_4b7ed::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BranchOp_4a94(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BranchOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceBranchContinuation_e02ab::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_BranchOp_ref_610b5(
            &mut turboshaft_UniformReducerAdapter_ReduceBranchContinuation_e02ab::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CallOp_ReduceCallContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CallOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceCallContinuation_892a3::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ReduceInputGraph_OpIndex_CallOp_ref_131cd(&mut turboshaft_UniformReducerAdapter_ReduceCallContinuation_892a3::<TypeInferenceReducer<EmitProjectionReducer_511d>>::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8730(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CatchBlockBeginOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceCatchBlockBeginContinuation_7b033::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_CatchBlockBeginOp_ref_7ef65(
            &mut turboshaft_UniformReducerAdapter_ReduceCatchBlockBeginContinuation_7b033::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ChangeOp_4056(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ChangeOp_ref_b9272(
            &mut turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ChangeOrDeoptOp_75b5(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceChangeOrDeoptContinuation_f8a27::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ChangeOrDeoptOp_ref_fecc0(
            &mut turboshaft_UniformReducerAdapter_ReduceChangeOrDeoptContinuation_f8a27::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0a0b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceCheckEqualsInternalizedStringContinuation_f741f::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckEqualsInternalizedStringOp_ref_25d2b(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckEqualsInternalizedStringContinuation_f741f::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckExceptionOp_4ec1(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckExceptionOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceCheckExceptionContinuation_515a7::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckExceptionOp_ref_14339(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckExceptionContinuation_515a7::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7004(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckHomomorphicOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceCheckHomomorphicContinuation_b3ac3::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckHomomorphicOp_ref_6100f(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckHomomorphicContinuation_b3ac3::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_443c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMaglevTypeOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceCheckMaglevTypeContinuation_795af::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckMaglevTypeOp_ref_db352(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckMaglevTypeContinuation_795af::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckMapsOp_475b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMapsOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceCheckMapsContinuation_0f7f3::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckMapsOp_ref_ef1cd(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckMapsContinuation_0f7f3::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e8f3(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckTurboshaftTypeOfOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceCheckTurboshaftTypeOfContinuation_8f82b::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckTurboshaftTypeOfOp_ref_d19cb(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckTurboshaftTypeOfContinuation_8f82b::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckedClosureOp_d6e4(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckedClosureOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceCheckedClosureContinuation_7bdfd::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckedClosureOp_ref_e8955(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckedClosureContinuation_7bdfd::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CommentOp_6b04(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CommentOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceCommentContinuation_a6e3f::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_CommentOp_ref_b1a69(
            &mut turboshaft_UniformReducerAdapter_ReduceCommentContinuation_a6e3f::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CompareMapsOp_c5ad(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CompareMapsOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceCompareMapsContinuation_43f13::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_CompareMapsOp_ref_e323e(
            &mut turboshaft_UniformReducerAdapter_ReduceCompareMapsContinuation_43f13::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ComparisonOp_c70c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ComparisonOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ComparisonOp_ref_93468(
            &mut turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ConstantOp_8ba7(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConstantOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConstantOp_ref_39c23(
            &mut turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f59f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToObjectContinuation_3fca1::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToObjectOp_ref_94143(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToObjectContinuation_3fca1::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e905(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedContinuation_581e9::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToUntaggedOp_ref_e5c64(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedContinuation_581e9::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6f4c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_a7b35::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToUntaggedOrDeoptOp_r_133dd(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_a7b35::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ConvertOp_9b8d(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceConvertContinuation_09593::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertOp_ref_e9ff3(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertContinuation_09593::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_82f4(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceConvertUntaggedToJSPrimitiveContinuation_462f9::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertUntaggedToJSPrimitiveOp_ref_1d228(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertUntaggedToJSPrimitiveContinuation_462f9::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d440(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceConvertWordToSmiOrDeoptContinuation_63aa7::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertWordToSmiOrDeoptOp_ref_f29b6(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertWordToSmiOrDeoptContinuation_63aa7::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeadOp_ReduceDeadContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeadOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceDeadContinuation_0b941::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ReduceInputGraph_OpIndex_DeadOp_ref_85f00(&mut turboshaft_UniformReducerAdapter_ReduceDeadContinuation_0b941::<TypeInferenceReducer<EmitProjectionReducer_511d>>::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DebugBreakOp_c544(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugBreakOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceDebugBreakContinuation_02baf::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_DebugBreakOp_ref_1d568(
            &mut turboshaft_UniformReducerAdapter_ReduceDebugBreakContinuation_02baf::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DebugPrintOp_4fa4(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugPrintOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceDebugPrintContinuation_2937d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_DebugPrintOp_ref_16588(
            &mut turboshaft_UniformReducerAdapter_ReduceDebugPrintContinuation_2937d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeIfOp_d142(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeIfOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceDeoptimizeIfContinuation_f8a79::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_DeoptimizeIfOp_ref_fc760(
            &mut turboshaft_UniformReducerAdapter_ReduceDeoptimizeIfContinuation_f8a79::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeOp_5be0(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceDeoptimizeContinuation_54491::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_DeoptimizeOp_ref_15e7a(
            &mut turboshaft_UniformReducerAdapter_ReduceDeoptimizeContinuation_54491::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DidntThrowOp_ef87(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DidntThrowOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceDidntThrowContinuation_d6273::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_DidntThrowOp_ref_69b06(
            &mut turboshaft_UniformReducerAdapter_ReduceDidntThrowContinuation_d6273::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fb24(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceDoubleArrayMinMaxContinuation_a6479::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_DoubleArrayMinMaxOp_ref_a70a2(
            &mut turboshaft_UniformReducerAdapter_ReduceDoubleArrayMinMaxContinuation_a6479::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d819(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceEnsureWritableFastElementsContinuation_8f37f::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_EnsureWritableFastElementsOp_ref_483a4(
            &mut turboshaft_UniformReducerAdapter_ReduceEnsureWritableFastElementsContinuation_8f37f::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ca21(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ExternConvertAnyOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceExternConvertAnyContinuation_5113f::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ExternConvertAnyOp_ref_d4c43(
            &mut turboshaft_UniformReducerAdapter_ReduceExternConvertAnyContinuation_5113f::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FastApiCallOp_86e3(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FastApiCallOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceFastApiCallContinuation_91e79::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_FastApiCallOp_ref_2b236(
            &mut turboshaft_UniformReducerAdapter_ReduceFastApiCallContinuation_91e79::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_9ac2(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceFindOrderedHashEntryContinuation_41517::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_FindOrderedHashEntryOp_ref_b8be3(
            &mut turboshaft_UniformReducerAdapter_ReduceFindOrderedHashEntryContinuation_41517::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6051(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Float64SameValueOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceFloat64SameValueContinuation_ba8cd::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Float64SameValueOp_ref_a4ea5(
            &mut turboshaft_UniformReducerAdapter_ReduceFloat64SameValueContinuation_ba8cd::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatBinopOp_f8e2(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatBinopOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_d6a41::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_FloatBinopOp_ref_e15d3(
            &mut turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_d6a41::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatIsOp_5d03(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatIsOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceFloatIsContinuation_0ef5b::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_FloatIsOp_ref_9109f(
            &mut turboshaft_UniformReducerAdapter_ReduceFloatIsContinuation_0ef5b::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatUnaryOp_8908(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatUnaryOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_c28c5::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_FloatUnaryOp_ref_34ea9(
            &mut turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_c28c5::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameConstantOp_ea4d(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameConstantOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceFrameConstantContinuation_888ab::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_FrameConstantOp_ref_00027(
            &mut turboshaft_UniformReducerAdapter_ReduceFrameConstantContinuation_888ab::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameStateOp_d09b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameStateOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceFrameStateContinuation_414e5::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_FrameStateOp_ref_c7d73(
            &mut turboshaft_UniformReducerAdapter_ReduceFrameStateContinuation_414e5::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericBinopOp_785f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GenericBinopOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceGenericBinopContinuation_c19ef::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_GenericBinopOp_ref_1c327(
            &mut turboshaft_UniformReducerAdapter_ReduceGenericBinopContinuation_c19ef::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericUnopOp_6fb2(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GenericUnopOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceGenericUnopContinuation_26f99::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_GenericUnopOp_ref_a28f2(
            &mut turboshaft_UniformReducerAdapter_ReduceGenericUnopContinuation_26f99::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7782(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceGetContinuationPreservedEmbedderDataContinuation_c794f::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_GetContinuationPreservedEmbedderDataOp__33ac2(
            &mut turboshaft_UniformReducerAdapter_ReduceGetContinuationPreservedEmbedderDataContinuation_c794f::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GlobalGetOp_6052(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalGetOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceGlobalGetContinuation_d5d41::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_GlobalGetOp_ref_6bbf6(
            &mut turboshaft_UniformReducerAdapter_ReduceGlobalGetContinuation_d5d41::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GlobalSetOp_a1d7(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalSetOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceGlobalSetContinuation_9b12f::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_GlobalSetOp_ref_f2f1f(
            &mut turboshaft_UniformReducerAdapter_ReduceGlobalSetContinuation_9b12f::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GotoOp_ReduceGotoContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceGotoContinuation_8c871::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ReduceInputGraph_OpIndex_GotoOp_ref_55ab6(&mut turboshaft_UniformReducerAdapter_ReduceGotoContinuation_8c871::<TypeInferenceReducer<EmitProjectionReducer_511d>>::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_IsNullOp_7dc1(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsNullOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceIsNullContinuation_e08ad::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_IsNullOp_ref_3e1b5(
            &mut turboshaft_UniformReducerAdapter_ReduceIsNullContinuation_e08ad::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_IsRootConstantOp_432e(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsRootConstantOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceIsRootConstantContinuation_77917::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_IsRootConstantOp_ref_8ccd5(
            &mut turboshaft_UniformReducerAdapter_ReduceIsRootConstantContinuation_77917::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_JSStackCheckOp_ab66(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const JSStackCheckOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceJSStackCheckContinuation_350b9::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_JSStackCheckOp_ref_66848(
            &mut turboshaft_UniformReducerAdapter_ReduceJSStackCheckContinuation_350b9::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_90ce(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadDataViewElementOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceLoadDataViewElementContinuation_d9b03::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadDataViewElementOp_ref_49c2f(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadDataViewElementContinuation_d9b03::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fba7(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadDictionaryFieldOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceLoadDictionaryFieldContinuation_c8f35::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadDictionaryFieldOp_ref_75a81(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadDictionaryFieldContinuation_c8f35::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5172(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadExternalPointerOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceLoadExternalPointerContinuation_5a95b::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadExternalPointerOp_ref_2fa95(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadExternalPointerContinuation_5a95b::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_9ad0(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceLoadFieldByIndexContinuation_30e5d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadFieldByIndexOp_ref_0d528(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadFieldByIndexContinuation_30e5d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_LoadMessageOp_4bb3(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadMessageOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceLoadMessageContinuation_1b55b::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadMessageOp_ref_976d4(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadMessageContinuation_1b55b::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_LoadOp_ReduceLoadContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceLoadContinuation_d54cf::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ReduceInputGraph_OpIndex_LoadOp_ref_b020c(&mut turboshaft_UniformReducerAdapter_ReduceLoadContinuation_d54cf::<TypeInferenceReducer<EmitProjectionReducer_511d>>::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_445f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadRootRegisterOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceLoadRootRegisterContinuation_04fcd::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadRootRegisterOp_ref_b255c(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadRootRegisterContinuation_04fcd::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fffa(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackArgumentOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceLoadStackArgumentContinuation_60343::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadStackArgumentOp_ref_bf979(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadStackArgumentContinuation_60343::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_9843(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackPointerOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceLoadStackPointerContinuation_c4b57::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadStackPointerOp_ref_ff708(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadStackPointerContinuation_c4b57::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_daa9(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceLoadTrustedPointerContinuation_8ef8b::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadTrustedPointerOp_ref_ec76e(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadTrustedPointerContinuation_8ef8b::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1537(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTypedElementOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceLoadTypedElementContinuation_67f01::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadTypedElementOp_ref_0ee13(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadTypedElementContinuation_67f01::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_cf04(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceMajorGCForCompilerTestingContinuation_51aff::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_MajorGCForCompilerTestingOp_ref_dbff3(
            &mut turboshaft_UniformReducerAdapter_ReduceMajorGCForCompilerTestingContinuation_51aff::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MakeTupleOp_b659(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MakeTupleOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceMakeTupleContinuation_29427::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_MakeTupleOp_ref_0f85c(
            &mut turboshaft_UniformReducerAdapter_ReduceMakeTupleContinuation_29427::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_9835(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceMaybeGrowFastElementsContinuation_57bbf::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_MaybeGrowFastElementsOp_ref_2ec00(
            &mut turboshaft_UniformReducerAdapter_ReduceMaybeGrowFastElementsContinuation_57bbf::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryBarrierOp_0775(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryBarrierOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceMemoryBarrierContinuation_585a7::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_MemoryBarrierOp_ref_bb90a(
            &mut turboshaft_UniformReducerAdapter_ReduceMemoryBarrierContinuation_585a7::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryCopyOp_6677(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryCopyOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceMemoryCopyContinuation_82259::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_MemoryCopyOp_ref_09d36(
            &mut turboshaft_UniformReducerAdapter_ReduceMemoryCopyContinuation_82259::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryFillOp_24e7(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryFillOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceMemoryFillContinuation_16d5b::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_MemoryFillOp_ref_227c3(
            &mut turboshaft_UniformReducerAdapter_ReduceMemoryFillContinuation_16d5b::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3f56(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceNewArgumentsElementsContinuation_a4dd3::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_NewArgumentsElementsOp_ref_87a03(
            &mut turboshaft_UniformReducerAdapter_ReduceNewArgumentsElementsContinuation_a4dd3::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NewArrayOp_e1a5(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArrayOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceNewArrayContinuation_8df7b::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_NewArrayOp_ref_bcf74(
            &mut turboshaft_UniformReducerAdapter_ReduceNewArrayContinuation_8df7b::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NewConsStringOp_7ca5(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewConsStringOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceNewConsStringContinuation_f9a01::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_NewConsStringOp_ref_70f39(
            &mut turboshaft_UniformReducerAdapter_ReduceNewConsStringContinuation_f9a01::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NullOp_ReduceNullContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NullOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceNullContinuation_e629f::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ReduceInputGraph_OpIndex_NullOp_ref_2dbf7(&mut turboshaft_UniformReducerAdapter_ReduceNullContinuation_e629f::<TypeInferenceReducer<EmitProjectionReducer_511d>>::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_25b6(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsNumericValueOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceObjectIsNumericValueContinuation_6548d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ObjectIsNumericValueOp_ref_bddd6(
            &mut turboshaft_UniformReducerAdapter_ReduceObjectIsNumericValueContinuation_6548d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ObjectIsOp_ab1b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceObjectIsContinuation_6a3d7::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ObjectIsOp_ref_d8da1(
            &mut turboshaft_UniformReducerAdapter_ReduceObjectIsContinuation_6a3d7::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_OsrValueOp_79af(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OsrValueOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceOsrValueContinuation_eca33::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_OsrValueOp_ref_2df2e(
            &mut turboshaft_UniformReducerAdapter_ReduceOsrValueContinuation_eca33::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0056(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedBinopOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_c5b6d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_OverflowCheckedBinopOp_ref_afe6a(
            &mut turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_c5b6d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_130f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedUnaryOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_f71db::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_OverflowCheckedUnaryOp_ref_9f53b(
            &mut turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_f71db::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ParameterOp_cc89(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceParameterContinuation_83809::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ParameterOp_ref_e1b25(
            &mut turboshaft_UniformReducerAdapter_ReduceParameterContinuation_83809::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PauseOp_ReducePauseContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PauseOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReducePauseContinuation_33869::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ReduceInputGraph_OpIndex_PauseOp_ref_1c97f(&mut turboshaft_UniformReducerAdapter_ReducePauseContinuation_33869::<TypeInferenceReducer<EmitProjectionReducer_511d>>::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PendingLoopPhiOp_149f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PendingLoopPhiOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReducePendingLoopPhiContinuation_7c251::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_PendingLoopPhiOp_ref_cb7d9(
            &mut turboshaft_UniformReducerAdapter_ReducePendingLoopPhiContinuation_7c251::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PhiOp_ReducePhiContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PhiOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReducePhiContinuation_62059::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ReduceInputGraph_OpIndex_PhiOp_ref_56798(&mut turboshaft_UniformReducerAdapter_ReducePhiContinuation_62059::<TypeInferenceReducer<EmitProjectionReducer_511d>>::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PrepareForLoopOp_9e8d(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PrepareForLoopOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReducePrepareForLoopContinuation_fa301::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_PrepareForLoopOp_ref_151a6(
            &mut turboshaft_UniformReducerAdapter_ReducePrepareForLoopContinuation_fa301::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_396b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ProcessWasmArgumentOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceProcessWasmArgumentContinuation_1a469::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ProcessWasmArgumentOp_ref_6d8c8(
            &mut turboshaft_UniformReducerAdapter_ReduceProcessWasmArgumentContinuation_1a469::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ProjectionOp_7c00(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ProjectionOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceProjectionContinuation_ffa27::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ProjectionOp_ref_9067f(
            &mut turboshaft_UniformReducerAdapter_ReduceProjectionContinuation_ffa27::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RetainOp_6bec(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RetainOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceRetainContinuation_fb573::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_RetainOp_ref_e769c(
            &mut turboshaft_UniformReducerAdapter_ReduceRetainContinuation_fb573::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ReturnOp_85cd(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ReturnOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceReturnContinuation_36c61::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ReturnOp_ref_72e80(
            &mut turboshaft_UniformReducerAdapter_ReduceReturnContinuation_36c61::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RootConstantOp_90c1(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RootConstantOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceRootConstantContinuation_49705::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_RootConstantOp_ref_18bd0(
            &mut turboshaft_UniformReducerAdapter_ReduceRootConstantContinuation_49705::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RttCanonOp_9292(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RttCanonOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceRttCanonContinuation_487b7::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_RttCanonOp_ref_d673a(
            &mut turboshaft_UniformReducerAdapter_ReduceRttCanonContinuation_487b7::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RuntimeAbortOp_bc11(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RuntimeAbortOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceRuntimeAbortContinuation_7c185::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_RuntimeAbortOp_ref_bb3ca(
            &mut turboshaft_UniformReducerAdapter_ReduceRuntimeAbortContinuation_7c185::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SameValueOp_f132(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SameValueOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSameValueContinuation_338c5::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_SameValueOp_ref_a9d73(
            &mut turboshaft_UniformReducerAdapter_ReduceSameValueContinuation_338c5::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SelectOp_37dd(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SelectOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_SelectOp_ref_135dc(
            &mut turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b230(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSetContinuationPreservedEmbedderDataContinuation_8077b::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_SetContinuationPreservedEmbedderDataOp__cbec7(
            &mut turboshaft_UniformReducerAdapter_ReduceSetContinuationPreservedEmbedderDataContinuation_8077b::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_77f8(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetStackPointerOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSetStackPointerContinuation_dcfd3::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_SetStackPointerOp_ref_816a6(
            &mut turboshaft_UniformReducerAdapter_ReduceSetStackPointerContinuation_dcfd3::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ShiftOp_ReduceShiftContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ShiftOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ReduceInputGraph_OpIndex_ShiftOp_ref_cd29a(&mut turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627::<TypeInferenceReducer<EmitProjectionReducer_511d>>::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128BinopOp_e1a1(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128BinopOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128BinopContinuation_4345b::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128BinopOp_ref_a3271(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128BinopContinuation_4345b::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5f50(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ConstantOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128ConstantContinuation_83f1d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128ConstantOp_ref_91a68(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128ConstantContinuation_83f1d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ca23(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ExtractLaneOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128ExtractLaneContinuation_b9fb7::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128ExtractLaneOp_ref_7f4fe(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128ExtractLaneContinuation_b9fb7::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_06b6(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LaneMemoryOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128LaneMemoryContinuation_bbc5f::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128LaneMemoryOp_ref_42014(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128LaneMemoryContinuation_bbc5f::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_25b5(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128LoadPairDeinterleaveContinuation_5f475::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128LoadPairDeinterleaveOp_ref_7f410(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128LoadPairDeinterleaveContinuation_5f475::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_82b1(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128LoadTransformContinuation_c213f::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128LoadTransformOp_ref_ae28a(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128LoadTransformContinuation_c213f::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ae8c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128MoveLaneContinuation_3c499::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128MoveLaneOp_ref_37d55(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128MoveLaneContinuation_3c499::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ReduceOp_a9e9(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReduceOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128ReduceContinuation_44f73::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128ReduceOp_ref_0a57b(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128ReduceContinuation_44f73::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ac97(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128ReplaceLaneContinuation_80efb::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128ReplaceLaneOp_ref_0959c(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128ReplaceLaneContinuation_80efb::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShiftOp_d4be(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShiftOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128ShiftContinuation_778c5::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128ShiftOp_ref_fbb5a(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128ShiftContinuation_778c5::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShuffleOp_a372(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShuffleOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128ShuffleContinuation_488ef::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128ShuffleOp_ref_33a15(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128ShuffleContinuation_488ef::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128SplatOp_b4b8(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128SplatOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128SplatContinuation_178eb::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128SplatOp_ref_b81dc(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128SplatContinuation_178eb::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TernaryOp_18f2(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TernaryOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128TernaryContinuation_f480d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128TernaryOp_ref_b70e3(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128TernaryContinuation_f480d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TestOp_3372(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TestOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128TestContinuation_46313::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128TestOp_ref_7ba7a(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128TestContinuation_46313::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128UnaryOp_516c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128UnaryOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd128UnaryContinuation_ceb23::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128UnaryOp_ref_1f444(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128UnaryContinuation_ceb23::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256BinopOp_47bc(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256BinopOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd256BinopContinuation_6bb95::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256BinopOp_ref_d65fb(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256BinopContinuation_6bb95::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_59dd(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ConstantOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd256ConstantContinuation_c91e3::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256ConstantOp_ref_753f5(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256ConstantContinuation_c91e3::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_2607(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256Extract128LaneOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd256Extract128LaneContinuation_4bf23::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256Extract128LaneOp_ref_b7940(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256Extract128LaneContinuation_4bf23::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fba0(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd256LoadTransformContinuation_3f4d7::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256LoadTransformOp_ref_f926e(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256LoadTransformContinuation_3f4d7::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShiftOp_cd18(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShiftOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd256ShiftContinuation_66467::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256ShiftOp_ref_f46eb(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256ShiftContinuation_66467::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufdOp_c5bd(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufdOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd256ShufdContinuation_2e769::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256ShufdOp_ref_b45b4(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256ShufdContinuation_2e769::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufpsOp_427c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufpsOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd256ShufpsContinuation_d5995::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256ShufpsOp_ref_16033(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256ShufpsContinuation_d5995::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256SplatOp_1e4a(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256SplatOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd256SplatContinuation_7e383::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256SplatOp_ref_c708b(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256SplatContinuation_7e383::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256TernaryOp_214a(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256TernaryOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd256TernaryContinuation_91263::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256TernaryOp_ref_ebbdc(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256TernaryContinuation_91263::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnaryOp_372c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnaryOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd256UnaryContinuation_07563::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256UnaryOp_ref_9d894(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256UnaryContinuation_07563::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnpackOp_6be3(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnpackOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimd256UnpackContinuation_8a04d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256UnpackOp_ref_4c22f(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256UnpackContinuation_8a04d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_39df(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SimdPack128To256Op,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSimdPack128To256Continuation_946b5::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_SimdPack128To256Op_ref_bddb9(
            &mut turboshaft_UniformReducerAdapter_ReduceSimdPack128To256Continuation_946b5::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_dd0f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackPointerGreaterThanOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStackPointerGreaterThanContinuation_c6a63::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StackPointerGreaterThanOp_ref_f2ecc(
            &mut turboshaft_UniformReducerAdapter_ReduceStackPointerGreaterThanContinuation_c6a63::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StackSlotOp_815f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackSlotOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStackSlotContinuation_4f419::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StackSlotOp_ref_2599d(
            &mut turboshaft_UniformReducerAdapter_ReduceStackSlotContinuation_4f419::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StaticAssertOp_eb2f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StaticAssertOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStaticAssertContinuation_b5fc7::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StaticAssertOp_ref_2aa28(
            &mut turboshaft_UniformReducerAdapter_ReduceStaticAssertContinuation_b5fc7::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f4f1(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreDataViewElementOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStoreDataViewElementContinuation_6acb3::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StoreDataViewElementOp_ref_4b1cc(
            &mut turboshaft_UniformReducerAdapter_ReduceStoreDataViewElementContinuation_6acb3::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StoreMessageOp_0836(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreMessageOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStoreMessageContinuation_c2907::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StoreMessageOp_ref_c2bb6(
            &mut turboshaft_UniformReducerAdapter_ReduceStoreMessageContinuation_c2907::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StoreOp_ReduceStoreContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStoreContinuation_a11f9::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ReduceInputGraph_OpIndex_StoreOp_ref_f431a(&mut turboshaft_UniformReducerAdapter_ReduceStoreContinuation_a11f9::<TypeInferenceReducer<EmitProjectionReducer_511d>>::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1608(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreTypedElementOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStoreTypedElementContinuation_6e735::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StoreTypedElementOp_ref_f19ab(
            &mut turboshaft_UniformReducerAdapter_ReduceStoreTypedElementContinuation_6e735::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAsWtf16Op_d74d(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAsWtf16Op,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStringAsWtf16Continuation_2e383::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringAsWtf16Op_ref_4b1de(
            &mut turboshaft_UniformReducerAdapter_ReduceStringAsWtf16Continuation_2e383::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAtOp_bb57(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAtOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStringAtContinuation_df29d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringAtOp_ref_be3c5(
            &mut turboshaft_UniformReducerAdapter_ReduceStringAtContinuation_df29d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_20f8(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringComparisonOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStringComparisonContinuation_1de39::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringComparisonOp_ref_f1dbe(
            &mut turboshaft_UniformReducerAdapter_ReduceStringComparisonContinuation_1de39::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringConcatOp_f31e(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringConcatOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStringConcatContinuation_0045f::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringConcatOp_ref_73c34(
            &mut turboshaft_UniformReducerAdapter_ReduceStringConcatContinuation_0045f::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ffef(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStringFromCodePointAtContinuation_a3261::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringFromCodePointAtOp_ref_48e46(
            &mut turboshaft_UniformReducerAdapter_ReduceStringFromCodePointAtContinuation_a3261::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringIndexOfOp_cd1d(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringIndexOfOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStringIndexOfContinuation_51ec5::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringIndexOfOp_ref_cbd0c(
            &mut turboshaft_UniformReducerAdapter_ReduceStringIndexOfContinuation_51ec5::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringLengthOp_e7ff(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringLengthOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStringLengthContinuation_18ba9::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringLengthOp_ref_16cfd(
            &mut turboshaft_UniformReducerAdapter_ReduceStringLengthContinuation_18ba9::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a221(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringLocaleCompareIntlOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStringLocaleCompareIntlContinuation_fb631::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringLocaleCompareIntlOp_ref_4f1bb(
            &mut turboshaft_UniformReducerAdapter_ReduceStringLocaleCompareIntlContinuation_fb631::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a02e(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStringOrOddballStrictEqualContinuation_b9347::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringOrOddballStrictEqualOp_ref_f7edc(
            &mut turboshaft_UniformReducerAdapter_ReduceStringOrOddballStrictEqualContinuation_b9347::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_53c3(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStringPrepareForGetCodeUnitContinuation_b4bf1::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringPrepareForGetCodeUnitOp_ref_4e163(
            &mut turboshaft_UniformReducerAdapter_ReduceStringPrepareForGetCodeUnitContinuation_b4bf1::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringSliceOp_59b2(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSliceOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStringSliceContinuation_2666d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringSliceOp_ref_578b5(
            &mut turboshaft_UniformReducerAdapter_ReduceStringSliceContinuation_2666d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1c7f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSubstringOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStringSubstringContinuation_9ea99::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringSubstringOp_ref_004e9(
            &mut turboshaft_UniformReducerAdapter_ReduceStringSubstringContinuation_9ea99::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_356a(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringToCaseIntlOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStringToCaseIntlContinuation_bdb6d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringToCaseIntlOp_ref_8d07f(
            &mut turboshaft_UniformReducerAdapter_ReduceStringToCaseIntlContinuation_bdb6d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_62e1(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructAtomicRMWOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStructAtomicRMWContinuation_d8659::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StructAtomicRMWOp_ref_a1c25(
            &mut turboshaft_UniformReducerAdapter_ReduceStructAtomicRMWContinuation_d8659::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructGetOp_2b60(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructGetOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStructGetContinuation_84a37::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StructGetOp_ref_0e718(
            &mut turboshaft_UniformReducerAdapter_ReduceStructGetContinuation_84a37::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructSetOp_d38a(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructSetOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceStructSetContinuation_19273::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_StructSetOp_ref_cb715(
            &mut turboshaft_UniformReducerAdapter_ReduceStructSetContinuation_19273::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SwitchOp_91eb(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SwitchOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceSwitchContinuation_f3b33::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_SwitchOp_ref_40c4e(
            &mut turboshaft_UniformReducerAdapter_ReduceSwitchContinuation_f3b33::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TaggedBitcastOp_553d(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TaggedBitcastOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceTaggedBitcastContinuation_d3561::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_TaggedBitcastOp_ref_7a0ea(
            &mut turboshaft_UniformReducerAdapter_ReduceTaggedBitcastContinuation_d3561::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TailCallOp_318c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TailCallOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceTailCallContinuation_bbf0d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_TailCallOp_ref_82b8f(
            &mut turboshaft_UniformReducerAdapter_ReduceTailCallContinuation_bbf0d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_deef(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ToNumberOrNumericOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceToNumberOrNumericContinuation_c4d65::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_ToNumberOrNumericOp_ref_43c8c(
            &mut turboshaft_UniformReducerAdapter_ReduceToNumberOrNumericContinuation_c4d65::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c027(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceTransitionAndStoreArrayElementContinuation_3a4bf::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_TransitionAndStoreArrayElementOp_ref_c4037(
            &mut turboshaft_UniformReducerAdapter_ReduceTransitionAndStoreArrayElementContinuation_3a4bf::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b0c8(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindContinuation_53d65::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_TransitionElementsKindOp_ref_a69eb(
            &mut turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindContinuation_53d65::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3842(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindOrCheckMapContinuation_996cb::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_TransitionElementsKindOrCheckMapOp_ref_abe2d(
            &mut turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindOrCheckMapContinuation_996cb::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TrapIfOp_e28f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TrapIfOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceTrapIfContinuation_f0b55::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_TrapIfOp_ref_bf8ab(
            &mut turboshaft_UniformReducerAdapter_ReduceTrapIfContinuation_f0b55::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_bfbe(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToUntaggedContinuation_1d223::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_TruncateJSPrimitiveToUntaggedOp_ref_21218(
            &mut turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToUntaggedContinuation_1d223::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ecae(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_54647::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_TruncateJSPrimitiveToWord32OrDeoptOp_re_e00a3(
            &mut turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_54647::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TryChangeOp_48e6(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TryChangeOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceTryChangeContinuation_a746b::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_TryChangeOp_ref_4be09(
            &mut turboshaft_UniformReducerAdapter_ReduceTryChangeContinuation_a746b::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_bfce(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TypedArrayLengthOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceTypedArrayLengthContinuation_e8d61::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_TypedArrayLengthOp_ref_3fa56(
            &mut turboshaft_UniformReducerAdapter_ReduceTypedArrayLengthContinuation_e8d61::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_UnreachableOp_bb82(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const UnreachableOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceUnreachableContinuation_8fa79::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_UnreachableOp_ref_fb9c7(
            &mut turboshaft_UniformReducerAdapter_ReduceUnreachableContinuation_8fa79::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0561(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateArrayOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWasmAllocateArrayContinuation_ac231::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmAllocateArrayOp_ref_3ca0a(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmAllocateArrayContinuation_ac231::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f804(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateStructOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWasmAllocateStructContinuation_7942f::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmAllocateStructOp_ref_f464a(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmAllocateStructContinuation_7942f::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a177(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmFXArgBufferOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWasmFXArgBufferContinuation_cb8b3::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmFXArgBufferOp_ref_35c92(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmFXArgBufferContinuation_cb8b3::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_63ca(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmIncCoverageCounterOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWasmIncCoverageCounterContinuation_2af8d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmIncCoverageCounterOp_ref_08008(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmIncCoverageCounterContinuation_2af8d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmRefFuncOp_e4bc(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmRefFuncOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWasmRefFuncContinuation_bd371::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmRefFuncOp_ref_57ae9(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmRefFuncContinuation_bd371::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmStackCheckOp_f729(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmStackCheckOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWasmStackCheckContinuation_4153d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmStackCheckOp_ref_6e76b(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmStackCheckContinuation_4153d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTrapOp_117b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTrapOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWasmTrapContinuation_121e9::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmTrapOp_ref_29ebf(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmTrapContinuation_121e9::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6397(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeAnnotationOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWasmTypeAnnotationContinuation_2a3c1::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmTypeAnnotationOp_ref_726fe(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmTypeAnnotationContinuation_2a3c1::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCastOp_fc95(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCastOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWasmTypeCastContinuation_7ab19::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmTypeCastOp_ref_ea2bc(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmTypeCastContinuation_7ab19::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCheckOp_0311(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCheckOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWasmTypeCheckContinuation_04943::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmTypeCheckOp_ref_43679(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmTypeCheckContinuation_04943::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d69d(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WeakCollectionGetOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWeakCollectionGetContinuation_d5e5f::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WeakCollectionGetOp_ref_64c8d(
            &mut turboshaft_UniformReducerAdapter_ReduceWeakCollectionGetContinuation_d5e5f::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_772e(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word32PairBinopOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWord32PairBinopContinuation_3587b::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Word32PairBinopOp_ref_fdd38(
            &mut turboshaft_UniformReducerAdapter_ReduceWord32PairBinopContinuation_3587b::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64Add3Op_4fcd(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWord64Add3Continuation_343cf::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Word64Add3Op_ref_86f55(
            &mut turboshaft_UniformReducerAdapter_ReduceWord64Add3Continuation_343cf::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fdbe(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWord64AddSub128BinopContinuation_285d3::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Word64AddSub128BinopOp_ref_ef8e2(
            &mut turboshaft_UniformReducerAdapter_ReduceWord64AddSub128BinopContinuation_285d3::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64MulWideOp_3b9b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64MulWideOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWord64MulWideContinuation_3ac9d::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_Word64MulWideOp_ref_1fefd(
            &mut turboshaft_UniformReducerAdapter_ReduceWord64MulWideContinuation_3ac9d::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_de4c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWordBinopDeoptOnOverflowContinuation_9ab05::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WordBinopDeoptOnOverflowOp_ref_f66b4(
            &mut turboshaft_UniformReducerAdapter_ReduceWordBinopDeoptOnOverflowContinuation_9ab05::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordBinopOp_eb8a(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_17761::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WordBinopOp_ref_432ff(
            &mut turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_17761::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordUnaryOp_9928(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordUnaryOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let type_ = Self::GetType(this, ig_index);
            if Type::IsNone(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Unreachable_7a3ee(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_f483
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            } else if !Type::IsInvalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::TryAssembleConstantForType(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_284a7::<
            TypeInferenceReducer<EmitProjectionReducer_511d>,
        >::turboshaft_ReduceInputGraph_OpIndex_WordUnaryOp_ref_246f5(
            &mut turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_284a7::<
                TypeInferenceReducer<EmitProjectionReducer_511d>,
            >::new(this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>),
            ig_index,
            operation,
        )
    }

    /// If {type} is a single value that can be respresented by a constant, this
    /// function returns the index for a corresponding ConstantOp. It returns
    /// OpIndex::Invalid otherwise.
    #[inline]
    pub unsafe fn TryAssembleConstantForType(this: *mut Self, type_: *const Type) -> OpIndex {
        match Type::kind(type_) {
            type_kind::kWord32 => {
                let w32 = *Type::AsWord32(type_);
                let mut c = WordType::<32>::turboshaft_try_get_constant_const_34f31(&raw const w32);
                if c.__Cr_to_bool_const_b2e93() {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Word32Constant_u32_d9bfd(&raw mut (*Self::Asm(this)).base_GraphVisitor_f483.base.base.base.base.base.base.base.base.base.base, *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut c)).base;
                }
            }
            type_kind::kWord64 => {
                let w64 = *Type::AsWord64(type_);
                let mut c = WordType::<64>::turboshaft_try_get_constant_const_73286(&raw const w64);
                if c.__Cr_to_bool_const_b2e93() {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Word64Constant_usize_eb1e9(&raw mut (*Self::Asm(this)).base_GraphVisitor_f483.base.base.base.base.base.base.base.base.base.base, *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut c)).base;
                }
            }
            type_kind::kFloat32 => 'switch: {
                let f32_ = *Type::AsFloat32(type_);
                if FloatType::<32>::has_nan(&raw const f32_) {
                    // In the presence of hole and undefined nans, we cannot replace this
                    // without knowing the bit pattern.
                    break 'switch;
                } else if FloatType::<32>::is_only_minus_zero(&raw const f32_) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Float32Constant_f32_c9b9e(&raw mut (*Self::Asm(this)).base_GraphVisitor_f483.base.base.base.base.base.base.base.base.base.base, -0.0).base;
                } else {
                    let mut c = FloatType::<32>::turboshaft_try_get_constant_const_dae0f(&raw const f32_);
                    if c.__Cr_to_bool_const_b2e93() {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Float32Constant_f32_c9b9e(&raw mut (*Self::Asm(this)).base_GraphVisitor_f483.base.base.base.base.base.base.base.base.base.base, *__Cr_optional_15d95::<f32>::__Cr_op_deref_67575(&raw mut c)).base;
                    }
                }
            }
            type_kind::kFloat64 => 'switch: {
                let f64_ = *Type::AsFloat64(type_);
                if FloatType::<64>::has_nan(&raw const f64_) {
                    // In the presence of hole and undefined nans, we cannot replace this
                    // without knowing the bit pattern.
                    break 'switch;
                } else if FloatType::<64>::is_only_minus_zero(&raw const f64_) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Float64Constant_f64_067e3(&raw mut (*Self::Asm(this)).base_GraphVisitor_f483.base.base.base.base.base.base.base.base.base.base, -0.0).base;
                } else {
                    let mut c = FloatType::<64>::turboshaft_try_get_constant_const_31d8d(&raw const f64_);
                    if c.__Cr_to_bool_const_b2e93() {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Float64Constant_f64_067e3(&raw mut (*Self::Asm(this)).base_GraphVisitor_f483.base.base.base.base.base.base.base.base.base.base, *__Cr_optional_15d95::<f64>::__Cr_op_deref_67575(&raw mut c)).base;
                    }
                }
            }
            _ => {}
        }
        OpIndex::Invalid()
    }

    #[inline]
    pub unsafe fn GetType(this: *mut Self, index: OpIndex) -> Type {
        // Typed optimizations use the types of the input graph.
        TypeInferenceReducer::<EmitProjectionReducer_511d>::GetInputGraphType(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f483.base.base.base.base.base.base,
            index,
        )
    }
}
