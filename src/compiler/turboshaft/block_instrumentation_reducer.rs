// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/block-instrumentation-reducer.cc, src/compiler/turboshaft/block-instrumentation-reducer.h

use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::vector::{
    Vector_Case, Vector_OpIndex, Vector_const_OpIndex, Vector_const_RegisterRepresentation, Vector_const_V_Any,
};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType,
    kInt32Size,
};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_b02a, Assembler_GraphVisitor_a18e, EmitProjectionReducer_8c7c,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Word32_u32, OpIndex, OptionalOpIndex, OptionalV_LazyFrameState, V_Any, V_CallTarget, V_Context,
    V_FixedArray, V_LazyFrameState, V_None_, V_Object, V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer_c8da;
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOp_Kind, ArraySetOp_Kind, AtomicRMWOp_BinOp, AtomicWord32PairOp_Kind, BigIntBinopOp_Kind,
    BigIntComparisonOp_Kind, BigIntUnaryOp_Kind, BranchOp, ChangeOp_Assumption, ChangeOp_Kind, ChangeOrDeoptOp_Kind,
    ComparisonOp_Kind, ConstantOp_Kind, ConstantOp_Storage, ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    ConvertJSPrimitiveToUntaggedOp_UntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind, ConvertOp_Kind,
    ConvertUntaggedToJSPrimitiveOp_InputInterpretation, ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp_InputInterpretation, DoubleArrayMinMaxOp_Kind, FastApiCallParameters,
    FindOrderedHashEntryOp_Kind, FloatBinopOp_Kind, FloatUnaryOp_Kind, FrameConstantOp_Kind, GenericBinopOp_Kind,
    GenericUnopOp_Kind, JSStackCheckOp_Kind, LoadOp_Kind, NewArrayOp_Kind, NumericKind, ObjectIsOp_InputAssumptions,
    ObjectIsOp_Kind, OpEffects, OverflowCheckedBinopOp_Kind, OverflowCheckedUnaryOp_Kind, SameValueOp_Mode,
    SelectOp_Implementation, ShiftOp_Kind, Simd128BinopOp_Kind, Simd128ExtractLaneOp_Kind,
    Simd128LaneMemoryOp_LaneKind, Simd128LaneMemoryOp_Mode, Simd128LoadPairDeinterleaveOp_Kind,
    Simd128LoadTransformOp_TransformKind, Simd128ReduceOp_Kind, Simd128ReplaceLaneOp_Kind, Simd128ShiftOp_Kind,
    Simd128ShuffleOp_Kind, Simd128SplatOp_Kind, Simd128TernaryOp_Kind, Simd128TestOp_Kind, Simd128UnaryOp_Kind,
    Simd256BinopOp_Kind, Simd256LoadTransformOp_TransformKind, Simd256ShiftOp_Kind, Simd256SplatOp_Kind,
    Simd256TernaryOp_Kind, Simd256UnaryOp_Kind, Simd256UnpackOp_Kind, StringAtOp_Kind, StringComparisonOp_Kind,
    StringToCaseIntlOp_Kind, StructSetOp_Kind, TSCallDescriptor, TaggedBitcastOp_Kind,
    TransitionAndStoreArrayElementOp_Kind, TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    TruncateJSPrimitiveToUntaggedOp_UntaggedKind, TryChangeOp_Kind, Word32PairBinopOp_Kind,
    Word64AddSub128BinopOp_Kind, Word64MulWideOp_Kind, WordBinopDeoptOnOverflowOp_Kind, WordBinopOp_Kind,
    WordUnaryOp_Kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_810e, UniformReducerAdapter_9b64,
    UniformReducerAdapter_9b64_ReduceAbortCSADcheckContinuation, UniformReducerAdapter_9b64_ReduceAllocateContinuation,
    UniformReducerAdapter_9b64_ReduceAnyConvertExternContinuation,
    UniformReducerAdapter_9b64_ReduceArgumentsLengthContinuation,
    UniformReducerAdapter_9b64_ReduceArrayAtomicRMWContinuation, UniformReducerAdapter_9b64_ReduceArrayGetContinuation,
    UniformReducerAdapter_9b64_ReduceArrayLengthContinuation, UniformReducerAdapter_9b64_ReduceArraySetContinuation,
    UniformReducerAdapter_9b64_ReduceAssertNotNullContinuation, UniformReducerAdapter_9b64_ReduceAssumeMapContinuation,
    UniformReducerAdapter_9b64_ReduceAtomicRMWContinuation,
    UniformReducerAdapter_9b64_ReduceAtomicWord32PairContinuation,
    UniformReducerAdapter_9b64_ReduceBigIntBinopContinuation,
    UniformReducerAdapter_9b64_ReduceBigIntComparisonContinuation,
    UniformReducerAdapter_9b64_ReduceBigIntUnaryContinuation,
    UniformReducerAdapter_9b64_ReduceBitcastWord32PairToFloat64Continuation,
    UniformReducerAdapter_9b64_ReduceBranchContinuation, UniformReducerAdapter_9b64_ReduceCallContinuation,
    UniformReducerAdapter_9b64_ReduceChangeContinuation, UniformReducerAdapter_9b64_ReduceChangeOrDeoptContinuation,
    UniformReducerAdapter_9b64_ReduceCheckEqualsInternalizedStringContinuation,
    UniformReducerAdapter_9b64_ReduceCheckHomomorphicContinuation,
    UniformReducerAdapter_9b64_ReduceCheckMaglevTypeContinuation,
    UniformReducerAdapter_9b64_ReduceCheckMapsContinuation,
    UniformReducerAdapter_9b64_ReduceCheckTurboshaftTypeOfContinuation,
    UniformReducerAdapter_9b64_ReduceCheckedClosureContinuation, UniformReducerAdapter_9b64_ReduceCommentContinuation,
    UniformReducerAdapter_9b64_ReduceCompareMapsContinuation, UniformReducerAdapter_9b64_ReduceComparisonContinuation,
    UniformReducerAdapter_9b64_ReduceConstantContinuation, UniformReducerAdapter_9b64_ReduceConvertContinuation,
    UniformReducerAdapter_9b64_ReduceConvertJSPrimitiveToObjectContinuation,
    UniformReducerAdapter_9b64_ReduceConvertJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_9b64_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation,
    UniformReducerAdapter_9b64_ReduceConvertUntaggedToJSPrimitiveContinuation,
    UniformReducerAdapter_9b64_ReduceConvertWordToSmiOrDeoptContinuation,
    UniformReducerAdapter_9b64_ReduceDeadContinuation, UniformReducerAdapter_9b64_ReduceDebugBreakContinuation,
    UniformReducerAdapter_9b64_ReduceDebugPrintContinuation, UniformReducerAdapter_9b64_ReduceDeoptimizeContinuation,
    UniformReducerAdapter_9b64_ReduceDeoptimizeIfContinuation,
    UniformReducerAdapter_9b64_ReduceDoubleArrayMinMaxContinuation,
    UniformReducerAdapter_9b64_ReduceEnsureWritableFastElementsContinuation,
    UniformReducerAdapter_9b64_ReduceExternConvertAnyContinuation,
    UniformReducerAdapter_9b64_ReduceFastApiCallContinuation,
    UniformReducerAdapter_9b64_ReduceFindOrderedHashEntryContinuation,
    UniformReducerAdapter_9b64_ReduceFloat64SameValueContinuation,
    UniformReducerAdapter_9b64_ReduceFloatBinopContinuation, UniformReducerAdapter_9b64_ReduceFloatIsContinuation,
    UniformReducerAdapter_9b64_ReduceFloatUnaryContinuation,
    UniformReducerAdapter_9b64_ReduceFrameConstantContinuation,
    UniformReducerAdapter_9b64_ReduceFrameStateContinuation, UniformReducerAdapter_9b64_ReduceGenericBinopContinuation,
    UniformReducerAdapter_9b64_ReduceGenericUnopContinuation,
    UniformReducerAdapter_9b64_ReduceGetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_9b64_ReduceGlobalGetContinuation, UniformReducerAdapter_9b64_ReduceGlobalSetContinuation,
    UniformReducerAdapter_9b64_ReduceGotoContinuation, UniformReducerAdapter_9b64_ReduceIsNullContinuation,
    UniformReducerAdapter_9b64_ReduceIsRootConstantContinuation,
    UniformReducerAdapter_9b64_ReduceJSStackCheckContinuation, UniformReducerAdapter_9b64_ReduceLoadContinuation,
    UniformReducerAdapter_9b64_ReduceLoadDataViewElementContinuation,
    UniformReducerAdapter_9b64_ReduceLoadDictionaryFieldContinuation,
    UniformReducerAdapter_9b64_ReduceLoadExternalPointerContinuation,
    UniformReducerAdapter_9b64_ReduceLoadFieldByIndexContinuation,
    UniformReducerAdapter_9b64_ReduceLoadMessageContinuation,
    UniformReducerAdapter_9b64_ReduceLoadRootRegisterContinuation,
    UniformReducerAdapter_9b64_ReduceLoadStackArgumentContinuation,
    UniformReducerAdapter_9b64_ReduceLoadStackPointerContinuation,
    UniformReducerAdapter_9b64_ReduceLoadTrustedPointerContinuation,
    UniformReducerAdapter_9b64_ReduceLoadTypedElementContinuation,
    UniformReducerAdapter_9b64_ReduceMajorGCForCompilerTestingContinuation,
    UniformReducerAdapter_9b64_ReduceMakeTupleContinuation,
    UniformReducerAdapter_9b64_ReduceMaybeGrowFastElementsContinuation,
    UniformReducerAdapter_9b64_ReduceMemoryBarrierContinuation,
    UniformReducerAdapter_9b64_ReduceMemoryCopyContinuation, UniformReducerAdapter_9b64_ReduceMemoryFillContinuation,
    UniformReducerAdapter_9b64_ReduceNewArgumentsElementsContinuation,
    UniformReducerAdapter_9b64_ReduceNewArrayContinuation, UniformReducerAdapter_9b64_ReduceNewConsStringContinuation,
    UniformReducerAdapter_9b64_ReduceNullContinuation, UniformReducerAdapter_9b64_ReduceObjectIsContinuation,
    UniformReducerAdapter_9b64_ReduceObjectIsNumericValueContinuation,
    UniformReducerAdapter_9b64_ReduceOsrValueContinuation,
    UniformReducerAdapter_9b64_ReduceOverflowCheckedBinopContinuation,
    UniformReducerAdapter_9b64_ReduceOverflowCheckedUnaryContinuation,
    UniformReducerAdapter_9b64_ReducePauseContinuation, UniformReducerAdapter_9b64_ReducePendingLoopPhiContinuation,
    UniformReducerAdapter_9b64_ReducePhiContinuation, UniformReducerAdapter_9b64_ReducePrepareForLoopContinuation,
    UniformReducerAdapter_9b64_ReduceProcessWasmArgumentContinuation,
    UniformReducerAdapter_9b64_ReduceProjectionContinuation, UniformReducerAdapter_9b64_ReduceRetainContinuation,
    UniformReducerAdapter_9b64_ReduceReturnContinuation, UniformReducerAdapter_9b64_ReduceRootConstantContinuation,
    UniformReducerAdapter_9b64_ReduceRttCanonContinuation, UniformReducerAdapter_9b64_ReduceRuntimeAbortContinuation,
    UniformReducerAdapter_9b64_ReduceSameValueContinuation, UniformReducerAdapter_9b64_ReduceSelectContinuation,
    UniformReducerAdapter_9b64_ReduceSetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_9b64_ReduceSetStackPointerContinuation, UniformReducerAdapter_9b64_ReduceShiftContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128BinopContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128ConstantContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128ExtractLaneContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128LaneMemoryContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128LoadPairDeinterleaveContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128LoadTransformContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128MoveLaneContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128ReduceContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128ReplaceLaneContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128ShiftContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128ShuffleContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128SplatContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128TernaryContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128TestContinuation,
    UniformReducerAdapter_9b64_ReduceSimd128UnaryContinuation,
    UniformReducerAdapter_9b64_ReduceSimd256BinopContinuation,
    UniformReducerAdapter_9b64_ReduceSimd256ConstantContinuation,
    UniformReducerAdapter_9b64_ReduceSimd256Extract128LaneContinuation,
    UniformReducerAdapter_9b64_ReduceSimd256LoadTransformContinuation,
    UniformReducerAdapter_9b64_ReduceSimd256ShiftContinuation,
    UniformReducerAdapter_9b64_ReduceSimd256ShufdContinuation,
    UniformReducerAdapter_9b64_ReduceSimd256ShufpsContinuation,
    UniformReducerAdapter_9b64_ReduceSimd256SplatContinuation,
    UniformReducerAdapter_9b64_ReduceSimd256TernaryContinuation,
    UniformReducerAdapter_9b64_ReduceSimd256UnaryContinuation,
    UniformReducerAdapter_9b64_ReduceSimd256UnpackContinuation,
    UniformReducerAdapter_9b64_ReduceSimdPack128To256Continuation,
    UniformReducerAdapter_9b64_ReduceStackPointerGreaterThanContinuation,
    UniformReducerAdapter_9b64_ReduceStackSlotContinuation, UniformReducerAdapter_9b64_ReduceStaticAssertContinuation,
    UniformReducerAdapter_9b64_ReduceStoreContinuation,
    UniformReducerAdapter_9b64_ReduceStoreDataViewElementContinuation,
    UniformReducerAdapter_9b64_ReduceStoreMessageContinuation,
    UniformReducerAdapter_9b64_ReduceStoreTypedElementContinuation,
    UniformReducerAdapter_9b64_ReduceStringAsWtf16Continuation, UniformReducerAdapter_9b64_ReduceStringAtContinuation,
    UniformReducerAdapter_9b64_ReduceStringComparisonContinuation,
    UniformReducerAdapter_9b64_ReduceStringConcatContinuation,
    UniformReducerAdapter_9b64_ReduceStringFromCodePointAtContinuation,
    UniformReducerAdapter_9b64_ReduceStringIndexOfContinuation,
    UniformReducerAdapter_9b64_ReduceStringLengthContinuation,
    UniformReducerAdapter_9b64_ReduceStringLocaleCompareIntlContinuation,
    UniformReducerAdapter_9b64_ReduceStringOrOddballStrictEqualContinuation,
    UniformReducerAdapter_9b64_ReduceStringPrepareForGetCodeUnitContinuation,
    UniformReducerAdapter_9b64_ReduceStringSliceContinuation,
    UniformReducerAdapter_9b64_ReduceStringSubstringContinuation,
    UniformReducerAdapter_9b64_ReduceStringToCaseIntlContinuation,
    UniformReducerAdapter_9b64_ReduceStructAtomicRMWContinuation,
    UniformReducerAdapter_9b64_ReduceStructGetContinuation, UniformReducerAdapter_9b64_ReduceStructSetContinuation,
    UniformReducerAdapter_9b64_ReduceSwitchContinuation, UniformReducerAdapter_9b64_ReduceTaggedBitcastContinuation,
    UniformReducerAdapter_9b64_ReduceTailCallContinuation,
    UniformReducerAdapter_9b64_ReduceToNumberOrNumericContinuation,
    UniformReducerAdapter_9b64_ReduceTransitionAndStoreArrayElementContinuation,
    UniformReducerAdapter_9b64_ReduceTransitionElementsKindContinuation,
    UniformReducerAdapter_9b64_ReduceTransitionElementsKindOrCheckMapContinuation,
    UniformReducerAdapter_9b64_ReduceTrapIfContinuation,
    UniformReducerAdapter_9b64_ReduceTruncateJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_9b64_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation,
    UniformReducerAdapter_9b64_ReduceTryChangeContinuation,
    UniformReducerAdapter_9b64_ReduceTypedArrayLengthContinuation,
    UniformReducerAdapter_9b64_ReduceUnreachableContinuation,
    UniformReducerAdapter_9b64_ReduceWasmAllocateArrayContinuation,
    UniformReducerAdapter_9b64_ReduceWasmAllocateStructContinuation,
    UniformReducerAdapter_9b64_ReduceWasmFXArgBufferContinuation,
    UniformReducerAdapter_9b64_ReduceWasmIncCoverageCounterContinuation,
    UniformReducerAdapter_9b64_ReduceWasmRefFuncContinuation,
    UniformReducerAdapter_9b64_ReduceWasmStackCheckContinuation, UniformReducerAdapter_9b64_ReduceWasmTrapContinuation,
    UniformReducerAdapter_9b64_ReduceWasmTypeAnnotationContinuation,
    UniformReducerAdapter_9b64_ReduceWasmTypeCastContinuation,
    UniformReducerAdapter_9b64_ReduceWasmTypeCheckContinuation,
    UniformReducerAdapter_9b64_ReduceWeakCollectionGetContinuation,
    UniformReducerAdapter_9b64_ReduceWord32PairBinopContinuation,
    UniformReducerAdapter_9b64_ReduceWord64Add3Continuation,
    UniformReducerAdapter_9b64_ReduceWord64AddSub128BinopContinuation,
    UniformReducerAdapter_9b64_ReduceWord64MulWideContinuation, UniformReducerAdapter_9b64_ReduceWordBinopContinuation,
    UniformReducerAdapter_9b64_ReduceWordBinopDeoptOnOverflowContinuation,
    UniformReducerAdapter_9b64_ReduceWordUnaryContinuation,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_d617;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kNoWriteBarrier};
use crate::src::copies::base::flags::CheckMapsFlags;
use crate::src::copies::include::v8_internal::{ExternalPointerTagRange, TrustedPointerTagRange};
use crate::src::copies::lib::__optional::optional::optional_AtomicMemoryOrder;
use crate::src::copies::lib::array::{array_u8_16, array_u8_32};
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle_FeedbackCell, Handle_HeapObject};
use crate::src::handles::maybe_handles::MaybeHandle_Map;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::objects::Object_Conversion;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::trusted_pointer_tag::{TrustedPointerTag, kTrustedPointerNullTag};
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;

pub unsafe fn CreateCountersArray(isolate: *mut Isolate) -> Handle_HeapObject {
    Handle_HeapObject::New(ReadOnlyRoots::new_Isolate_ptr(isolate).basic_block_counters_marker().base.base, isolate)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockInstrumentationReducer_813f {
    pub base: UniformReducerAdapter_9b64,
    pub isolate_: *mut Isolate,
    pub data_: *mut BasicBlockProfilerData,
    pub on_heap_counters_: bool,
    pub operations_emitted_in_current_block_: usize,
    pub counters_array_handle_: Handle_HeapObject,
}

impl BlockInstrumentationReducer_813f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UniformReducerAdapter_9b64::dtor(this as *mut UniformReducerAdapter_9b64); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_a18e {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_a18e
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UniformReducerAdapter_9b64::ctor(this as *mut UniformReducerAdapter_9b64);
        (*this).isolate_ = PipelineData::isolate(Assembler_GraphVisitor_a18e::data(Self::Asm(this)));
        (*this).data_ = OptimizedCompilationInfo::profiler_data(PipelineData::info(Assembler_GraphVisitor_a18e::data(
            Self::Asm(this),
        )));
        (*this).on_heap_counters_ =
            !(*this).isolate_.is_null() && Isolate::IsGeneratingEmbeddedBuiltins((*this).isolate_);
        (*this).operations_emitted_in_current_block_ = 0;
        (*this).counters_array_handle_ = Handle_HeapObject::new();
        if (*this).on_heap_counters_ {
            (*this).counters_array_handle_ = CreateCountersArray((*this).isolate_);
        }
    }

    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_d617::Bind(this as *mut ValueNumberingReducer_d617, new_block);
        let block_number = Block::index(new_block).id() as i32;
        BasicBlockProfilerData::SetBlockId((*this).data_, block_number as usize, block_number);
        // Reset counter.
        (*this).operations_emitted_in_current_block_ = 0;
    }

    #[inline]
    pub unsafe fn ReduceOperation_114_f3f1(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceAbortCSADcheckContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_184_018d(
        this: *mut Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceAllocateContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_b89c(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_21_eb4e(this: *mut Self, args: OpIndex, args_2: SharedFlag, args_3: bool) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceAnyConvertExternContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_SharedFlag_bool(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_118_215d(this: *mut Self, args: ArgumentsLengthOp_Kind, args_2: i32) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceArgumentsLengthContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_Kind_i32(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_29_4d55(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOp_BinOp,
        args_6: ValueType,
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceArrayAtomicRMWContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_b2b1(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn ReduceOperation_27_6689(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional_AtomicMemoryOrder,
        args_6: SharedFlag,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceArrayGetContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_976f(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn ReduceOperation_30_5531(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceArrayLengthContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_8976(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_28_730b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: SharedFlag,
        args_6: optional_AtomicMemoryOrder,
        args_7: WriteBarrierKind,
        args_8: ArraySetOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceArraySetContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_a335(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn ReduceOperation_17_473c(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceAssertNotNullContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_42da(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_108_7d68(this: *mut Self, args: OpIndex, args_2: ZoneCompactSet_MapRef) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceAssumeMapContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_ZoneCompactSet_MapRef(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_109_eca0(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOp_BinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceAtomicRMWContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_a249(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn ReduceOperation_110_d61c(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOp_Kind,
        args_8: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceAtomicWord32PairContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_8f45(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn ReduceOperation_119_3c9d(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceBigIntBinopContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_OpIndex_Kind(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_120_dbe6(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceBigIntComparisonContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_121_a6b6(this: *mut Self, args: OpIndex, args_2: BigIntUnaryOp_Kind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceBigIntUnaryContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Kind(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_78_ce3c(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceBitcastWord32PairToFloat64Continuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_5_2289(
        this: *mut Self,
        args: V_Word32,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceBranchContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_V_Word32_4f74(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_102_7537(
        this: *mut Self,
        args: V_CallTarget,
        args_2: OptionalV_LazyFrameState,
        args_3: Vector_OpIndex,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceCallContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_V_CallTarget_45b3(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_c6d2(
        this: *mut Self,
        args: OpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceChangeContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Kind_d3dc(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_133_9f1b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOp_Kind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceChangeOrDeoptContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_06e7(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_124_ca60(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceCheckEqualsInternalizedStringContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_125_0506(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceCheckHomomorphicContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_e221(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn ReduceOperation_176_512e(this: *mut Self, args: OpIndex, args_2: NodeType) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceCheckMaglevTypeContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_NodeType(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_126_36bd(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet_MapRef,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceCheckMapsContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_24eb(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn ReduceOperation_175_920d(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceCheckTurboshaftTypeOfContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_d17d(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_122_beb9(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle_FeedbackCell,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceCheckedClosureContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_e4c5(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_112_b408(this: *mut Self, args: *const i8) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceCommentContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_const_i8_ptr(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_127_906e(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet_MapRef,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceCompareMapsContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_3c8b(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_75_e8ae(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceComparisonContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_a9bf(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_75_257f(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceComparisonContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_V_Word32_1f6f(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_2386(this: *mut Self, args: ConstantOp_Kind, args_2: usize) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceConstantContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_Kind_usize(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_2ebb(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceConstantContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_Kind_Storage(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_134_82f7(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertOp_Kind,
        args_3: ConvertOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceConvertContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Kind_Kind(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_135_d7d6(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceConvertJSPrimitiveToObjectContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_d2cf(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_136_de33(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceConvertJSPrimitiveToUntaggedContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_ba66(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_137_2b25(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_aa73(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn ReduceOperation_138_707e(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceConvertUntaggedToJSPrimitiveContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_2e02(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_139_4518(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOp_InputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceConvertWordToSmiOrDeoptContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_c0a4(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_113_ReduceDeadContinuation(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceDeadContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce()
    }

    #[inline]
    pub unsafe fn ReduceOperation_107_ReduceDebugBreakContinuation(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceDebugBreakContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce()
    }

    #[inline]
    pub unsafe fn ReduceOperation_174_4e42(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceDebugPrintContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_70d8(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_7_05b6(
        this: *mut Self,
        args: OpIndex,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceDeoptimizeContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_8631(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_93_e00c(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceDeoptimizeIfContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_bf52(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_142_9398(
        this: *mut Self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceDoubleArrayMinMaxContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_Kind(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_143_622a(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceEnsureWritableFastElementsContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_22_6f4a(this: *mut Self, args: OpIndex, args_2: bool) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceExternConvertAnyContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_bool(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_144_521b(
        this: *mut Self,
        args: V_LazyFrameState,
        args_2: OpIndex,
        args_3: V_Context,
        args_4: Vector_OpIndex,
        args_5: *const FastApiCallParameters,
        args_6: Vector_const_RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceFastApiCallContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_V_LazyFrameState_d724(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn ReduceOperation_145_9d53(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceFindOrderedHashEntryContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_131_a0e1(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceFloat64SameValueContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_65_5077(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceFloatBinopContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_0752(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_128_20b6(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceFloatIsContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_3daa(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_73_0ec7(
        this: *mut Self,
        args: OpIndex,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceFloatUnaryContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Kind_FloatRepresentation(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_92_734d(this: *mut Self, args: FrameConstantOp_Kind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceFrameConstantContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_Kind(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_101_3966(
        this: *mut Self,
        args: Vector_const_OpIndex,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceFrameStateContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_53a0(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_101_9c9e(
        this: *mut Self,
        args: Vector_OpIndex,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceFrameStateContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_Vector_OpIndex_7a75(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_178_ed8b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOp_Kind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceGenericBinopContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_6324(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn ReduceOperation_179_ba0d(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOp_Kind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceGenericUnopContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_b838(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_116_4d8b(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceGetContinuationPreservedEmbedderDataContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce()
    }

    #[inline]
    pub unsafe fn ReduceOperation_11_474f(this: *mut Self, args: OpIndex, args_2: *const WasmGlobal) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceGlobalGetContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_const_WasmGlobal_ptr(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_12_e252(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const WasmGlobal,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceGlobalSetContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_ac77(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_1_9384(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceGotoContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_Block_ptr_bool(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_16_edc7(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceIsNullContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_ValueType(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_14_0480(this: *mut Self, args: OpIndex, args_2: RootIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceIsRootConstantContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_RootIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_186_cc57(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceJSStackCheckContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OptionalOpIndex_Kind(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_84_563a(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOp_Kind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceLoadContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_191c(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn ReduceOperation_147_5875(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceLoadDataViewElementContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_0024(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_183_4779(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceLoadDictionaryFieldContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_df3d(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn ReduceOperation_187_7af6(this: *mut Self, args: OpIndex, args_2: ExternalPointerTagRange) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceLoadExternalPointerContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_ExternalPointerTagRange(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_148_f3d2(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceLoadFieldByIndexContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_149_e836(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceLoadMessageContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_83_85d2(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceLoadRootRegisterContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce()
    }

    #[inline]
    pub unsafe fn ReduceOperation_150_ab93(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceLoadStackArgumentContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_95_5bb0(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceLoadStackPointerContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce()
    }

    #[inline]
    pub unsafe fn ReduceOperation_85_363f(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOp_Kind,
        args_4: TrustedPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceLoadTrustedPointerContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_5577(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_151_0b5c(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceLoadTypedElementContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_b299(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_185_3483(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceMajorGCForCompilerTestingContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce()
    }

    #[inline]
    pub unsafe fn ReduceOperation_105_a7d4(this: *mut Self, args: Vector_const_V_Any) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceMakeTupleContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_Vector_const_V_Any(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_105_0c12(this: *mut Self, args: Vector_OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceMakeTupleContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_Vector_OpIndex(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_155_c50b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceMaybeGrowFastElementsContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_55ab(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn ReduceOperation_111_49b7(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceMemoryBarrierContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_AtomicMemoryOrder(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_97_06da(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceMemoryCopyContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_98_95bc(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceMemoryFillContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_156_aea1(
        this: *mut Self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceNewArgumentsElementsContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_CreateArgumentsType_i32(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_157_6c5d(
        this: *mut Self,
        args: OpIndex,
        args_2: NewArrayOp_Kind,
        args_3: AllocationType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceNewArrayContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Kind_AllocationType(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_170_9084(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceNewConsStringContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_15_cb82(this: *mut Self, args: ValueType) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceNullContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_ValueType(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_129_b6c6(
        this: *mut Self,
        args: OpIndex,
        args_2: ObjectIsOp_Kind,
        args_3: ObjectIsOp_InputAssumptions,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceObjectIsContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Kind_InputAssumptions(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_130_867e(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceObjectIsNumericValueContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_9dc4(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_89_1d9c(this: *mut Self, args: i32) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceOsrValueContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_i32(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_70_b9d6(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceOverflowCheckedBinopContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_50d9(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_72_f3f5(
        this: *mut Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceOverflowCheckedUnaryContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_Kind_WordRepresentation(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_115_ReducePauseContinuation(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReducePauseContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce()
    }

    #[inline]
    pub unsafe fn ReduceOperation_81_661f(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReducePendingLoopPhiContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_RegisterRepresentation(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_100_efd1(
        this: *mut Self,
        args: Vector_const_OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReducePhiContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_2721(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_177_1c38(this: *mut Self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReducePrepareForLoopContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_FeedbackSource(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_36_f894(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceProcessWasmArgumentContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_106_d6b0(
        this: *mut Self,
        args: V_Any,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceProjectionContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_V_Any_u16_RegisterRepresentation(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_87_4238(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceRetainContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_4_6212(this: *mut Self, args: OpIndex, args_2: Vector_OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceReturnContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Vector_OpIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_13_7b8e(this: *mut Self, args: RootIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceRootConstantContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_RootIndex(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_18_8b79(this: *mut Self, args: OpIndex, args_2: ModuleTypeIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceRttCanonContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_ModuleTypeIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_18_4a85(this: *mut Self, args: V_FixedArray, args_2: ModuleTypeIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceRttCanonContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_V_FixedArray_ModuleTypeIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_158_7710(this: *mut Self, args: AbortReason) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceRuntimeAbortContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_AbortReason(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_132_615f(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOp_Mode,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSameValueContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_Mode(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_80_3459(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSelectContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_3814(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn ReduceOperation_117_efdb(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSetContinuationPreservedEmbedderDataContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_96_16ae(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSetStackPointerContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_74_5f4a(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceShiftContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_9b0a(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_74_5749(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceShiftContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_V_Word64_e7b6(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_38_f3c9(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128BinopContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_37_f57e(this: *mut Self, args: array_u8_16) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128ConstantContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_array_u8_16(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_45_b370(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOp_Kind,
        args_3: u8,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128ExtractLaneContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_Kind_u8(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_48_3f87(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128LaneMemoryOp_Mode,
        args_5: LoadOp_Kind,
        args_6: Simd128LaneMemoryOp_LaneKind,
        args_7: u8,
        args_8: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128LaneMemoryContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_5142(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn ReduceOperation_63_8bb0(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOp_Kind,
        args_4: Simd128LoadPairDeinterleaveOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128LoadPairDeinterleaveContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_Kind_Kind(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_49_47aa(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOp_Kind,
        args_4: Simd128LoadTransformOp_TransformKind,
        args_5: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128LoadTransformContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_d990(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_47_e4b5(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOp_Kind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128MoveLaneContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_Kind_u8_u8(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_40_861d(this: *mut Self, args: OpIndex, args_2: Simd128ReduceOp_Kind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128ReduceContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_Kind(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_46_70e5(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOp_Kind,
        args_4: u8,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128ReplaceLaneContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_Kind_u8(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_41_afd1(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128ShiftContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_50_3065(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOp_Kind,
        args_4: array_u8_16,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128ShuffleContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_Kind_array_u8_16(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_43_f27b(this: *mut Self, args: OpIndex, args_2: Simd128SplatOp_Kind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128SplatContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Kind(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_44_d012(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128TernaryContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_OpIndex_Kind(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_42_dc6d(this: *mut Self, args: OpIndex, args_2: Simd128TestOp_Kind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128TestContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Kind(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_39_573c(this: *mut Self, args: OpIndex, args_2: Simd128UnaryOp_Kind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd128UnaryContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Kind(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_55_8c67(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd256BinopContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_51_45bf(this: *mut Self, args: array_u8_32) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd256ConstantContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_array_u8_32(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_52_2ef7(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd256Extract128LaneContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_u8(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_53_e1f6(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOp_Kind,
        args_4: Simd256LoadTransformOp_TransformKind,
        args_5: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd256LoadTransformContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_1520(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_56_1a3a(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd256ShiftContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_60_538b(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd256ShufdContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_u8(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_61_5408(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: u8) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd256ShufpsContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_u8(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_58_ff82(this: *mut Self, args: OpIndex, args_2: Simd256SplatOp_Kind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd256SplatContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Kind(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_57_d67a(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd256TernaryContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_OpIndex_Kind(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_54_2836(this: *mut Self, args: OpIndex, args_2: Simd256UnaryOp_Kind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd256UnaryContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Kind(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_62_02e1(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimd256UnpackContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_59_107c(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSimdPack128To256Continuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_90_1c3b(this: *mut Self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStackPointerGreaterThanContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_StackCheckKind(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_91_6ec7(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStackSlotContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_i32_i32_bool(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_159_c5fa(this: *mut Self, args: OpIndex, args_2: *const i8) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStaticAssertContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_const_i8_ptr(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_86_cd61(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOp_Kind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_AtomicMemoryOrder,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStoreContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_e8db(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }

    #[inline]
    pub unsafe fn ReduceOperation_152_664d(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStoreDataViewElementContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_da44(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn ReduceOperation_153_a29e(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStoreMessageContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_154_b62d(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStoreTypedElementContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_1527(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn ReduceOperation_34_3c32(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStringAsWtf16Continuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_160_9315(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStringAtContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_161_c4eb(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStringComparisonContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_162_8691(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStringConcatContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_163_d0d8(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStringFromCodePointAtContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_164_4527(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStringIndexOfContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_165_c166(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStringLengthContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_180_ea1d(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStringLocaleCompareIntlContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_1b38(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn ReduceOperation_166_7ee0(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStringOrOddballStrictEqualContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_35_bb55(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStringPrepareForGetCodeUnitContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_169_d805(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStringSliceContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_168_8b32(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStringSubstringContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_181_91a8(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOp_Kind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStringToCaseIntlContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_0e0c(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_26_969b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: AtomicRMWOp_BinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStructAtomicRMWContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_baea(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn ReduceOperation_24_4973(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional_AtomicMemoryOrder,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStructGetContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_19c8(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn ReduceOperation_25_c390(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional_AtomicMemoryOrder,
        args_9: WriteBarrierKind,
        args_10: StructSetOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceStructSetContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_911e(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }

    #[inline]
    pub unsafe fn ReduceOperation_6_7096(
        this: *mut Self,
        args: V_Word32,
        args_2: Vector_Case,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceSwitchContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_V_Word32_c43c(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_79_3a72(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceTaggedBitcastContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_7b70(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_2_9d1f(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector_OpIndex,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceTailCallContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_8490(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_182_7641(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Object_Conversion,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceToNumberOrNumericContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_ad34(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_171_07ce(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOp_Kind,
        args_5: MaybeHandle_Map,
        args_6: MaybeHandle_Map,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceTransitionAndStoreArrayElementContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_de01(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn ReduceOperation_172_1b58(this: *mut Self, args: OpIndex, args_2: ElementsTransition) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceTransitionElementsKindContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_ElementsTransition(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_173_9a15(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceTransitionElementsKindOrCheckMapContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_cc59(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_94_ec8d(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceTrapIfContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_bb7f(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_140_3696(
        this: *mut Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceTruncateJSPrimitiveToUntaggedContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_7ec5(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_141_04c2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_f298(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_77_4198(
        this: *mut Self,
        args: OpIndex,
        args_2: TryChangeOp_Kind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceTryChangeContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Kind_2338(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_167_da68(this: *mut Self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceTypedArrayLengthContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_ElementsKind(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_3_ReduceUnreachableContinuation(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceUnreachableContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce()
    }

    #[inline]
    pub unsafe fn ReduceOperation_31_9ee9(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWasmAllocateArrayContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_98f2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_32_fd15(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWasmAllocateStructContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_3b84(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_99_d9de(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWasmFXArgBufferContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce()
    }

    #[inline]
    pub unsafe fn ReduceOperation_10_57e2(this: *mut Self, args: usize) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWasmIncCoverageCounterContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_usize(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_33_7abc(this: *mut Self, args: OpIndex, args_2: u32) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWasmRefFuncContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_u32(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_9_0c0f(this: *mut Self, args: JSStackCheckOp_Kind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWasmStackCheckContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_Kind(args)
    }

    #[inline]
    pub unsafe fn ReduceOperation_8_d3d4(this: *mut Self, args: OptionalOpIndex, args_2: TrapId) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWasmTrapContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OptionalOpIndex_TrapId(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_23_6a20(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWasmTypeAnnotationContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_ValueType(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_20_3aa1(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWasmTypeCastContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_1cd8(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_19_7cf6(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWasmTypeCheckContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_6704(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_146_3e2f(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWeakCollectionGetContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceOperation_66_9de9(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWord32PairBinopContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_126b(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_68_d622(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWord64Add3Continuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_67_1736(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWord64AddSub128BinopContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_100d(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceOperation_69_813d(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOp_Kind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWord64MulWideContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceOperation_64_38d9(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWordBinopContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_OpIndex_dc67(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_64_9fa6(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWordBinopContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_V_Word32_7813(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_64_af0a(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word64,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWordBinopContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_V_Word64_4f1d(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceOperation_123_adb7(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOp_Kind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWordBinopDeoptOnOverflowContinuation::new(
            this as *mut LoadStoreSimplificationReducer_c8da,
        )
        .Reduce_OpIndex_OpIndex_af10(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn ReduceOperation_71_f2fd(
        this: *mut Self,
        args: OpIndex,
        args_2: WordUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v_1 = (*this).operations_emitted_in_current_block_;
        (*this).operations_emitted_in_current_block_ = v_1.wrapping_add(1);
        if 0 == v_1 {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = Block::index(Assembler_GraphVisitor_a18e::current_block(Self::Asm(this))).id() as i32;
            Self::EmitBlockInstrumentation(this, block_number);
        }
        UniformReducerAdapter_9b64_ReduceWordUnaryContinuation::new(this as *mut LoadStoreSimplificationReducer_c8da)
            .Reduce_OpIndex_Kind_WordRepresentation(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceParameter(
        this: *mut Self,
        parameter_index: i32,
        rep: RegisterRepresentation,
        debug_name: *const i8,
    ) -> V_Object {
        // Skip generic callback as we don't want to emit instrumentation BEFORE
        // this operation.
        V_Object::new_OpIndex(UniformReducerAdapter_810e::ReduceParameter_i32_f426(
            this as *mut UniformReducerAdapter_810e,
            parameter_index,
            rep,
            debug_name,
        ))
    }

    #[inline]
    pub unsafe fn ReduceCatchBlockBegin(this: *mut Self) -> V_Any {
        // Skip generic callback as we don't want to emit instrumentation BEFORE
        // this operation.
        V_Any::new_Object(EmitProjectionReducer_8c7c::ReduceCatchBlockBegin(this as *mut EmitProjectionReducer_8c7c))
    }

    #[inline]
    pub unsafe fn LoadCounterValue(this: *mut Self, block_number: i32) -> V_Word32 {
        let mut offset_to_counter_value: i32 = block_number.wrapping_mul(kInt32Size);
        if (*this).on_heap_counters_ {
            offset_to_counter_value = offset_to_counter_value.wrapping_add(ByteArray::OffsetOfDataStart_ByteArray());
            // Allocation is disallowed here, so rather than referring to an actual
            // counters array, create a reference to a special marker object. This
            // object will get fixed up later in the constants table (see
            // PatchBasicBlockCountersReference). An important and subtle point: we
            // cannot use the root handle basic_block_counters_marker_handle() and
            // must create a new separate handle. Otherwise
            // MacroAssemblerBase::IndirectLoadConstant would helpfully emit a
            // root-relative load rather than putting this value in the constants
            // table where we expect it to be for patching.
            let counter_array = AssemblerOpInterface_b02a::HeapConstant_HeapObject(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
                (*this).counters_array_handle_,
            );
            V_Word32::new_OpIndex(AssemblerOpInterface_b02a::Load(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
                counter_array.base,
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::Uint32(),
                offset_to_counter_value,
            ))
        } else {
            let counter_array = AssemblerOpInterface_b02a::WordPtrConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
                BasicBlockProfilerData::counts((*this).data_) as usize,
            );
            V_Word32::new_OpIndex(AssemblerOpInterface_b02a::LoadOffHeap(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
                counter_array.base,
                offset_to_counter_value,
                MemoryRepresentation::Uint32(),
            ))
        }
    }

    #[inline]
    pub unsafe fn StoreCounterValue(this: *mut Self, block_number: i32, value: V_Word32) {
        let mut offset_to_counter_value: i32 = block_number.wrapping_mul(kInt32Size);
        if (*this).on_heap_counters_ {
            offset_to_counter_value = offset_to_counter_value.wrapping_add(ByteArray::OffsetOfDataStart_ByteArray());
            // Allocation is disallowed here, so rather than referring to an actual
            // counters array, create a reference to a special marker object. This
            // object will get fixed up later in the constants table (see
            // PatchBasicBlockCountersReference). An important and subtle point: we
            // cannot use the root handle basic_block_counters_marker_handle() and
            // must create a new separate handle. Otherwise
            // MacroAssemblerBase::IndirectLoadConstant would helpfully emit a
            // root-relative load rather than putting this value in the constants
            // table where we expect it to be for patching.
            let counter_array = AssemblerOpInterface_b02a::HeapConstant_HeapObject(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
                (*this).counters_array_handle_,
            );
            AssemblerOpInterface_b02a::Store(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
                counter_array.base,
                value.base,
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::Uint32(),
                kNoWriteBarrier,
                offset_to_counter_value,
                false,
                kTrustedPointerNullTag,
            );
        } else {
            let counter_array = AssemblerOpInterface_b02a::WordPtrConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
                BasicBlockProfilerData::counts((*this).data_) as usize,
            );
            AssemblerOpInterface_b02a::StoreOffHeap(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
                counter_array.base,
                value.base,
                MemoryRepresentation::Uint32(),
                offset_to_counter_value,
            );
        }
    }

    #[inline]
    pub unsafe fn EmitBlockInstrumentation(this: *mut Self, block_number: i32) {
        // Load the current counter value from the array.
        let value = Self::LoadCounterValue(this, block_number);
        // Increment the counter value.
        let incremented_value = AssemblerOpInterface_b02a::Word32Add(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(value),
            ConstOrV_Word32_u32::new(1),
        );
        // Branchless saturation, because we don't want to introduce additional
        // control flow here.
        let overflow = AssemblerOpInterface_b02a::Uint32LessThan(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(incremented_value),
            ConstOrV_Word32_u32::new_Word32(value),
        );
        let overflow_mask = AssemblerOpInterface_b02a::Word32Sub(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new(0),
            ConstOrV_Word32_u32::new_Word32(overflow),
        );
        let saturated_value = AssemblerOpInterface_b02a::Word32BitwiseOr(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(incremented_value),
            ConstOrV_Word32_u32::new_Word32(overflow_mask),
        );
        // Store the incremented counter value back into the array.
        Self::StoreCounterValue(this, block_number, saturated_value);
    }

    #[inline]
    pub unsafe fn ReduceInputGraphBranch(this: *mut Self, ig_index: V_None_, branch: *const BranchOp) -> V_None_ {
        let true_id = Block::index((*branch).if_true).id() as i32;
        let false_id = Block::index((*branch).if_false).id() as i32;
        BasicBlockProfilerData::AddBranch((*this).data_, true_id, false_id);
        V_None_::new_OpIndex(UniformReducerAdapter_810e::ReduceInputGraphBranch(
            this as *mut UniformReducerAdapter_810e,
            ig_index.base,
            branch,
        ))
    }
}
