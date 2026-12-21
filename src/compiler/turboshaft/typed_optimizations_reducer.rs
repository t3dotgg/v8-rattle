// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typed-optimizations-reducer.h

use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer,
    EmitProjectionReducer,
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
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducer;
use crate::src::compiler::turboshaft::typer::Typer;
use crate::src::compiler::turboshaft::types::{Type, TypeKind};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAbortCSADcheckContinuation, ReduceAllocateContinuation, ReduceAnyConvertExternContinuation,
    ReduceArgumentsLengthContinuation, ReduceArrayAtomicRMWContinuation, ReduceArrayGetContinuation,
    ReduceArrayLengthContinuation, ReduceArraySetContinuation, ReduceAssertNotNullContinuation,
    ReduceAssumeMapContinuation, ReduceAtomicRMWContinuation, ReduceAtomicWord32PairContinuation,
    ReduceBigIntBinopContinuation, ReduceBigIntComparisonContinuation, ReduceBigIntUnaryContinuation,
    ReduceBitcastWord32PairToFloat64Continuation, ReduceBranchContinuation, ReduceCallContinuation,
    ReduceCatchBlockBeginContinuation, ReduceChangeContinuation, ReduceChangeOrDeoptContinuation,
    ReduceCheckEqualsInternalizedStringContinuation, ReduceCheckExceptionContinuation,
    ReduceCheckHomomorphicContinuation, ReduceCheckMaglevTypeContinuation, ReduceCheckMapsContinuation,
    ReduceCheckTurboshaftTypeOfContinuation, ReduceCheckedClosureContinuation, ReduceCommentContinuation,
    ReduceCompareMapsContinuation, ReduceComparisonContinuation, ReduceConstantContinuation, ReduceConvertContinuation,
    ReduceConvertJSPrimitiveToObjectContinuation, ReduceConvertJSPrimitiveToUntaggedContinuation,
    ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation, ReduceConvertUntaggedToJSPrimitiveContinuation,
    ReduceConvertWordToSmiOrDeoptContinuation, ReduceDeadContinuation, ReduceDebugBreakContinuation,
    ReduceDebugPrintContinuation, ReduceDeoptimizeContinuation, ReduceDeoptimizeIfContinuation,
    ReduceDidntThrowContinuation, ReduceDoubleArrayMinMaxContinuation, ReduceEnsureWritableFastElementsContinuation,
    ReduceExternConvertAnyContinuation, ReduceFastApiCallContinuation, ReduceFindOrderedHashEntryContinuation,
    ReduceFloat64SameValueContinuation, ReduceFloatBinopContinuation, ReduceFloatIsContinuation,
    ReduceFloatUnaryContinuation, ReduceFrameConstantContinuation, ReduceFrameStateContinuation,
    ReduceGenericBinopContinuation, ReduceGenericUnopContinuation,
    ReduceGetContinuationPreservedEmbedderDataContinuation, ReduceGlobalGetContinuation, ReduceGlobalSetContinuation,
    ReduceGotoContinuation, ReduceIsNullContinuation, ReduceIsRootConstantContinuation, ReduceJSStackCheckContinuation,
    ReduceLoadContinuation, ReduceLoadDataViewElementContinuation, ReduceLoadDictionaryFieldContinuation,
    ReduceLoadExternalPointerContinuation, ReduceLoadFieldByIndexContinuation, ReduceLoadMessageContinuation,
    ReduceLoadRootRegisterContinuation, ReduceLoadStackArgumentContinuation, ReduceLoadStackPointerContinuation,
    ReduceLoadTrustedPointerContinuation, ReduceLoadTypedElementContinuation,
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
    ReduceSimd256Extract128LaneContinuation, ReduceSimd256LoadTransformContinuation, ReduceSimd256PermqContinuation,
    ReduceSimd256ShiftContinuation, ReduceSimd256ShufdContinuation, ReduceSimd256ShufpsContinuation,
    ReduceSimd256SplatContinuation, ReduceSimd256TernaryContinuation, ReduceSimd256UnaryContinuation,
    ReduceSimd256UnpackContinuation, ReduceSimdPack128To256Continuation, ReduceStackPointerGreaterThanContinuation,
    ReduceStackSlotContinuation, ReduceStaticAssertContinuation, ReduceStoreContinuation,
    ReduceStoreDataViewElementContinuation, ReduceStoreMessageContinuation, ReduceStoreTypedElementContinuation,
    ReduceStringAsWtf16Continuation, ReduceStringAtContinuation, ReduceStringComparisonContinuation,
    ReduceStringConcatContinuation, ReduceStringFromCodePointAtContinuation, ReduceStringIndexOfContinuation,
    ReduceStringLengthContinuation, ReduceStringLocaleCompareIntlContinuation,
    ReduceStringOrOddballStrictEqualContinuation, ReduceStringPrepareForGetCodeUnitContinuation,
    ReduceStringSliceContinuation, ReduceStringSubstringContinuation, ReduceStringToCaseIntlContinuation,
    ReduceStructAtomicRMWContinuation, ReduceStructGetContinuation, ReduceStructSetContinuation,
    ReduceSwitchContinuation, ReduceTaggedBitcastContinuation, ReduceTailCallContinuation,
    ReduceToNumberOrNumericContinuation, ReduceTransitionAndStoreArrayElementContinuation,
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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationsReducer {
    pub base: UniformReducerAdapter<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >,
}

rt::derives!(TypedOptimizationsReducer, base: UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>);

impl TypedOptimizationsReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        UniformReducerAdapter::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        UniformReducerAdapter::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerTypedOptimizationsReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(&self, ig_index: OpIndex, operation: Ptr<BranchOp>) -> OpIndex {
        if !should_skip_optimization_step() {
            let mut condition_type = self.get_type(operation.condition().base);
            if !condition_type.is_invalid() {
                if condition_type.is_none() {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer)
                        .unreachable();
                    return OpIndex::invalid();
                }
                condition_type = Typer::truncate_word32_input(condition_type.p(), true, self.asm().graph_zone()).base;
                // DCHECK(condition_type.is_word32());
                let c = condition_type.as_word32().try_get_constant::<u32>();
                if c.to_bool() {
                    let goto_target: Ptr<Block> =
                        if *c.deref_mut() == 0 { operation.if_false } else { operation.if_true };
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).goto(
                        rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>).map_to_new_graph(goto_target),
                    );
                    return OpIndex::invalid();
                }
            }
        }
        UniformReducerAdapter::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_branch_assembler_emit_projection_reducer_type_inference_reducer(
            self, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_abort_csa_dcheck_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AbortCSADcheckOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceAbortCSADcheckContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_allocate_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AllocateOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceAllocateContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_any_convert_extern_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AnyConvertExternOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceAnyConvertExternContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_arguments_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArgumentsLengthOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceArgumentsLengthContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_atomic_rmw_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayAtomicRMWOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceArrayAtomicRMWContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_get_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayGetOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceArrayGetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayLengthOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceArrayLengthContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_set_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArraySetOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceArraySetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assert_not_null_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssertNotNullOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceAssertNotNullContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assume_map_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssumeMapOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceAssumeMapContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_rmw_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicRMWOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceAtomicRMWContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_word32_pair_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicWord32PairOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceAtomicWord32PairContinuation::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>::new(self.p().cast())).reduce_input_graph_atomic_word32_pair_op_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntBinopOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceBigIntBinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_comparison_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntComparisonOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceBigIntComparisonContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntUnaryOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceBigIntUnaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bitcast_word32_pair_to_float64_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BitcastWord32PairToFloat64Op>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceBitcastWord32PairToFloat64Continuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_branch_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BranchOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceBranchContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_call_op(&self, ig_index: OpIndex, operation: Ptr<CallOp>) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceCallContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_catch_block_begin_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CatchBlockBeginOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceCatchBlockBeginContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceChangeContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOrDeoptOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceChangeOrDeoptContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_equals_internalized_string_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckEqualsInternalizedStringOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceCheckEqualsInternalizedStringContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_exception_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckExceptionOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceCheckExceptionContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, Self>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_homomorphic_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckHomomorphicOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceCheckHomomorphicContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maglev_type_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMaglevTypeOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceCheckMaglevTypeContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maps_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMapsOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceCheckMapsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_turboshaft_type_of_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckTurboshaftTypeOfOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceCheckTurboshaftTypeOfContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_checked_closure_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckedClosureOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceCheckedClosureContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comment_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CommentOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceCommentContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_compare_maps_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CompareMapsOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceCompareMapsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comparison_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ComparisonOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceComparisonContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConstantOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceConstantContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_constant_op_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_object_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToObjectOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceConvertJSPrimitiveToObjectContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceConvertJSPrimitiveToUntaggedContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceConvertContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_untagged_to_js_primitive_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertUntaggedToJSPrimitiveOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceConvertUntaggedToJSPrimitiveContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_word_to_smi_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertWordToSmiOrDeoptOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceConvertWordToSmiOrDeoptContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_dead_op(&self, ig_index: OpIndex, operation: Ptr<DeadOp>) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceDeadContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_break_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugBreakOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceDebugBreakContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_print_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugPrintOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceDebugPrintContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_if_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceDeoptimizeIfContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceDeoptimizeContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_didnt_throw_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DidntThrowOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceDidntThrowContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), Self>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_double_array_min_max_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DoubleArrayMinMaxOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceDoubleArrayMinMaxContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_ensure_writable_fast_elements_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<EnsureWritableFastElementsOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceEnsureWritableFastElementsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_extern_convert_any_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ExternConvertAnyOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceExternConvertAnyContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_fast_api_call_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FastApiCallOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceFastApiCallContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_find_ordered_hash_entry_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FindOrderedHashEntryOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceFindOrderedHashEntryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float64_same_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Float64SameValueOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceFloat64SameValueContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatBinopOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceFloatBinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_float_binop_op_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_is_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatIsOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceFloatIsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatUnaryOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceFloatUnaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameConstantOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceFrameConstantContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_state_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameStateOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceFrameStateContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_generic_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericBinopOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceGenericBinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_generic_unop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericUnopOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceGenericUnopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_get_continuation_preserved_embedder_data_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceGetContinuationPreservedEmbedderDataContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_get_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalGetOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceGlobalGetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_set_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalSetOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceGlobalSetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op(&self, ig_index: OpIndex, operation: Ptr<GotoOp>) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceGotoContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), Self>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_null_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsNullOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceIsNullContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_root_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsRootConstantOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceIsRootConstantContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_js_stack_check_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<JSStackCheckOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceJSStackCheckContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_data_view_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDataViewElementOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceLoadDataViewElementContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_dictionary_field_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDictionaryFieldOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceLoadDictionaryFieldContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_external_pointer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadExternalPointerOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceLoadExternalPointerContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_field_by_index_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadFieldByIndexOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceLoadFieldByIndexContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_message_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadMessageOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceLoadMessageContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_op(&self, ig_index: OpIndex, operation: Ptr<LoadOp>) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceLoadContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_root_register_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadRootRegisterOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceLoadRootRegisterContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_argument_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackArgumentOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceLoadStackArgumentContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_pointer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackPointerOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceLoadStackPointerContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_trusted_pointer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTrustedPointerOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceLoadTrustedPointerContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_typed_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTypedElementOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceLoadTypedElementContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_major_gc_for_compiler_testing_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MajorGCForCompilerTestingOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceMajorGCForCompilerTestingContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_make_tuple_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MakeTupleOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceMakeTupleContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_maybe_grow_fast_elements_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MaybeGrowFastElementsOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceMaybeGrowFastElementsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_barrier_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryBarrierOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceMemoryBarrierContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_copy_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryCopyOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceMemoryCopyContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_fill_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryFillOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceMemoryFillContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_arguments_elements_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArgumentsElementsOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceNewArgumentsElementsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_array_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArrayOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceNewArrayContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_cons_string_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewConsStringOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceNewConsStringContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_null_op(&self, ig_index: OpIndex, operation: Ptr<NullOp>) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceNullContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_numeric_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsNumericValueOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceObjectIsNumericValueContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceObjectIsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_osr_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OsrValueOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceOsrValueContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedBinopOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceOverflowCheckedBinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedUnaryOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceOverflowCheckedUnaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_parameter_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ParameterOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceParameterContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), Self>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_pause_op(&self, ig_index: OpIndex, operation: Ptr<PauseOp>) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReducePauseContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_pending_loop_phi_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PendingLoopPhiOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReducePendingLoopPhiContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), Self>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_phi_op(&self, ig_index: OpIndex, operation: Ptr<PhiOp>) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReducePhiContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), Self>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_prepare_for_loop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PrepareForLoopOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReducePrepareForLoopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_process_wasm_argument_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ProcessWasmArgumentOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceProcessWasmArgumentContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_projection_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ProjectionOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceProjectionContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), Self>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_retain_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RetainOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceRetainContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_return_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ReturnOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceReturnContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_root_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RootConstantOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceRootConstantContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_rtt_canon_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RttCanonOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceRttCanonContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_runtime_abort_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RuntimeAbortOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceRuntimeAbortContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_same_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SameValueOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSameValueContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SelectOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSelectContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_continuation_preserved_embedder_data_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSetContinuationPreservedEmbedderDataContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_stack_pointer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetStackPointerOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSetStackPointerContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_shift_op(&self, ig_index: OpIndex, operation: Ptr<ShiftOp>) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceShiftContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128BinopOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128BinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_simd128_binop_op_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ConstantOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128ConstantContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_extract_lane_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ExtractLaneOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128ExtractLaneContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_lane_memory_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LaneMemoryOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128LaneMemoryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_pair_deinterleave_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadPairDeinterleaveOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128LoadPairDeinterleaveContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_transform_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadTransformOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128LoadTransformContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_move_lane_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128MoveLaneOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128MoveLaneContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_reduce_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReduceOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128ReduceContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_replace_lane_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReplaceLaneOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128ReplaceLaneContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shift_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShiftOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128ShiftContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shuffle_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShuffleOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128ShuffleContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_splat_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128SplatOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128SplatContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_ternary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TernaryOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128TernaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_test_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TestOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128TestContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128UnaryOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd128UnaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256BinopOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd256BinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ConstantOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd256ConstantContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_extract128_lane_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256Extract128LaneOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd256Extract128LaneContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_load_transform_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256LoadTransformOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd256LoadTransformContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_permq_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256PermqOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd256PermqContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shift_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShiftOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd256ShiftContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufd_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufdOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd256ShufdContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufps_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufpsOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd256ShufpsContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_splat_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256SplatOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd256SplatContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_ternary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256TernaryOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd256TernaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnaryOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd256UnaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unpack_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnpackOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimd256UnpackContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd_pack128_to256_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SimdPack128To256Op>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSimdPack128To256Continuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_pointer_greater_than_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackPointerGreaterThanOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStackPointerGreaterThanContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_slot_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackSlotOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStackSlotContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_static_assert_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StaticAssertOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStaticAssertContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_data_view_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreDataViewElementOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStoreDataViewElementContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_message_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreMessageOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStoreMessageContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_op(&self, ig_index: OpIndex, operation: Ptr<StoreOp>) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStoreContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_store_op_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_typed_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreTypedElementOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStoreTypedElementContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_as_wtf16_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAsWtf16Op>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStringAsWtf16Continuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_at_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAtOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStringAtContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_comparison_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringComparisonOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStringComparisonContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_concat_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringConcatOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStringConcatContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_from_code_point_at_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringFromCodePointAtOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStringFromCodePointAtContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_index_of_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringIndexOfOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStringIndexOfContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLengthOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStringLengthContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_locale_compare_intl_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLocaleCompareIntlOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStringLocaleCompareIntlContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_or_oddball_strict_equal_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringOrOddballStrictEqualOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStringOrOddballStrictEqualContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_prepare_for_get_code_unit_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringPrepareForGetCodeUnitOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStringPrepareForGetCodeUnitContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_slice_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSliceOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStringSliceContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_substring_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSubstringOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStringSubstringContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_to_case_intl_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringToCaseIntlOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStringToCaseIntlContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_atomic_rmw_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructAtomicRMWOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStructAtomicRMWContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_get_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructGetOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStructGetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_set_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructSetOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceStructSetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_switch_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SwitchOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceSwitchContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), Self>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tagged_bitcast_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TaggedBitcastOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceTaggedBitcastContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tail_call_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TailCallOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceTailCallContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_to_number_or_numeric_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ToNumberOrNumericOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceToNumberOrNumericContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_and_store_array_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionAndStoreArrayElementOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceTransitionAndStoreArrayElementContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceTransitionElementsKindContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_or_check_map_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOrCheckMapOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceTransitionElementsKindOrCheckMapContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_trap_if_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TrapIfOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceTrapIfContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_untagged_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceTruncateJSPrimitiveToUntaggedContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_word32_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToWord32OrDeoptOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_try_change_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TryChangeOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceTryChangeContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_typed_array_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TypedArrayLengthOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceTypedArrayLengthContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_unreachable_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<UnreachableOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceUnreachableContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_array_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateArrayOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWasmAllocateArrayContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_struct_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateStructOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWasmAllocateStructContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_fx_arg_buffer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmFXArgBufferOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWasmFXArgBufferContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_inc_coverage_counter_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmIncCoverageCounterOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWasmIncCoverageCounterContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_ref_func_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmRefFuncOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWasmRefFuncContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_stack_check_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmStackCheckOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWasmStackCheckContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_trap_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTrapOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWasmTrapContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_annotation_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeAnnotationOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWasmTypeAnnotationContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_cast_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCastOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWasmTypeCastContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_check_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCheckOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWasmTypeCheckContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_weak_collection_get_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WeakCollectionGetOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWeakCollectionGetContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_4::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word32_pair_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word32PairBinopOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWord32PairBinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add3_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64Add3Op>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWord64Add3Continuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add_sub128_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64AddSub128BinopOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWord64AddSub128BinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_mul_wide_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64MulWideOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWord64MulWideContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_deopt_on_overflow_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopDeoptOnOverflowOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWordBinopDeoptOnOverflowContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_3::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWordBinopContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_word_binop_op_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordUnaryOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = self.get_type(ig_index);
            if type_.is_none() {
                // This operation is dead. Remove it.
                // DCHECK(can_be_typed(operation));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer).unreachable();
                return OpIndex::invalid();
            } else if !type_.is_invalid() {
                // See if we can replace the operation by a constant.
                let constant = self.try_assemble_constant_for_type(type_.p());
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        Ptr::to(&mut ReduceWordUnaryContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_op_index_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>(
            ig_index, operation,
        )
    }

    /// If {type} is a single value that can be respresented by a constant, this
    /// function returns the index for a corresponding ConstantOp. It returns
    /// OpIndex::invalid otherwise.
    #[inline]
    pub unsafe fn try_assemble_constant_for_type(&self, type_: Ptr<Type>) -> OpIndex {
        match type_.kind() {
            TypeKind::Word32 => {
                let w32 = *type_.as_word32();
                let c = w32.try_get_constant::<u32>();
                if c.to_bool() {
                    return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer)
                        .word32_constant(*c.deref_mut())
                        .base;
                }
            }
            TypeKind::Word64 => {
                let w64 = *type_.as_word64();
                let c = w64.try_get_constant::<usize>();
                if c.to_bool() {
                    return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer)
                        .word64_constant(*c.deref_mut())
                        .base;
                }
            }
            TypeKind::Float32 => 'switch: {
                let f32_ = *type_.as_float32();
                if f32_.has_nan() {
                    // In the presence of hole and undefined nans, we cannot replace this
                    // without knowing the bit pattern.
                    break 'switch;
                } else if f32_.is_only_minus_zero() {
                    return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer)
                        .float32_constant_f32(-0.0)
                        .base;
                } else {
                    let c = f32_.try_get_constant::<f32>();
                    if c.to_bool() {
                        return rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceTypedOptimizationsReducer
                        )
                        .float32_constant_f32(*c.deref_mut())
                        .base;
                    }
                }
            }
            TypeKind::Float64 => 'switch: {
                let f64_ = *type_.as_float64();
                if f64_.has_nan() {
                    // In the presence of hole and undefined nans, we cannot replace this
                    // without knowing the bit pattern.
                    break 'switch;
                } else if f64_.is_only_minus_zero() {
                    return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTypedOptimizationsReducer)
                        .float64_constant_f64(-0.0)
                        .base;
                } else {
                    let c = f64_.try_get_constant::<f64>();
                    if c.to_bool() {
                        return rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceTypedOptimizationsReducer
                        )
                        .float64_constant_f64(*c.deref_mut())
                        .base;
                    }
                }
            }
            _ => {}
        }
        OpIndex::invalid()
    }

    #[inline]
    pub unsafe fn get_type(&self, index: OpIndex) -> Type {
        // Typed optimizations use the types of the input graph.
        rt::base_after!(
            self.asm(),
            AssemblerData,
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>
        )
        .get_input_graph_type(index)
    }
}
