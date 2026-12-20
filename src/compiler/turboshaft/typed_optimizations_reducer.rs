// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typed-optimizations-reducer.h

use crate::lib::__optional::optional::optional_usize;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface_357f, Assembler_GraphVisitor_c1bf};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor_f483;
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
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducer_5838;
use crate::src::compiler::turboshaft::typer::Typer;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Type, Word32Type, Word64Type, type_kind};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_24d3, UniformReducerAdapter_24d3_ReduceAbortCSADcheckContinuation,
    UniformReducerAdapter_24d3_ReduceAllocateContinuation,
    UniformReducerAdapter_24d3_ReduceAnyConvertExternContinuation,
    UniformReducerAdapter_24d3_ReduceArgumentsLengthContinuation,
    UniformReducerAdapter_24d3_ReduceArrayAtomicRMWContinuation, UniformReducerAdapter_24d3_ReduceArrayGetContinuation,
    UniformReducerAdapter_24d3_ReduceArrayLengthContinuation, UniformReducerAdapter_24d3_ReduceArraySetContinuation,
    UniformReducerAdapter_24d3_ReduceAssertNotNullContinuation, UniformReducerAdapter_24d3_ReduceAssumeMapContinuation,
    UniformReducerAdapter_24d3_ReduceAtomicRMWContinuation,
    UniformReducerAdapter_24d3_ReduceAtomicWord32PairContinuation,
    UniformReducerAdapter_24d3_ReduceBigIntBinopContinuation,
    UniformReducerAdapter_24d3_ReduceBigIntComparisonContinuation,
    UniformReducerAdapter_24d3_ReduceBigIntUnaryContinuation,
    UniformReducerAdapter_24d3_ReduceBitcastWord32PairToFloat64Continuation,
    UniformReducerAdapter_24d3_ReduceBranchContinuation, UniformReducerAdapter_24d3_ReduceCallContinuation,
    UniformReducerAdapter_24d3_ReduceCatchBlockBeginContinuation, UniformReducerAdapter_24d3_ReduceChangeContinuation,
    UniformReducerAdapter_24d3_ReduceChangeOrDeoptContinuation,
    UniformReducerAdapter_24d3_ReduceCheckEqualsInternalizedStringContinuation,
    UniformReducerAdapter_24d3_ReduceCheckExceptionContinuation,
    UniformReducerAdapter_24d3_ReduceCheckHomomorphicContinuation,
    UniformReducerAdapter_24d3_ReduceCheckMaglevTypeContinuation,
    UniformReducerAdapter_24d3_ReduceCheckMapsContinuation,
    UniformReducerAdapter_24d3_ReduceCheckTurboshaftTypeOfContinuation,
    UniformReducerAdapter_24d3_ReduceCheckedClosureContinuation, UniformReducerAdapter_24d3_ReduceCommentContinuation,
    UniformReducerAdapter_24d3_ReduceCompareMapsContinuation, UniformReducerAdapter_24d3_ReduceComparisonContinuation,
    UniformReducerAdapter_24d3_ReduceConstantContinuation, UniformReducerAdapter_24d3_ReduceConvertContinuation,
    UniformReducerAdapter_24d3_ReduceConvertJSPrimitiveToObjectContinuation,
    UniformReducerAdapter_24d3_ReduceConvertJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_24d3_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation,
    UniformReducerAdapter_24d3_ReduceConvertUntaggedToJSPrimitiveContinuation,
    UniformReducerAdapter_24d3_ReduceConvertWordToSmiOrDeoptContinuation,
    UniformReducerAdapter_24d3_ReduceDeadContinuation, UniformReducerAdapter_24d3_ReduceDebugBreakContinuation,
    UniformReducerAdapter_24d3_ReduceDebugPrintContinuation, UniformReducerAdapter_24d3_ReduceDeoptimizeContinuation,
    UniformReducerAdapter_24d3_ReduceDeoptimizeIfContinuation, UniformReducerAdapter_24d3_ReduceDidntThrowContinuation,
    UniformReducerAdapter_24d3_ReduceDoubleArrayMinMaxContinuation,
    UniformReducerAdapter_24d3_ReduceEnsureWritableFastElementsContinuation,
    UniformReducerAdapter_24d3_ReduceExternConvertAnyContinuation,
    UniformReducerAdapter_24d3_ReduceFastApiCallContinuation,
    UniformReducerAdapter_24d3_ReduceFindOrderedHashEntryContinuation,
    UniformReducerAdapter_24d3_ReduceFloat64SameValueContinuation,
    UniformReducerAdapter_24d3_ReduceFloatBinopContinuation, UniformReducerAdapter_24d3_ReduceFloatIsContinuation,
    UniformReducerAdapter_24d3_ReduceFloatUnaryContinuation,
    UniformReducerAdapter_24d3_ReduceFrameConstantContinuation,
    UniformReducerAdapter_24d3_ReduceFrameStateContinuation, UniformReducerAdapter_24d3_ReduceGenericBinopContinuation,
    UniformReducerAdapter_24d3_ReduceGenericUnopContinuation,
    UniformReducerAdapter_24d3_ReduceGetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_24d3_ReduceGlobalGetContinuation, UniformReducerAdapter_24d3_ReduceGlobalSetContinuation,
    UniformReducerAdapter_24d3_ReduceGotoContinuation, UniformReducerAdapter_24d3_ReduceIsNullContinuation,
    UniformReducerAdapter_24d3_ReduceIsRootConstantContinuation,
    UniformReducerAdapter_24d3_ReduceJSStackCheckContinuation, UniformReducerAdapter_24d3_ReduceLoadContinuation,
    UniformReducerAdapter_24d3_ReduceLoadDataViewElementContinuation,
    UniformReducerAdapter_24d3_ReduceLoadDictionaryFieldContinuation,
    UniformReducerAdapter_24d3_ReduceLoadExternalPointerContinuation,
    UniformReducerAdapter_24d3_ReduceLoadFieldByIndexContinuation,
    UniformReducerAdapter_24d3_ReduceLoadMessageContinuation,
    UniformReducerAdapter_24d3_ReduceLoadRootRegisterContinuation,
    UniformReducerAdapter_24d3_ReduceLoadStackArgumentContinuation,
    UniformReducerAdapter_24d3_ReduceLoadStackPointerContinuation,
    UniformReducerAdapter_24d3_ReduceLoadTrustedPointerContinuation,
    UniformReducerAdapter_24d3_ReduceLoadTypedElementContinuation,
    UniformReducerAdapter_24d3_ReduceMajorGCForCompilerTestingContinuation,
    UniformReducerAdapter_24d3_ReduceMakeTupleContinuation,
    UniformReducerAdapter_24d3_ReduceMaybeGrowFastElementsContinuation,
    UniformReducerAdapter_24d3_ReduceMemoryBarrierContinuation,
    UniformReducerAdapter_24d3_ReduceMemoryCopyContinuation, UniformReducerAdapter_24d3_ReduceMemoryFillContinuation,
    UniformReducerAdapter_24d3_ReduceNewArgumentsElementsContinuation,
    UniformReducerAdapter_24d3_ReduceNewArrayContinuation, UniformReducerAdapter_24d3_ReduceNewConsStringContinuation,
    UniformReducerAdapter_24d3_ReduceNullContinuation, UniformReducerAdapter_24d3_ReduceObjectIsContinuation,
    UniformReducerAdapter_24d3_ReduceObjectIsNumericValueContinuation,
    UniformReducerAdapter_24d3_ReduceOsrValueContinuation,
    UniformReducerAdapter_24d3_ReduceOverflowCheckedBinopContinuation,
    UniformReducerAdapter_24d3_ReduceOverflowCheckedUnaryContinuation,
    UniformReducerAdapter_24d3_ReduceParameterContinuation, UniformReducerAdapter_24d3_ReducePauseContinuation,
    UniformReducerAdapter_24d3_ReducePendingLoopPhiContinuation, UniformReducerAdapter_24d3_ReducePhiContinuation,
    UniformReducerAdapter_24d3_ReducePrepareForLoopContinuation,
    UniformReducerAdapter_24d3_ReduceProcessWasmArgumentContinuation,
    UniformReducerAdapter_24d3_ReduceProjectionContinuation, UniformReducerAdapter_24d3_ReduceRetainContinuation,
    UniformReducerAdapter_24d3_ReduceReturnContinuation, UniformReducerAdapter_24d3_ReduceRootConstantContinuation,
    UniformReducerAdapter_24d3_ReduceRttCanonContinuation, UniformReducerAdapter_24d3_ReduceRuntimeAbortContinuation,
    UniformReducerAdapter_24d3_ReduceSameValueContinuation, UniformReducerAdapter_24d3_ReduceSelectContinuation,
    UniformReducerAdapter_24d3_ReduceSetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_24d3_ReduceSetStackPointerContinuation, UniformReducerAdapter_24d3_ReduceShiftContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128BinopContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128ConstantContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128ExtractLaneContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128LaneMemoryContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128LoadPairDeinterleaveContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128LoadTransformContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128MoveLaneContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128ReduceContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128ReplaceLaneContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128ShiftContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128ShuffleContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128SplatContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128TernaryContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128TestContinuation,
    UniformReducerAdapter_24d3_ReduceSimd128UnaryContinuation,
    UniformReducerAdapter_24d3_ReduceSimd256BinopContinuation,
    UniformReducerAdapter_24d3_ReduceSimd256ConstantContinuation,
    UniformReducerAdapter_24d3_ReduceSimd256Extract128LaneContinuation,
    UniformReducerAdapter_24d3_ReduceSimd256LoadTransformContinuation,
    UniformReducerAdapter_24d3_ReduceSimd256ShiftContinuation,
    UniformReducerAdapter_24d3_ReduceSimd256ShufdContinuation,
    UniformReducerAdapter_24d3_ReduceSimd256ShufpsContinuation,
    UniformReducerAdapter_24d3_ReduceSimd256SplatContinuation,
    UniformReducerAdapter_24d3_ReduceSimd256TernaryContinuation,
    UniformReducerAdapter_24d3_ReduceSimd256UnaryContinuation,
    UniformReducerAdapter_24d3_ReduceSimd256UnpackContinuation,
    UniformReducerAdapter_24d3_ReduceSimdPack128To256Continuation,
    UniformReducerAdapter_24d3_ReduceStackPointerGreaterThanContinuation,
    UniformReducerAdapter_24d3_ReduceStackSlotContinuation, UniformReducerAdapter_24d3_ReduceStaticAssertContinuation,
    UniformReducerAdapter_24d3_ReduceStoreContinuation,
    UniformReducerAdapter_24d3_ReduceStoreDataViewElementContinuation,
    UniformReducerAdapter_24d3_ReduceStoreMessageContinuation,
    UniformReducerAdapter_24d3_ReduceStoreTypedElementContinuation,
    UniformReducerAdapter_24d3_ReduceStringAsWtf16Continuation, UniformReducerAdapter_24d3_ReduceStringAtContinuation,
    UniformReducerAdapter_24d3_ReduceStringComparisonContinuation,
    UniformReducerAdapter_24d3_ReduceStringConcatContinuation,
    UniformReducerAdapter_24d3_ReduceStringFromCodePointAtContinuation,
    UniformReducerAdapter_24d3_ReduceStringIndexOfContinuation,
    UniformReducerAdapter_24d3_ReduceStringLengthContinuation,
    UniformReducerAdapter_24d3_ReduceStringLocaleCompareIntlContinuation,
    UniformReducerAdapter_24d3_ReduceStringOrOddballStrictEqualContinuation,
    UniformReducerAdapter_24d3_ReduceStringPrepareForGetCodeUnitContinuation,
    UniformReducerAdapter_24d3_ReduceStringSliceContinuation,
    UniformReducerAdapter_24d3_ReduceStringSubstringContinuation,
    UniformReducerAdapter_24d3_ReduceStringToCaseIntlContinuation,
    UniformReducerAdapter_24d3_ReduceStructAtomicRMWContinuation,
    UniformReducerAdapter_24d3_ReduceStructGetContinuation, UniformReducerAdapter_24d3_ReduceStructSetContinuation,
    UniformReducerAdapter_24d3_ReduceSwitchContinuation, UniformReducerAdapter_24d3_ReduceTaggedBitcastContinuation,
    UniformReducerAdapter_24d3_ReduceTailCallContinuation,
    UniformReducerAdapter_24d3_ReduceToNumberOrNumericContinuation,
    UniformReducerAdapter_24d3_ReduceTransitionAndStoreArrayElementContinuation,
    UniformReducerAdapter_24d3_ReduceTransitionElementsKindContinuation,
    UniformReducerAdapter_24d3_ReduceTransitionElementsKindOrCheckMapContinuation,
    UniformReducerAdapter_24d3_ReduceTrapIfContinuation,
    UniformReducerAdapter_24d3_ReduceTruncateJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_24d3_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation,
    UniformReducerAdapter_24d3_ReduceTryChangeContinuation,
    UniformReducerAdapter_24d3_ReduceTypedArrayLengthContinuation,
    UniformReducerAdapter_24d3_ReduceUnreachableContinuation,
    UniformReducerAdapter_24d3_ReduceWasmAllocateArrayContinuation,
    UniformReducerAdapter_24d3_ReduceWasmAllocateStructContinuation,
    UniformReducerAdapter_24d3_ReduceWasmFXArgBufferContinuation,
    UniformReducerAdapter_24d3_ReduceWasmIncCoverageCounterContinuation,
    UniformReducerAdapter_24d3_ReduceWasmRefFuncContinuation,
    UniformReducerAdapter_24d3_ReduceWasmStackCheckContinuation, UniformReducerAdapter_24d3_ReduceWasmTrapContinuation,
    UniformReducerAdapter_24d3_ReduceWasmTypeAnnotationContinuation,
    UniformReducerAdapter_24d3_ReduceWasmTypeCastContinuation,
    UniformReducerAdapter_24d3_ReduceWasmTypeCheckContinuation,
    UniformReducerAdapter_24d3_ReduceWeakCollectionGetContinuation,
    UniformReducerAdapter_24d3_ReduceWord32PairBinopContinuation,
    UniformReducerAdapter_24d3_ReduceWord64Add3Continuation,
    UniformReducerAdapter_24d3_ReduceWord64AddSub128BinopContinuation,
    UniformReducerAdapter_24d3_ReduceWord64MulWideContinuation, UniformReducerAdapter_24d3_ReduceWordBinopContinuation,
    UniformReducerAdapter_24d3_ReduceWordBinopDeoptOnOverflowContinuation,
    UniformReducerAdapter_24d3_ReduceWordUnaryContinuation,
};
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::copies::lib::__optional::optional::{optional_f32, optional_f64, optional_u32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationsReducer_5b99 {
    pub base: UniformReducerAdapter_24d3,
}

impl TypedOptimizationsReducer_5b99 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { UniformReducerAdapter_24d3::ctor(this as *mut UniformReducerAdapter_24d3); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UniformReducerAdapter_24d3::dtor(this as *mut UniformReducerAdapter_24d3); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_c1bf {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_c1bf
    }

    #[inline]
    pub unsafe fn ReduceInputGraphBranch(this: *mut Self, ig_index: OpIndex, operation: *const BranchOp) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let mut condition_type = Self::GetType(this, BranchOp::condition(operation).base);
            if !Type::IsInvalid(&raw const condition_type) {
                if Type::IsNone(&raw const condition_type) {
                    AssemblerOpInterface_357f::Unreachable(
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
                let mut c = Word32Type::try_get_constant(Type::AsWord32(&raw const condition_type));
                if c.to_bool() {
                    let goto_target: *mut Block = if *optional_u32::__Cr_op_deref_7b1ba(&raw mut c) == 0 {
                        (*operation).if_false
                    } else {
                        (*operation).if_true
                    };
                    AssemblerOpInterface_357f::Goto(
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
                        GraphVisitor_f483::MapToNewGraph(
                            &raw const (*Self::Asm(this)).base_GraphVisitor_f483,
                            goto_target,
                        ),
                    );
                    return OpIndex::Invalid();
                }
            }
        }
        UniformReducerAdapter_24d3::ReduceInputGraphBranch(this as *mut UniformReducerAdapter_24d3, ig_index, operation)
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceAbortCSADcheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceAbortCSADcheckContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceAllocateContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceAllocateContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceAnyConvertExternContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceAnyConvertExternContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceArgumentsLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceArgumentsLengthContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceArrayAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceArrayAtomicRMWContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceArrayGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceArrayGetContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceArrayLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceArrayLengthContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceArraySetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceArraySetContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceAssertNotNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceAssertNotNullContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceAssumeMapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceAssumeMapContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceAtomicRMWContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceAtomicWord32PairContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceAtomicWord32PairContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceBigIntBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceBigIntBinopContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceBigIntComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceBigIntComparisonContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceBigIntUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceBigIntUnaryContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceBitcastWord32PairToFloat64Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceBitcastWord32PairToFloat64Continuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceBranchContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceBranchContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceCallContinuation::new(this as *mut TypeInferenceReducer_5838),
            ig_index,
            operation,
        )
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceCatchBlockBeginContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceCatchBlockBeginContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceChangeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceChangeContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceChangeOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceChangeOrDeoptContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceCheckEqualsInternalizedStringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceCheckEqualsInternalizedStringContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceCheckExceptionContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceCheckExceptionContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceCheckHomomorphicContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceCheckHomomorphicContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceCheckMaglevTypeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceCheckMaglevTypeContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceCheckMapsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceCheckMapsContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceCheckTurboshaftTypeOfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceCheckTurboshaftTypeOfContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceCheckedClosureContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceCheckedClosureContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceCommentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceCommentContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceCompareMapsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceCompareMapsContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceComparisonContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceConstantContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceConvertJSPrimitiveToObjectContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceConvertJSPrimitiveToObjectContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceConvertJSPrimitiveToUntaggedContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceConvertJSPrimitiveToUntaggedContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceConvertContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceConvertContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceConvertUntaggedToJSPrimitiveContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceConvertUntaggedToJSPrimitiveContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceConvertWordToSmiOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceConvertWordToSmiOrDeoptContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceDeadContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceDeadContinuation::new(this as *mut TypeInferenceReducer_5838),
            ig_index,
            operation,
        )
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceDebugBreakContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceDebugBreakContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceDebugPrintContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceDebugPrintContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceDeoptimizeIfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceDeoptimizeIfContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceDeoptimizeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceDeoptimizeContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceDidntThrowContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceDidntThrowContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceDoubleArrayMinMaxContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceDoubleArrayMinMaxContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceEnsureWritableFastElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceEnsureWritableFastElementsContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceExternConvertAnyContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceExternConvertAnyContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceFastApiCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceFastApiCallContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceFindOrderedHashEntryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceFindOrderedHashEntryContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceFloat64SameValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceFloat64SameValueContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceFloatBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceFloatBinopContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceFloatIsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceFloatIsContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceFloatUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceFloatUnaryContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceFrameConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceFrameConstantContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceFrameStateContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceFrameStateContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceGenericBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceGenericBinopContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceGenericUnopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceGenericUnopContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceGetContinuationPreservedEmbedderDataContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceGetContinuationPreservedEmbedderDataContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceGlobalGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceGlobalGetContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceGlobalSetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceGlobalSetContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceGotoContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceGotoContinuation::new(this as *mut TypeInferenceReducer_5838),
            ig_index,
            operation,
        )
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceIsNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceIsNullContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceIsRootConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceIsRootConstantContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceJSStackCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceJSStackCheckContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceLoadDataViewElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceLoadDataViewElementContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceLoadDictionaryFieldContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceLoadDictionaryFieldContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceLoadExternalPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceLoadExternalPointerContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceLoadFieldByIndexContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceLoadFieldByIndexContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceLoadMessageContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceLoadMessageContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceLoadContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceLoadContinuation::new(this as *mut TypeInferenceReducer_5838),
            ig_index,
            operation,
        )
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceLoadRootRegisterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceLoadRootRegisterContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceLoadStackArgumentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceLoadStackArgumentContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceLoadStackPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceLoadStackPointerContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceLoadTrustedPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceLoadTrustedPointerContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceLoadTypedElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceLoadTypedElementContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceMajorGCForCompilerTestingContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceMajorGCForCompilerTestingContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceMakeTupleContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceMakeTupleContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceMaybeGrowFastElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceMaybeGrowFastElementsContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceMemoryBarrierContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceMemoryBarrierContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceMemoryCopyContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceMemoryCopyContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceMemoryFillContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceMemoryFillContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceNewArgumentsElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceNewArgumentsElementsContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceNewArrayContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceNewArrayContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceNewConsStringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceNewConsStringContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceNullContinuation::new(this as *mut TypeInferenceReducer_5838),
            ig_index,
            operation,
        )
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceObjectIsNumericValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceObjectIsNumericValueContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceObjectIsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceObjectIsContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceOsrValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceOsrValueContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceOverflowCheckedBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceOverflowCheckedBinopContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceOverflowCheckedUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceOverflowCheckedUnaryContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceParameterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceParameterContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReducePauseContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReducePauseContinuation::new(this as *mut TypeInferenceReducer_5838),
            ig_index,
            operation,
        )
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReducePendingLoopPhiContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReducePendingLoopPhiContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReducePhiContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReducePhiContinuation::new(this as *mut TypeInferenceReducer_5838),
            ig_index,
            operation,
        )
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReducePrepareForLoopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReducePrepareForLoopContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceProcessWasmArgumentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceProcessWasmArgumentContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceProjectionContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceProjectionContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceRetainContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceRetainContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceReturnContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceReturnContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceRootConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceRootConstantContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceRttCanonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceRttCanonContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceRuntimeAbortContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceRuntimeAbortContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSameValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSameValueContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSelectContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSelectContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSetContinuationPreservedEmbedderDataContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSetContinuationPreservedEmbedderDataContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSetStackPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSetStackPointerContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceShiftContinuation::new(this as *mut TypeInferenceReducer_5838),
            ig_index,
            operation,
        )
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128BinopContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128ConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128ConstantContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128ExtractLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128ExtractLaneContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128LaneMemoryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128LaneMemoryContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128LoadPairDeinterleaveContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128LoadPairDeinterleaveContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128LoadTransformContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128LoadTransformContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128MoveLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128MoveLaneContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128ReduceContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128ReduceContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128ReplaceLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128ReplaceLaneContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128ShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128ShiftContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128ShuffleContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128ShuffleContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128SplatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128SplatContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128TernaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128TernaryContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128TestContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128TestContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd128UnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd128UnaryContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd256BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd256BinopContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd256ConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd256ConstantContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd256Extract128LaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd256Extract128LaneContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd256LoadTransformContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd256LoadTransformContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd256ShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd256ShiftContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd256ShufdContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd256ShufdContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd256ShufpsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd256ShufpsContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd256SplatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd256SplatContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd256TernaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd256TernaryContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd256UnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd256UnaryContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimd256UnpackContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimd256UnpackContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSimdPack128To256Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSimdPack128To256Continuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStackPointerGreaterThanContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStackPointerGreaterThanContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStackSlotContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStackSlotContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStaticAssertContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStaticAssertContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStoreDataViewElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStoreDataViewElementContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStoreMessageContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStoreMessageContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStoreContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStoreContinuation::new(this as *mut TypeInferenceReducer_5838),
            ig_index,
            operation,
        )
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStoreTypedElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStoreTypedElementContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStringAsWtf16Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStringAsWtf16Continuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStringAtContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStringAtContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStringComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStringComparisonContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStringConcatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStringConcatContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStringFromCodePointAtContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStringFromCodePointAtContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStringIndexOfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStringIndexOfContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStringLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStringLengthContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStringLocaleCompareIntlContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStringLocaleCompareIntlContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStringOrOddballStrictEqualContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStringOrOddballStrictEqualContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStringPrepareForGetCodeUnitContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStringPrepareForGetCodeUnitContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStringSliceContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStringSliceContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStringSubstringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStringSubstringContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStringToCaseIntlContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStringToCaseIntlContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStructAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStructAtomicRMWContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStructGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStructGetContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceStructSetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceStructSetContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceSwitchContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceSwitchContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceTaggedBitcastContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceTaggedBitcastContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceTailCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceTailCallContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceToNumberOrNumericContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceToNumberOrNumericContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceTransitionAndStoreArrayElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceTransitionAndStoreArrayElementContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceTransitionElementsKindContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceTransitionElementsKindContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceTransitionElementsKindOrCheckMapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceTransitionElementsKindOrCheckMapContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceTrapIfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceTrapIfContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceTruncateJSPrimitiveToUntaggedContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceTruncateJSPrimitiveToUntaggedContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceTryChangeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceTryChangeContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceTypedArrayLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceTypedArrayLengthContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceUnreachableContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceUnreachableContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWasmAllocateArrayContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWasmAllocateArrayContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWasmAllocateStructContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWasmAllocateStructContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWasmFXArgBufferContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWasmFXArgBufferContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWasmIncCoverageCounterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWasmIncCoverageCounterContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWasmRefFuncContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWasmRefFuncContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWasmStackCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWasmStackCheckContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWasmTrapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWasmTrapContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWasmTypeAnnotationContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWasmTypeAnnotationContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWasmTypeCastContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWasmTypeCastContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWasmTypeCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWasmTypeCheckContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWeakCollectionGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWeakCollectionGetContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWord32PairBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWord32PairBinopContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWord64Add3Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWord64Add3Continuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWord64AddSub128BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWord64AddSub128BinopContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWord64MulWideContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWord64MulWideContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWordBinopDeoptOnOverflowContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWordBinopDeoptOnOverflowContinuation::new(
                this as *mut TypeInferenceReducer_5838,
            ),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWordBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWordBinopContinuation::new(this as *mut TypeInferenceReducer_5838),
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
                AssemblerOpInterface_357f::Unreachable(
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
        UniformReducerAdapter_24d3_ReduceWordUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_24d3_ReduceWordUnaryContinuation::new(this as *mut TypeInferenceReducer_5838),
            ig_index,
            operation,
        )
    }

    // If {type} is a single value that can be respresented by a constant, this
    // function returns the index for a corresponding ConstantOp. It returns
    // OpIndex::Invalid otherwise.
    #[inline]
    pub unsafe fn TryAssembleConstantForType(this: *mut Self, type_: *const Type) -> OpIndex {
        match Type::kind(type_) {
            type_kind::kWord32 => {
                let w32 = *Type::AsWord32(type_);
                let mut c = Word32Type::try_get_constant(&raw const w32);
                if c.to_bool() {
                    return AssemblerOpInterface_357f::Word32Constant(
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
                        *optional_u32::__Cr_op_deref_7b1ba(&raw mut c),
                    )
                    .base;
                }
            }
            type_kind::kWord64 => {
                let w64 = *Type::AsWord64(type_);
                let mut c = Word64Type::try_get_constant(&raw const w64);
                if c.__Cr_to_bool_const_8ddb6() {
                    return AssemblerOpInterface_357f::Word64Constant(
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
                        *optional_usize::__Cr_op_deref_ab5e7(&raw mut c),
                    )
                    .base;
                }
            }
            type_kind::kFloat32 => 'switch: {
                let f32_ = *Type::AsFloat32(type_);
                if Float32Type::has_nan(&raw const f32_) {
                    // In the presence of hole and undefined nans, we cannot replace this
                    // without knowing the bit pattern.
                    break 'switch;
                } else if Float32Type::is_only_minus_zero(&raw const f32_) {
                    return AssemblerOpInterface_357f::Float32Constant(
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
                        -0.0,
                    )
                    .base;
                } else {
                    let mut c = Float32Type::try_get_constant(&raw const f32_);
                    if c.to_bool() {
                        return AssemblerOpInterface_357f::Float32Constant(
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
                            *optional_f32::op_deref(&raw mut c),
                        )
                        .base;
                    }
                }
            }
            type_kind::kFloat64 => 'switch: {
                let f64_ = *Type::AsFloat64(type_);
                if Float64Type::has_nan(&raw const f64_) {
                    // In the presence of hole and undefined nans, we cannot replace this
                    // without knowing the bit pattern.
                    break 'switch;
                } else if Float64Type::is_only_minus_zero(&raw const f64_) {
                    return AssemblerOpInterface_357f::Float64Constant(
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
                        -0.0,
                    )
                    .base;
                } else {
                    let mut c = Float64Type::try_get_constant(&raw const f64_);
                    if c.to_bool() {
                        return AssemblerOpInterface_357f::Float64Constant(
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
                            *optional_f64::__Cr_op_deref_d173e(&raw mut c),
                        )
                        .base;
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
        TypeInferenceReducer_5838::GetInputGraphType(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f483.base.base.base.base.base.base,
            index,
        )
    }
}
