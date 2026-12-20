// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typed-optimizations-reducer.h

use crate::lib::optional::optional;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer,
    EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::assert_types_reducer::{New, ReduceInputGraph};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp,
    ArraySetOp, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicWord32PairOp, BigIntBinopOp, BigIntComparisonOp,
    BigIntUnaryOp, BitcastWord32PairToFloat64Op, BranchOp, CatchBlockBeginOp, ChangeOp, ChangeOrDeoptOp,
    CheckEqualsInternalizedStringOp, CheckExceptionOp, CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp,
    CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp, CompareMapsOp, ComparisonOp, ConstantOp,
    ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertOp,
    ConvertUntaggedToJSPrimitiveOp, ConvertWordToSmiOrDeoptOp, DeadOp, DebugBreakOp, DebugPrintOp, DeoptimizeIfOp,
    DeoptimizeOp, DidntThrowOp, DoubleArrayMinMaxOp, EnsureWritableFastElementsOp, ExternConvertAnyOp,
    FindOrderedHashEntryOp, Float64SameValueOp, FloatBinopOp, FloatIsOp, FloatUnaryOp, FrameConstantOp, FrameStateOp,
    GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, GotoOp, IsNullOp, IsRootConstantOp,
    JSStackCheckOp, LoadDataViewElementOp, LoadExternalPointerOp, LoadFieldByIndexOp, LoadMessageOp, LoadOp,
    LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp,
    MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp, MemoryCopyOp, MemoryFillOp,
    NewArgumentsElementsOp, NewArrayOp, NewConsStringOp, NullOp, ObjectIsNumericValueOp, ObjectIsOp, OsrValueOp,
    OverflowCheckedBinopOp, OverflowCheckedUnaryOp, ParameterOp, PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp,
    ProcessWasmArgumentOp, ProjectionOp, RetainOp, ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp,
    SelectOp, SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, Simd128BinopOp, Simd128ConstantOp,
    Simd128ExtractLaneOp, Simd128LaneMemoryOp, Simd128LoadPairDeinterleaveOp, Simd128LoadTransformOp,
    Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReplaceLaneOp, Simd128ShiftOp, Simd128ShuffleOp, Simd128SplatOp,
    Simd128TernaryOp, Simd128TestOp, Simd128UnaryOp, Simd256BinopOp, Simd256ConstantOp, Simd256Extract128LaneOp,
    Simd256LoadTransformOp, Simd256ShiftOp, Simd256ShufdOp, Simd256ShufpsOp, Simd256SplatOp, Simd256TernaryOp,
    Simd256UnaryOp, Simd256UnpackOp, SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp,
    StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAsWtf16Op, StringAtOp,
    StringComparisonOp, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp,
    StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp, StringSliceOp, StringSubstringOp, StructAtomicRMWOp,
    StructGetOp, StructSetOp, SwitchOp, TaggedBitcastOp, TailCallOp, TransitionAndStoreArrayElementOp,
    TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TypedArrayLengthOp, UnreachableOp, WasmAllocateArrayOp,
    WasmAllocateStructOp, WasmFXArgBufferOp, WasmIncCoverageCounterOp, WasmRefFuncOp, WasmStackCheckOp, WasmTrapOp,
    WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, WeakCollectionGetOp, Word32PairBinopOp, Word64Add3Op,
    Word64AddSub128BinopOp, Word64MulWideOp, WordBinopDeoptOnOverflowOp, WordBinopOp, WordUnaryOp,
};
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducer;
use crate::src::compiler::turboshaft::typer::Typer;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Type, TypeKind, Word32Type, Word64Type};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAbortCSADcheckContinuation, ReduceAllocateContinuation, ReduceAnyConvertExternContinuation,
    ReduceArgumentsLengthContinuation, ReduceArrayAtomicRMWContinuation, ReduceArrayGetContinuation,
    ReduceArrayLengthContinuation, ReduceArraySetContinuation, ReduceAssertNotNullContinuation,
    ReduceAssumeMapContinuation, ReduceAtomicRMWContinuation, ReduceAtomicWord32PairContinuation,
    ReduceBigIntBinopContinuation, ReduceBigIntComparisonContinuation, ReduceBigIntUnaryContinuation,
    ReduceBitcastWord32PairToFloat64Continuation, ReduceBranchContinuation, ReduceCatchBlockBeginContinuation,
    ReduceChangeContinuation, ReduceChangeOrDeoptContinuation, ReduceCheckEqualsInternalizedStringContinuation,
    ReduceCheckExceptionContinuation, ReduceCheckHomomorphicContinuation, ReduceCheckMaglevTypeContinuation,
    ReduceCheckMapsContinuation, ReduceCheckTurboshaftTypeOfContinuation, ReduceCheckedClosureContinuation,
    ReduceCommentContinuation, ReduceCompareMapsContinuation, ReduceComparisonContinuation, ReduceConstantContinuation,
    ReduceConvertContinuation, ReduceConvertJSPrimitiveToObjectContinuation,
    ReduceConvertJSPrimitiveToUntaggedContinuation, ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation,
    ReduceConvertUntaggedToJSPrimitiveContinuation, ReduceConvertWordToSmiOrDeoptContinuation, ReduceDeadContinuation,
    ReduceDebugBreakContinuation, ReduceDebugPrintContinuation, ReduceDeoptimizeContinuation,
    ReduceDeoptimizeIfContinuation, ReduceDidntThrowContinuation, ReduceDoubleArrayMinMaxContinuation,
    ReduceEnsureWritableFastElementsContinuation, ReduceExternConvertAnyContinuation,
    ReduceFindOrderedHashEntryContinuation, ReduceFloat64SameValueContinuation, ReduceFloatBinopContinuation,
    ReduceFloatIsContinuation, ReduceFloatUnaryContinuation, ReduceFrameConstantContinuation,
    ReduceFrameStateContinuation, ReduceGetContinuationPreservedEmbedderDataContinuation, ReduceGlobalGetContinuation,
    ReduceGlobalSetContinuation, ReduceGotoContinuation, ReduceInputGraphOperation, ReduceIsNullContinuation,
    ReduceIsRootConstantContinuation, ReduceJSStackCheckContinuation, ReduceLoadContinuation,
    ReduceLoadDataViewElementContinuation, ReduceLoadExternalPointerContinuation, ReduceLoadFieldByIndexContinuation,
    ReduceLoadMessageContinuation, ReduceLoadRootRegisterContinuation, ReduceLoadStackArgumentContinuation,
    ReduceLoadStackPointerContinuation, ReduceLoadTrustedPointerContinuation, ReduceLoadTypedElementContinuation,
    ReduceMajorGCForCompilerTestingContinuation, ReduceMakeTupleContinuation, ReduceMaybeGrowFastElementsContinuation,
    ReduceMemoryBarrierContinuation, ReduceMemoryCopyContinuation, ReduceMemoryFillContinuation,
    ReduceNewArgumentsElementsContinuation, ReduceNewArrayContinuation, ReduceNewConsStringContinuation,
    ReduceNullContinuation, ReduceObjectIsContinuation, ReduceObjectIsNumericValueContinuation,
    ReduceOsrValueContinuation, ReduceOverflowCheckedBinopContinuation, ReduceOverflowCheckedUnaryContinuation,
    ReduceParameterContinuation, ReducePauseContinuation, ReducePendingLoopPhiContinuation, ReducePhiContinuation,
    ReducePrepareForLoopContinuation, ReduceProcessWasmArgumentContinuation, ReduceProjectionContinuation,
    ReduceRetainContinuation, ReduceReturnContinuation, ReduceRootConstantContinuation, ReduceRttCanonContinuation,
    ReduceRuntimeAbortContinuation, ReduceSameValueContinuation, ReduceSelectContinuation,
    ReduceSetContinuationPreservedEmbedderDataContinuation, ReduceSetStackPointerContinuation, ReduceShiftContinuation,
    ReduceSimd128BinopContinuation, ReduceSimd128ConstantContinuation, ReduceSimd128ExtractLaneContinuation,
    ReduceSimd128LaneMemoryContinuation, ReduceSimd128LoadPairDeinterleaveContinuation,
    ReduceSimd128LoadTransformContinuation, ReduceSimd128MoveLaneContinuation, ReduceSimd128ReduceContinuation,
    ReduceSimd128ReplaceLaneContinuation, ReduceSimd128ShiftContinuation, ReduceSimd128ShuffleContinuation,
    ReduceSimd128SplatContinuation, ReduceSimd128TernaryContinuation, ReduceSimd128TestContinuation,
    ReduceSimd128UnaryContinuation, ReduceSimd256BinopContinuation, ReduceSimd256ConstantContinuation,
    ReduceSimd256Extract128LaneContinuation, ReduceSimd256LoadTransformContinuation, ReduceSimd256ShiftContinuation,
    ReduceSimd256ShufdContinuation, ReduceSimd256ShufpsContinuation, ReduceSimd256SplatContinuation,
    ReduceSimd256TernaryContinuation, ReduceSimd256UnaryContinuation, ReduceSimd256UnpackContinuation,
    ReduceSimdPack128To256Continuation, ReduceStackPointerGreaterThanContinuation, ReduceStackSlotContinuation,
    ReduceStaticAssertContinuation, ReduceStoreContinuation, ReduceStoreDataViewElementContinuation,
    ReduceStoreMessageContinuation, ReduceStoreTypedElementContinuation, ReduceStringAsWtf16Continuation,
    ReduceStringAtContinuation, ReduceStringComparisonContinuation, ReduceStringConcatContinuation,
    ReduceStringFromCodePointAtContinuation, ReduceStringIndexOfContinuation, ReduceStringLengthContinuation,
    ReduceStringOrOddballStrictEqualContinuation, ReduceStringPrepareForGetCodeUnitContinuation,
    ReduceStringSliceContinuation, ReduceStringSubstringContinuation, ReduceStructAtomicRMWContinuation,
    ReduceStructGetContinuation, ReduceStructSetContinuation, ReduceSwitchContinuation,
    ReduceTaggedBitcastContinuation, ReduceTailCallContinuation, ReduceTransitionAndStoreArrayElementContinuation,
    ReduceTransitionElementsKindContinuation, ReduceTransitionElementsKindOrCheckMapContinuation,
    ReduceTrapIfContinuation, ReduceTruncateJSPrimitiveToUntaggedContinuation,
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation, ReduceTryChangeContinuation,
    ReduceTypedArrayLengthContinuation, ReduceUnreachableContinuation, ReduceWasmAllocateArrayContinuation,
    ReduceWasmAllocateStructContinuation, ReduceWasmFXArgBufferContinuation, ReduceWasmIncCoverageCounterContinuation,
    ReduceWasmRefFuncContinuation, ReduceWasmStackCheckContinuation, ReduceWasmTrapContinuation,
    ReduceWasmTypeAnnotationContinuation, ReduceWasmTypeCastContinuation, ReduceWasmTypeCheckContinuation,
    ReduceWeakCollectionGetContinuation, ReduceWord32PairBinopContinuation, ReduceWord64Add3Continuation,
    ReduceWord64AddSub128BinopContinuation, ReduceWord64MulWideContinuation, ReduceWordBinopContinuation,
    ReduceWordBinopDeoptOnOverflowContinuation, ReduceWordUnaryContinuation, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationsReducer {
    pub base: UniformReducerAdapter<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >,
}

impl TypedOptimizationsReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UniformReducerAdapter::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::construct::<AssemblerTypedOptimizationsReducer, (), AssemblerTypedOptimizationsReducer, (), (), (), ()>(
            this as *mut UniformReducerAdapter<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniformReducerAdapter::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::destroy(
            this as *mut UniformReducerAdapter<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerTypedOptimizationsReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerTypedOptimizationsReducer
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: OpIndex, operation: *const BranchOp) -> OpIndex {
        if !should_skip_optimization_step() {
            let mut condition_type = Self::get_type(this, BranchOp::condition(operation).base);
            if !Type::is_invalid(&raw const condition_type) {
                if Type::is_none(&raw const condition_type) {
                    AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    );
                    return OpIndex::invalid();
                }
                condition_type = Typer::truncate_word32_input(
                    &raw const condition_type,
                    true,
                    AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
                )
                .base;
                let mut c = Word32Type::try_get_constant(Type::as_word32(&raw const condition_type));
                if c.to_bool() {
                    let goto_target: *mut Block = if *optional::<u32>::deref_mut(&raw mut c) == 0 {
                        (*operation).if_false
                    } else {
                        (*operation).if_true
                    };
                    AssemblerOpInterfaceTypedOptimizationsReducer::goto_4::<
                        Self,
                        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                        EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        GraphVisitor::<Self>::map_to_new_graph(
                            (Self::asm(this) as *const u8).add(size_of::<AssemblerData>()) as *const GraphVisitor<Self>,
                            goto_target,
                        ),
                    );
                    return OpIndex::invalid();
                }
            }
        }
        UniformReducerAdapter::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_branch_typed_optimizations_reducer(
            this as *mut UniformReducerAdapter<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >,
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_abort_csa_dcheck_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AbortCSADcheckOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceAbortCSADcheckContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceAbortCSADcheckContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_allocate_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AllocateOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceAllocateContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceAllocateContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_any_convert_extern_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AnyConvertExternOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceAnyConvertExternContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceAnyConvertExternContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_arguments_length_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArgumentsLengthOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceArgumentsLengthContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceArgumentsLengthContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_atomic_rmw_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayAtomicRMWOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceArrayAtomicRMWContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceArrayAtomicRMWContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_get_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayGetOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceArrayGetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceArrayGetContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_length_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayLengthOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceArrayLengthContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceArrayLengthContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_set_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArraySetOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceArraySetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceArraySetContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assert_not_null_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssertNotNullOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceAssertNotNullContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceAssertNotNullContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assume_map_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssumeMapOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceAssumeMapContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceAssumeMapContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_rmw_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicRMWOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceAtomicRMWContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceAtomicRMWContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_word32_pair_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicWord32PairOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceAtomicWord32PairContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceAtomicWord32PairContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntBinopOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceBigIntBinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceBigIntBinopContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_comparison_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntComparisonOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceBigIntComparisonContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceBigIntComparisonContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntUnaryOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceBigIntUnaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceBigIntUnaryContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bitcast_word32_pair_to_float64_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceBitcastWord32PairToFloat64Continuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceBitcastWord32PairToFloat64Continuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_branch_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BranchOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceBranchContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceBranchContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation<Op: Copy, Continuation: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Op,
    ) -> OpIndex
    where
        Continuation: ReduceInputGraph<
                Op,
                UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            > + New<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>,
    {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        <Continuation as ReduceInputGraph<
            Op,
            UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph(
            &mut <Continuation as New<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >>::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_catch_block_begin_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CatchBlockBeginOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceCatchBlockBeginContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_type_inference_reducer(
            &mut ReduceCatchBlockBeginContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceChangeContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceChangeContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_or_deopt_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceChangeOrDeoptContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceChangeOrDeoptContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_equals_internalized_string_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceCheckEqualsInternalizedStringContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceCheckEqualsInternalizedStringContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_exception_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckExceptionOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceCheckExceptionContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_op_index::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), ()>(
            &mut ReduceCheckExceptionContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_homomorphic_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckHomomorphicOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceCheckHomomorphicContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceCheckHomomorphicContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maglev_type_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMaglevTypeOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceCheckMaglevTypeContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceCheckMaglevTypeContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maps_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMapsOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceCheckMapsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceCheckMapsContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_turboshaft_type_of_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckTurboshaftTypeOfOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceCheckTurboshaftTypeOfContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_type_inference_reducer(
            &mut ReduceCheckTurboshaftTypeOfContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_checked_closure_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckedClosureOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceCheckedClosureContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceCheckedClosureContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comment_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CommentOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceCommentContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceCommentContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_compare_maps_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CompareMapsOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceCompareMapsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceCompareMapsContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comparison_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ComparisonOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceComparisonContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceComparisonContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConstantOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceConstantContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_type_inference_reducer(
            &mut ReduceConstantContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_object_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceConvertJSPrimitiveToObjectContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceConvertJSPrimitiveToObjectContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceConvertJSPrimitiveToUntaggedContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceConvertJSPrimitiveToUntaggedContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_or_deopt_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceConvertContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceConvertContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_untagged_to_js_primitive_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceConvertUntaggedToJSPrimitiveContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceConvertUntaggedToJSPrimitiveContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_word_to_smi_or_deopt_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceConvertWordToSmiOrDeoptContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceConvertWordToSmiOrDeoptContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_dead_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeadOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceDeadContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceDeadContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_break_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugBreakOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceDebugBreakContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceDebugBreakContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_print_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugPrintOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceDebugPrintContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceDebugPrintContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_if_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeIfOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceDeoptimizeIfContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceDeoptimizeIfContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceDeoptimizeContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceDeoptimizeContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_didnt_throw_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DidntThrowOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceDidntThrowContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_op_index::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), ()>(
            &mut ReduceDidntThrowContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_double_array_min_max_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceDoubleArrayMinMaxContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceDoubleArrayMinMaxContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_ensure_writable_fast_elements_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceEnsureWritableFastElementsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceEnsureWritableFastElementsContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_extern_convert_any_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ExternConvertAnyOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceExternConvertAnyContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceExternConvertAnyContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_find_ordered_hash_entry_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceFindOrderedHashEntryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceFindOrderedHashEntryContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float64_same_value_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Float64SameValueOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceFloat64SameValueContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceFloat64SameValueContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatBinopOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceFloatBinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_type_inference_reducer(
            &mut ReduceFloatBinopContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_is_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatIsOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceFloatIsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceFloatIsContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatUnaryOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceFloatUnaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceFloatUnaryContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameConstantOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceFrameConstantContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceFrameConstantContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_state_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameStateOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceFrameStateContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceFrameStateContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_get_continuation_preserved_embedder_data_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceGetContinuationPreservedEmbedderDataContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceGetContinuationPreservedEmbedderDataContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_get_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalGetOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceGlobalGetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceGlobalGetContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_set_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalSetOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceGlobalSetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceGlobalSetContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceGotoContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceGotoContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_null_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsNullOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceIsNullContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceIsNullContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_root_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsRootConstantOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceIsRootConstantContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceIsRootConstantContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_js_stack_check_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const JSStackCheckOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceJSStackCheckContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceJSStackCheckContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_data_view_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadDataViewElementOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceLoadDataViewElementContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceLoadDataViewElementContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_external_pointer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadExternalPointerOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceLoadExternalPointerContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceLoadExternalPointerContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_field_by_index_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceLoadFieldByIndexContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceLoadFieldByIndexContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_message_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadMessageOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceLoadMessageContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceLoadMessageContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceLoadContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceLoadContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_root_register_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadRootRegisterOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceLoadRootRegisterContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceLoadRootRegisterContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_argument_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackArgumentOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceLoadStackArgumentContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceLoadStackArgumentContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_pointer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackPointerOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceLoadStackPointerContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceLoadStackPointerContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_trusted_pointer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceLoadTrustedPointerContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceLoadTrustedPointerContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_typed_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTypedElementOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceLoadTypedElementContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceLoadTypedElementContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_major_gc_for_compiler_testing_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceMajorGCForCompilerTestingContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceMajorGCForCompilerTestingContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_make_tuple_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MakeTupleOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceMakeTupleContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceMakeTupleContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_maybe_grow_fast_elements_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceMaybeGrowFastElementsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceMaybeGrowFastElementsContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_barrier_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryBarrierOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceMemoryBarrierContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceMemoryBarrierContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_copy_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryCopyOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceMemoryCopyContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceMemoryCopyContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_fill_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryFillOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceMemoryFillContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceMemoryFillContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_arguments_elements_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceNewArgumentsElementsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceNewArgumentsElementsContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_array_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArrayOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceNewArrayContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceNewArrayContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_cons_string_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewConsStringOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceNewConsStringContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceNewConsStringContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_null_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NullOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceNullContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceNullContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_numeric_value_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsNumericValueOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceObjectIsNumericValueContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceObjectIsNumericValueContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceObjectIsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceObjectIsContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_osr_value_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OsrValueOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceOsrValueContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceOsrValueContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedBinopOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceOverflowCheckedBinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_type_inference_reducer(
            &mut ReduceOverflowCheckedBinopContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedUnaryOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceOverflowCheckedUnaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceOverflowCheckedUnaryContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceParameterContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceParameterContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_pause_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PauseOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReducePauseContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReducePauseContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_pending_loop_phi_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PendingLoopPhiOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReducePendingLoopPhiContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_op_index::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, ()>(
            &mut ReducePendingLoopPhiContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_phi_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PhiOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReducePhiContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_op_index::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, ()>(
            &mut ReducePhiContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_prepare_for_loop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PrepareForLoopOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReducePrepareForLoopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReducePrepareForLoopContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_process_wasm_argument_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ProcessWasmArgumentOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceProcessWasmArgumentContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceProcessWasmArgumentContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_projection_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ProjectionOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceProjectionContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_op_index::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, ()>(
            &mut ReduceProjectionContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_retain_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RetainOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceRetainContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceRetainContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_return_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ReturnOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceReturnContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceReturnContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_root_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RootConstantOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceRootConstantContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceRootConstantContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_rtt_canon_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RttCanonOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceRttCanonContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceRttCanonContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_runtime_abort_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RuntimeAbortOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceRuntimeAbortContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceRuntimeAbortContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_same_value_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SameValueOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSameValueContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceSameValueContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SelectOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSelectContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSelectContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_continuation_preserved_embedder_data_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSetContinuationPreservedEmbedderDataContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceSetContinuationPreservedEmbedderDataContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_stack_pointer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetStackPointerOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSetStackPointerContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSetStackPointerContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_shift_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ShiftOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceShiftContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceShiftContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128BinopOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128BinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceSimd128BinopContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ConstantOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128ConstantContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128ConstantContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_extract_lane_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ExtractLaneOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128ExtractLaneContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128ExtractLaneContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_lane_memory_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LaneMemoryOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128LaneMemoryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128LaneMemoryContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_pair_deinterleave_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128LoadPairDeinterleaveContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128LoadPairDeinterleaveContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128LoadTransformContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128LoadTransformContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_move_lane_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128MoveLaneContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128MoveLaneContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_reduce_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReduceOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128ReduceContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128ReduceContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_replace_lane_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128ReplaceLaneContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128ReplaceLaneContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shift_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShiftOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128ShiftContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128ShiftContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shuffle_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShuffleOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128ShuffleContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128ShuffleContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_splat_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128SplatOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128SplatContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128SplatContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_ternary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TernaryOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128TernaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128TernaryContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_test_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TestOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128TestContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128TestContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128UnaryOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd128UnaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd128UnaryContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256BinopOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd256BinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd256BinopContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ConstantOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd256ConstantContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd256ConstantContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_extract128_lane_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256Extract128LaneOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd256Extract128LaneContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd256Extract128LaneContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd256LoadTransformContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd256LoadTransformContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shift_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShiftOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd256ShiftContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd256ShiftContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufd_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufdOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd256ShufdContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd256ShufdContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufps_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufpsOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd256ShufpsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd256ShufpsContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_splat_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256SplatOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd256SplatContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd256SplatContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_ternary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256TernaryOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd256TernaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd256TernaryContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnaryOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd256UnaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd256UnaryContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unpack_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnpackOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimd256UnpackContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimd256UnpackContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd_pack128_to256_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SimdPack128To256Op,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSimdPack128To256Continuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSimdPack128To256Continuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_pointer_greater_than_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackPointerGreaterThanOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStackPointerGreaterThanContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceStackPointerGreaterThanContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_slot_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackSlotOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStackSlotContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceStackSlotContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_static_assert_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StaticAssertOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStaticAssertContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceStaticAssertContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_data_view_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreDataViewElementOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStoreDataViewElementContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceStoreDataViewElementContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_message_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreMessageOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStoreMessageContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceStoreMessageContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStoreContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceStoreContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_typed_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreTypedElementOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStoreTypedElementContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceStoreTypedElementContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_as_wtf16_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAsWtf16Op,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStringAsWtf16Continuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceStringAsWtf16Continuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_at_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAtOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStringAtContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceStringAtContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_comparison_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringComparisonOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStringComparisonContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceStringComparisonContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_concat_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringConcatOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStringConcatContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceStringConcatContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_from_code_point_at_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStringFromCodePointAtContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceStringFromCodePointAtContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_index_of_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringIndexOfOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStringIndexOfContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceStringIndexOfContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_length_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringLengthOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStringLengthContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceStringLengthContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_or_oddball_strict_equal_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStringOrOddballStrictEqualContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceStringOrOddballStrictEqualContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_prepare_for_get_code_unit_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStringPrepareForGetCodeUnitContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceStringPrepareForGetCodeUnitContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_slice_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSliceOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStringSliceContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceStringSliceContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_substring_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSubstringOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStringSubstringContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceStringSubstringContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_atomic_rmw_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructAtomicRMWOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStructAtomicRMWContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceStructAtomicRMWContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_get_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructGetOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStructGetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceStructGetContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_set_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructSetOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceStructSetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceStructSetContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_switch_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SwitchOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceSwitchContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceSwitchContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tagged_bitcast_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TaggedBitcastOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceTaggedBitcastContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceTaggedBitcastContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tail_call_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TailCallOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceTailCallContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceTailCallContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_and_store_array_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceTransitionAndStoreArrayElementContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceTransitionAndStoreArrayElementContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceTransitionElementsKindContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceTransitionElementsKindContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_or_check_map_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceTransitionElementsKindOrCheckMapContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceTransitionElementsKindOrCheckMapContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_trap_if_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TrapIfOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceTrapIfContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceTrapIfContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_untagged_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceTruncateJSPrimitiveToUntaggedContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceTruncateJSPrimitiveToUntaggedContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_word32_or_deopt_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_try_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TryChangeOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceTryChangeContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceTryChangeContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_typed_array_length_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TypedArrayLengthOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceTypedArrayLengthContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceTypedArrayLengthContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_unreachable_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const UnreachableOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceUnreachableContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceUnreachableContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_array_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateArrayOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWasmAllocateArrayContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWasmAllocateArrayContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_struct_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateStructOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWasmAllocateStructContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWasmAllocateStructContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_fx_arg_buffer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmFXArgBufferOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWasmFXArgBufferContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWasmFXArgBufferContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_inc_coverage_counter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmIncCoverageCounterOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWasmIncCoverageCounterContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceWasmIncCoverageCounterContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_ref_func_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmRefFuncOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWasmRefFuncContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWasmRefFuncContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_stack_check_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmStackCheckOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWasmStackCheckContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWasmStackCheckContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_trap_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTrapOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWasmTrapContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceWasmTrapContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_annotation_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeAnnotationOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWasmTypeAnnotationContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWasmTypeAnnotationContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_cast_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCastOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWasmTypeCastContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWasmTypeCastContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_check_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCheckOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWasmTypeCheckContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWasmTypeCheckContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_weak_collection_get_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WeakCollectionGetOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWeakCollectionGetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_assembler_emit_projection_reducer(
            &mut ReduceWeakCollectionGetContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word32_pair_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word32PairBinopOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWord32PairBinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWord32PairBinopContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWord64Add3Continuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWord64Add3Continuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWord64AddSub128BinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWord64AddSub128BinopContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_mul_wide_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64MulWideOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWord64MulWideContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWord64MulWideContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_deopt_on_overflow_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWordBinopDeoptOnOverflowContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWordBinopDeoptOnOverflowContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWordBinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWordBinopContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordUnaryOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceWordUnaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer(
            &mut ReduceWordUnaryContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }

    /// If {type} is a single value that can be respresented by a constant, this
    /// function returns the index for a corresponding ConstantOp. It returns
    /// OpIndex::invalid otherwise.
    #[inline]
    pub unsafe fn try_assemble_constant_for_type(this: *mut Self, type_: *const Type) -> OpIndex {
        match Type::kind(type_) {
            TypeKind::Word32 => {
                let w32 = *Type::as_word32(type_);
                let mut c = Word32Type::try_get_constant(&raw const w32);
                if c.to_bool() {
                    return AssemblerOpInterfaceTypedOptimizationsReducer::word32_constant_graph_visitor(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        *optional::<u32>::deref_mut(&raw mut c),
                    )
                    .base;
                }
            }
            TypeKind::Word64 => {
                let w64 = *Type::as_word64(type_);
                let mut c = Word64Type::try_get_constant(&raw const w64);
                if c.to_bool() {
                    return AssemblerOpInterfaceTypedOptimizationsReducer::word64_constant_graph_visitor(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        *optional::<usize>::deref_mut(&raw mut c),
                    )
                    .base;
                }
            }
            TypeKind::Float32 => 'switch: {
                let f32_ = *Type::as_float32(type_);
                if Float32Type::has_nan(&raw const f32_) {
                    // In the presence of hole and undefined nans, we cannot replace this
                    // without knowing the bit pattern.
                    break 'switch;
                } else if Float32Type::is_only_minus_zero(&raw const f32_) {
                    return AssemblerOpInterfaceTypedOptimizationsReducer::float32_constant_f32_graph_visitor(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        -0.0,
                    )
                    .base;
                } else {
                    let mut c = Float32Type::try_get_constant(&raw const f32_);
                    if c.to_bool() {
                        return AssemblerOpInterfaceTypedOptimizationsReducer::float32_constant_f32_graph_visitor(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            *optional::<f32>::deref_mut(&raw mut c),
                        )
                        .base;
                    }
                }
            }
            TypeKind::Float64 => 'switch: {
                let f64_ = *Type::as_float64(type_);
                if Float64Type::has_nan(&raw const f64_) {
                    // In the presence of hole and undefined nans, we cannot replace this
                    // without knowing the bit pattern.
                    break 'switch;
                } else if Float64Type::is_only_minus_zero(&raw const f64_) {
                    return AssemblerOpInterfaceTypedOptimizationsReducer::float64_constant_f64_graph_visitor(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        -0.0,
                    )
                    .base;
                } else {
                    let mut c = Float64Type::try_get_constant(&raw const f64_);
                    if c.to_bool() {
                        return AssemblerOpInterfaceTypedOptimizationsReducer::float64_constant_f64_graph_visitor(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            *optional::<f64>::deref_mut(&raw mut c),
                        )
                        .base;
                    }
                }
            }
            _ => {}
        }
        OpIndex::invalid()
    }

    #[inline]
    pub unsafe fn get_type(this: *mut Self, index: OpIndex) -> Type {
        // Typed optimizations use the types of the input graph.
        TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::get_input_graph_type(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), index)
    }
}

rt::forward!(TypedOptimizationsReducer as Construct<(), (), (), (), (), (), (), (), (), ()>: construct(this: *mut Self) = Self::construct);
rt::forward!(TypedOptimizationsReducer as Destroy: destroy(this: *mut Self) = Self::destroy);

#[cfg(not(feature = "libv8.so"))]
impl<Op: Copy, Continuation: Copy>
    ReduceInputGraphOperation<
        Op,
        Continuation,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for TypedOptimizationsReducer
where
    Continuation: ReduceInputGraph<
            Op,
            UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        > + New<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const Op) -> OpIndex {
        TypedOptimizationsReducer::reduce_input_graph_operation::<Op, Continuation>(this, ig_index, operation)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/typed_optimizations_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
