// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/block-instrumentation-reducer.cc, src/compiler/turboshaft/block-instrumentation-reducer.h

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::array::array;
use crate::lib::optional::optional_2;
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1AssemblerOpInterface;
use crate::src::base::vector::Vector;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType,
    INT32_SIZE,
};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::assembler::{
    AddArgumentsLengthOpKind, AssemblerBlockInstrumentationReducer, AssemblerData,
    AssemblerOpInterfaceBlockInstrumentationReducer, EmitProjectionReducer, GraphEmitter, StackBottom,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, ConstOrV, LazyFrameState, None_, OpIndex, OptionalOpIndex, OptionalV, V, Word32,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOpKind, ArraySetOpKind, AtomicRMWOpBinOp, AtomicWord32PairOpKind, BigIntBinopOpKind,
    BigIntComparisonOpKind, BigIntUnaryOpKind, BranchOp, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOpKind,
    ComparisonOpKind, ConstantOp, ConstantOpKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOpKind,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DoubleArrayMinMaxOpKind, FastApiCallParameters,
    FindOrderedHashEntryOpKind, FloatBinopOpKind, FloatUnaryOpKind, FrameConstantOpKind, GenericBinopOpKind,
    GenericUnopOpKind, JSStackCheckOpKind, LaneKind, LoadOpKind, NewArrayOpKind, NumericKind,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, OverflowCheckedBinopOpKind, OverflowCheckedUnaryOpKind,
    SameValueOpMode, SelectOpImplementation, ShiftOpKind, Simd128BinopOpKind, Simd128ExtractLaneOpKind,
    Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOpKind, Simd128LoadTransformOpTransformKind,
    Simd128ReduceOpKind, Simd128ReplaceLaneOpKind, Simd128ShiftOpKind, Simd128ShuffleOpKind, Simd128SplatOpKind,
    Simd128TernaryOpKind, Simd128TestOpKind, Simd128UnaryOpKind, Simd256BinopOpKind,
    Simd256LoadTransformOpTransformKind, Simd256ShiftOpKind, Simd256SplatOpKind, Simd256TernaryOpKind,
    Simd256UnaryOpKind, Simd256UnpackOpKind, StringAtOpKind, StringComparisonOpKind, StringToCaseIntlOpKind,
    StructSetOpKind, SwitchOpCase, TSCallDescriptor, TaggedBitcastOpKind, TransitionAndStoreArrayElementOpKind,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions, TruncateJSPrimitiveToUntaggedOpUntaggedKind, TryChangeOpKind,
    Word32PairBinopOpKind, Word64AddSub128BinopOpKind, Word64MulWideOpKind, WordBinopDeoptOnOverflowOpKind,
    WordBinopOpKind, WordUnaryOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAbortCSADcheckContinuation, ReduceAllocateContinuation, ReduceAnyConvertExternContinuation,
    ReduceArgumentsLengthContinuation, ReduceArrayAtomicRMWContinuation, ReduceArrayGetContinuation,
    ReduceArrayLengthContinuation, ReduceArraySetContinuation, ReduceAssertNotNullContinuation,
    ReduceAssumeMapContinuation, ReduceAtomicRMWContinuation, ReduceAtomicWord32PairContinuation,
    ReduceBigIntBinopContinuation, ReduceBigIntComparisonContinuation, ReduceBigIntUnaryContinuation,
    ReduceBitcastWord32PairToFloat64Continuation, ReduceBranchContinuation, ReduceCallContinuation,
    ReduceChangeContinuation, ReduceChangeOrDeoptContinuation, ReduceCheckEqualsInternalizedStringContinuation,
    ReduceCheckHomomorphicContinuation, ReduceCheckMaglevTypeContinuation, ReduceCheckMapsContinuation,
    ReduceCheckTurboshaftTypeOfContinuation, ReduceCheckedClosureContinuation, ReduceCommentContinuation,
    ReduceCompareMapsContinuation, ReduceComparison, ReduceComparisonContinuation, ReduceConstantContinuation,
    ReduceConvertContinuation, ReduceConvertJSPrimitiveToObjectContinuation,
    ReduceConvertJSPrimitiveToUntaggedContinuation, ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation,
    ReduceConvertUntaggedToJSPrimitiveContinuation, ReduceConvertWordToSmiOrDeoptContinuation, ReduceDeadContinuation,
    ReduceDebugBreakContinuation, ReduceDebugPrintContinuation, ReduceDeoptimizeContinuation,
    ReduceDeoptimizeIfContinuation, ReduceDoubleArrayMinMaxContinuation, ReduceEnsureWritableFastElementsContinuation,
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
    ReduceMajorGCForCompilerTestingContinuation, ReduceMakeTupleContinuation, ReduceMakeTuple_4,
    ReduceMaybeGrowFastElementsContinuation, ReduceMemoryBarrierContinuation, ReduceMemoryCopyContinuation,
    ReduceMemoryFillContinuation, ReduceNewArgumentsElementsContinuation, ReduceNewArrayContinuation,
    ReduceNewConsStringContinuation, ReduceNullContinuation, ReduceObjectIsContinuation,
    ReduceObjectIsNumericValueContinuation, ReduceOsrValueContinuation, ReduceOverflowCheckedBinopContinuation,
    ReduceOverflowCheckedUnaryContinuation, ReducePauseContinuation, ReducePendingLoopPhiContinuation,
    ReducePhiContinuation, ReducePrepareForLoopContinuation, ReduceProcessWasmArgumentContinuation,
    ReduceProjectionContinuation, ReduceRetainContinuation, ReduceReturnContinuation, ReduceRootConstantContinuation,
    ReduceRttCanonContinuation, ReduceRttCanon_2, ReduceRuntimeAbortContinuation, ReduceSameValueContinuation,
    ReduceSelectContinuation, ReduceSetContinuationPreservedEmbedderDataContinuation,
    ReduceSetStackPointerContinuation, ReduceShift, ReduceShiftContinuation, ReduceSimd128BinopContinuation,
    ReduceSimd128ConstantContinuation, ReduceSimd128ExtractLaneContinuation, ReduceSimd128LaneMemoryContinuation,
    ReduceSimd128LoadPairDeinterleaveContinuation, ReduceSimd128LoadTransformContinuation,
    ReduceSimd128MoveLaneContinuation, ReduceSimd128ReduceContinuation, ReduceSimd128ReplaceLaneContinuation,
    ReduceSimd128ShiftContinuation, ReduceSimd128ShuffleContinuation, ReduceSimd128SplatContinuation,
    ReduceSimd128TernaryContinuation, ReduceSimd128TestContinuation, ReduceSimd128UnaryContinuation,
    ReduceSimd256BinopContinuation, ReduceSimd256ConstantContinuation, ReduceSimd256Extract128LaneContinuation,
    ReduceSimd256LoadTransformContinuation, ReduceSimd256PermqContinuation, ReduceSimd256ShiftContinuation,
    ReduceSimd256ShufdContinuation, ReduceSimd256ShufpsContinuation, ReduceSimd256SplatContinuation,
    ReduceSimd256TernaryContinuation, ReduceSimd256UnaryContinuation, ReduceSimd256UnpackContinuation,
    ReduceSimdPack128To256Continuation, ReduceStackPointerGreaterThanContinuation, ReduceStackSlotContinuation,
    ReduceStaticAssertContinuation, ReduceStoreContinuation, ReduceStoreDataViewElementContinuation,
    ReduceStoreMessageContinuation, ReduceStoreTypedElementContinuation, ReduceStringAsWtf16Continuation,
    ReduceStringAtContinuation, ReduceStringComparisonContinuation, ReduceStringConcatContinuation,
    ReduceStringFromCodePointAtContinuation, ReduceStringIndexOfContinuation, ReduceStringLengthContinuation,
    ReduceStringLocaleCompareIntlContinuation, ReduceStringOrOddballStrictEqualContinuation,
    ReduceStringPrepareForGetCodeUnitContinuation, ReduceStringSliceContinuation, ReduceStringSubstringContinuation,
    ReduceStringToCaseIntlContinuation, ReduceStructAtomicRMWContinuation, ReduceStructGetContinuation,
    ReduceStructSetContinuation, ReduceSwitchContinuation, ReduceTaggedBitcastContinuation, ReduceTailCallContinuation,
    ReduceToNumberOrNumericContinuation, ReduceTransitionAndStoreArrayElementContinuation,
    ReduceTransitionElementsKindContinuation, ReduceTransitionElementsKindOrCheckMapContinuation,
    ReduceTrapIfContinuation, ReduceTruncateJSPrimitiveToUntaggedContinuation,
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation, ReduceTryChangeContinuation,
    ReduceTypedArrayLengthContinuation, ReduceUnreachableContinuation, ReduceWasmAllocateArrayContinuation,
    ReduceWasmAllocateStructContinuation, ReduceWasmFXArgBufferContinuation, ReduceWasmIncCoverageCounterContinuation,
    ReduceWasmRefFuncContinuation, ReduceWasmStackCheckContinuation, ReduceWasmTrapContinuation,
    ReduceWasmTypeAnnotationContinuation, ReduceWasmTypeCastContinuation, ReduceWasmTypeCheckContinuation,
    ReduceWeakCollectionGetContinuation, ReduceWord32PairBinopContinuation, ReduceWord64Add3Continuation,
    ReduceWord64AddSub128BinopContinuation, ReduceWord64MulWideContinuation, ReduceWordBinop,
    ReduceWordBinopContinuation, ReduceWordBinopDeoptOnOverflowContinuation, ReduceWordUnaryContinuation,
    UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::trusted_pointer_tag::{TRUSTED_POINTER_NULL_TAG, TrustedPointerTag};
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockInstrumentationReducer {
    pub base: UniformReducerAdapter<
        LoadStoreSimplificationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
        >,
    >,
    pub isolate: Ptr<Isolate>,
    pub data: Ptr<BasicBlockProfilerData>,
    pub on_heap_counters: bool,
    pub operations_emitted_in_current_block: usize,
    pub counters_array_handle: Handle_2<HeapObject>,
}

rt::derives!(BlockInstrumentationReducer, base: UniformReducerAdapter<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>);

impl BlockInstrumentationReducer {
    #[inline]
    pub unsafe fn destroy(&self) {
        UniformReducerAdapter::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerBlockInstrumentationReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UniformReducerAdapter::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::construct(self);
        self.m().isolate = self.asm().data().isolate();
        self.m().data = self.asm().data().info().profiler_data();
        self.m().on_heap_counters = !self.isolate.is_null() && self.isolate.is_generating_embedded_builtins();
        self.m().operations_emitted_in_current_block = 0;
        self.m().counters_array_handle = Handle_2::<HeapObject>::new();
        // DCHECK_NOT_NULL(data);
        if self.on_heap_counters {
            self.m().counters_array_handle = create_counters_array(self.isolate);
        }
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceBlockInstrumentationReducer>::bind(self, new_block);
        let block_number = new_block.index().id() as i32;
        self.data.set_block_id(block_number as usize, block_number);
        // Reset counter.
        self.m().operations_emitted_in_current_block = 0;
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_abort_csa_dcheck(&self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceAbortCSADcheckContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_allocate(
        &self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceAllocateContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_any_convert_extern(
        &self,
        args: OpIndex,
        args_2: SharedFlag,
        args_3: bool,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceAnyConvertExternContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_arguments_length(&self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceArgumentsLengthContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_atomic_rmw(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceArrayAtomicRMWContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_array_get(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ptr<ArrayType>,
        args_4: bool,
        args_5: optional_2<u8>,
        args_6: SharedFlag,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceArrayGetContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_array_length(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceArrayLengthContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_array_set(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: SharedFlag,
        args_6: optional_2<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceArraySetContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_assert_not_null(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceAssertNotNullContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_assume_map(&self, args: OpIndex, args_2: ZoneCompactSet<MapRef>) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceAssumeMapContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_rmw(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceAtomicRMWContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_word32_pair(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceAtomicWord32PairContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_binop(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceBigIntBinopContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_comparison(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceBigIntComparisonContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_unary(&self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceBigIntUnaryContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_bitcast_word32_pair_to_float64(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceBitcastWord32PairToFloat64Continuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_branch(
        &self,
        args: V<Word32>,
        args_2: Ptr<Block>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceBranchContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_call(
        &self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceCallContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_3::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_change(
        &self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceChangeContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_change_or_deopt(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceChangeOrDeoptContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_check_equals_internalized_string(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceCheckEqualsInternalizedStringContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_homomorphic(
        &self,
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
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceCheckHomomorphicContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maglev_type(&self, args: OpIndex, args_2: NodeType) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceCheckMaglevTypeContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maps(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceCheckMapsContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_check_turboshaft_type_of(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceCheckTurboshaftTypeOfContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_checked_closure(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle_2<FeedbackCell>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceCheckedClosureContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_comment(&self, args: Ptr<i8>) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceCommentContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_compare_maps(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceCompareMapsContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_comparison<Args0: Copy, Args3: Copy>(
        &self,
        args: Args0,
        args_2: Args0,
        args_3: ComparisonOpKind,
        args_4: Args3,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1AssemblerOpInterface>>:
            ReduceComparison<Args0, Args3>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceComparisonContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_constant<Args1: Copy>(&self, args: ConstantOpKind, args_2: Args1) -> OpIndex
    where
        Graph: AddArgumentsLengthOpKind<ConstantOpKind, Args1, ConstantOp, 0>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceConstantContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert(
        &self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceConvertContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_object(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceConvertJSPrimitiveToObjectContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged(
        &self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceConvertJSPrimitiveToUntaggedContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged_or_deopt(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive(
        &self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceConvertUntaggedToJSPrimitiveContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_word_to_smi_or_deopt(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceConvertWordToSmiOrDeoptContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_dead(&self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceDeadContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>()
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_break(&self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceDebugBreakContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>()
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_print(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceDebugPrintContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize(&self, args: OpIndex, args_2: Ptr<DeoptimizeParameters>) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceDeoptimizeContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize_if(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: Ptr<DeoptimizeParameters>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceDeoptimizeIfContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_double_array_min_max(
        &self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceDoubleArrayMinMaxContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_ensure_writable_fast_elements(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceEnsureWritableFastElementsContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_extern_convert_any(&self, args: OpIndex, args_2: bool) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceExternConvertAnyContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_fast_api_call(
        &self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: Ptr<FastApiCallParameters>,
        args_6: Vector<RegisterRepresentation>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceFastApiCallContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_find_ordered_hash_entry(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceFindOrderedHashEntryContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_float64_same_value(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceFloat64SameValueContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_float_binop(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceFloatBinopContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_float_is(
        &self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceFloatIsContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_float_unary(
        &self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceFloatUnaryContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_constant(&self, args: FrameConstantOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceFrameConstantContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_state(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceFrameStateContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_3::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_state_2(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceFrameStateContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_binop(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceGenericBinopContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_unop(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceGenericUnopContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_get_continuation_preserved_embedder_data(&self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceGetContinuationPreservedEmbedderDataContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>()
    }

    #[inline]
    pub unsafe fn reduce_operation_global_get(&self, args: OpIndex, args_2: Ptr<WasmGlobal>) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceGlobalGetContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_global_set(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ptr<WasmGlobal>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceGlobalSetContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_goto(&self, args: Ptr<Block>, args_2: bool) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceGotoContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_is_null(&self, args: OpIndex, args_2: ValueType) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceIsNullContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_is_root_constant(&self, args: OpIndex, args_2: RootIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceIsRootConstantContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_js_stack_check(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceJSStackCheckContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_load(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceLoadContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_data_view_element(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceLoadDataViewElementContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_dictionary_field(
        &self,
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
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceLoadDictionaryFieldContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, _, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>, _>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer(
        &self,
        args: OpIndex,
        args_2: CppHeapPointerTagRange,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceLoadExternalPointerContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_load_field_by_index(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceLoadFieldByIndexContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_load_message(&self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceLoadMessageContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_root_register(&self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceLoadRootRegisterContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>()
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_load_stack_argument(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceLoadStackArgumentContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_pointer(&self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceLoadStackPointerContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>()
    }

    #[inline]
    pub unsafe fn reduce_operation_load_trusted_pointer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceLoadTrustedPointerContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_typed_element(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceLoadTypedElementContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing(&self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceMajorGCForCompilerTestingContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>()
    }

    #[inline]
    pub unsafe fn reduce_operation_make_tuple<T: Copy>(&self, args: Vector<T>) -> OpIndex
    where
        UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>:
            ReduceMakeTuple_4<T, Vector<T>>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceMakeTupleContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_vector::<T, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_maybe_grow_fast_elements(
        &self,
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
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceMaybeGrowFastElementsContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_barrier(&self, args: AtomicMemoryOrder) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceMemoryBarrierContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_memory_copy(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceMemoryCopyContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_memory_fill(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceMemoryFillContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_new_arguments_elements(
        &self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceNewArgumentsElementsContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_new_array(
        &self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceNewArrayContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_new_cons_string(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceNewConsStringContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_null(&self, args: ValueType) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceNullContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is(
        &self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceObjectIsContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is_numeric_value(
        &self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceObjectIsNumericValueContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_osr_value(&self, args: i32) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceOsrValueContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_binop(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceOverflowCheckedBinopContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_unary(
        &self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceOverflowCheckedUnaryContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_pause(&self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReducePauseContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>()
    }

    #[inline]
    pub unsafe fn reduce_operation_pending_loop_phi(&self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReducePendingLoopPhiContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_phi(&self, args: Vector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReducePhiContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_prepare_for_loop(&self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReducePrepareForLoopContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_process_wasm_argument(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceProcessWasmArgumentContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_projection(
        &self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceProjectionContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_retain(&self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceRetainContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_return(&self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceReturnContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_root_constant(&self, args: RootIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceRootConstantContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_rtt_canon<Args0: Copy>(&self, args: Args0, args_2: ModuleTypeIndex) -> OpIndex
    where
        UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>:
            ReduceRttCanon_2<Args0>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceRttCanonContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<Args0, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_runtime_abort(&self, args: AbortReason) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceRuntimeAbortContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_same_value(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSameValueContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_select(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSelectContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>, _>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_set_continuation_preserved_embedder_data(&self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSetContinuationPreservedEmbedderDataContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_set_stack_pointer(&self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSetStackPointerContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_shift<Args0: Copy, Args1: Copy>(
        &self,
        args: Args0,
        args_2: Args1,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1AssemblerOpInterface>>:
            ReduceShift<Args0, Args1>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceShiftContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_binop(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128BinopContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_constant(&self, args: array<u8, 16>) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128ConstantContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_u8::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_extract_lane(
        &self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128ExtractLaneContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_lane_memory(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128LaneMemoryOpMode,
        args_5: LoadOpKind,
        args_6: LaneKind,
        args_7: u8,
        args_8: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128LaneMemoryContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_pair_deinterleave(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128LoadPairDeinterleaveContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_transform(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128LoadTransformContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_move_lane(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128MoveLaneContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_reduce(&self, args: OpIndex, args_2: Simd128ReduceOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128ReduceContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_replace_lane(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128ReplaceLaneContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shift(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128ShiftContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shuffle(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128ShuffleContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_splat(&self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128SplatContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_ternary(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128TernaryContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_test(&self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128TestContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_unary(&self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd128UnaryContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_binop(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd256BinopContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_constant(&self, args: array<u8, 32>) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd256ConstantContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_extract128_lane(&self, args: OpIndex, args_2: u8) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd256Extract128LaneContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_load_transform(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd256LoadTransformContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_permq(&self, args: OpIndex, args_2: u8) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd256PermqContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shift(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd256ShiftContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shufd(&self, args: OpIndex, args_2: u8) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd256ShufdContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shufps(&self, args: OpIndex, args_2: OpIndex, args_3: u8) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd256ShufpsContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_splat(&self, args: OpIndex, args_2: Simd256SplatOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd256SplatContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_ternary(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd256TernaryContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_unary(&self, args: OpIndex, args_2: Simd256UnaryOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd256UnaryContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_unpack(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimd256UnpackContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_simd_pack128_to256(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSimdPack128To256Continuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_pointer_greater_than(&self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStackPointerGreaterThanContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_slot(&self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStackSlotContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_static_assert(&self, args: OpIndex, args_2: Ptr<i8>) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStaticAssertContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_store(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_2<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStoreContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }

    #[inline]
    pub unsafe fn reduce_operation_store_data_view_element(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStoreDataViewElementContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_store_message(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStoreMessageContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_store_typed_element(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStoreTypedElementContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_string_as_wtf16(&self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStringAsWtf16Continuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_at(&self, args: OpIndex, args_2: OpIndex, args_3: StringAtOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStringAtContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_comparison(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStringComparisonContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_string_concat(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStringConcatContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_string_from_code_point_at(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStringFromCodePointAtContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_string_index_of(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStringIndexOfContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_string_length(&self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStringLengthContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_locale_compare_intl(
        &self,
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
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStringLocaleCompareIntlContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, _, _, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_string_or_oddball_strict_equal(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStringOrOddballStrictEqualContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_string_prepare_for_get_code_unit(&self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStringPrepareForGetCodeUnitContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_string_slice(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStringSliceContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_string_substring(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStringSubstringContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_to_case_intl(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStringToCaseIntlContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_atomic_rmw(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: AtomicRMWOpBinOp,
        args_5: Ptr<StructType>,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStructAtomicRMWContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_get(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: Ptr<StructType>,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional_2<u8>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStructGetContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_set(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: Ptr<StructType>,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional_2<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceStructSetContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_switch(
        &self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceSwitchContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceTaggedBitcastContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_tail_call(
        &self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: Ptr<TSCallDescriptor>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceTailCallContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_to_number_or_numeric(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceToNumberOrNumericContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_and_store_array_element(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceTransitionAndStoreArrayElementContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind(
        &self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceTransitionElementsKindContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind_or_check_map(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceTransitionElementsKindOrCheckMapContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_trap_if(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceTrapIfContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_untagged(
        &self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceTruncateJSPrimitiveToUntaggedContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_word32_or_deopt(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_try_change(
        &self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceTryChangeContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_typed_array_length(&self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceTypedArrayLengthContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_unreachable(&self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceUnreachableContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>()
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_allocate_array(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ptr<ArrayType>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWasmAllocateArrayContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_allocate_struct(
        &self,
        args: OpIndex,
        args_2: Ptr<StructType>,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWasmAllocateStructContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_fx_arg_buffer(&self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWasmFXArgBufferContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>()
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_inc_coverage_counter(&self, args: usize) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWasmIncCoverageCounterContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_ref_func(&self, args: OpIndex, args_2: u32) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWasmRefFuncContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_stack_check(&self, args: JSStackCheckOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWasmStackCheckContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_trap(&self, args: OptionalOpIndex, args_2: TrapId) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWasmTrapContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_optional_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_annotation(&self, args: OpIndex, args_2: ValueType) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWasmTypeAnnotationContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_cast(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWasmTypeCastContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_check(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWasmTypeCheckContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_weak_collection_get(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWeakCollectionGetContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_word32_pair_binop(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWord32PairBinopContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_word64_add3(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWord64Add3Continuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add_sub128_binop(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWord64AddSub128BinopContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_mul_wide(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWord64MulWideContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation<Args0: Copy>(
        &self,
        args: Args0,
        args_2: Args0,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1AssemblerOpInterface>>:
            ReduceWordBinop<Args0>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWordBinopContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop_deopt_on_overflow(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWordBinopDeoptOnOverflowContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word_unary(
        &self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = self.operations_emitted_in_current_block;
        self.m().operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number = self.asm().current_block().index().id() as i32;
            self.emit_block_instrumentation(block_number);
        }
        ReduceWordUnaryContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(self.p().cast())
        .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_parameter(
        &self,
        parameter_index: i32,
        rep: RegisterRepresentation,
        debug_name: Ptr<i8>,
    ) -> V<Object> {
        // Skip generic callback as we don't want to emit instrumentation BEFORE
        // this operation.
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>::reduce_parameter(self, parameter_index, rep, debug_name))
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin(&self) -> V<Any> {
        // Skip generic callback as we don't want to emit instrumentation BEFORE
        // this operation.
        V::from_v_object(EmitProjectionReducer::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>::reduce_catch_block_begin(self))
    }

    #[inline]
    pub unsafe fn load_counter_value(&self, block_number: i32) -> V<Word32> {
        let mut offset_to_counter_value = block_number.wrapping_mul(INT32_SIZE);
        if self.on_heap_counters {
            offset_to_counter_value = offset_to_counter_value.wrapping_add(ByteArray::offset_of_data_start());
            // Allocation is disallowed here, so rather than referring to an actual
            // counters array, create a reference to a special marker object. This
            // object will get fixed up later in the constants table (see
            // patch_basic_block_counters_reference). An important and subtle point: we
            // cannot use the root handle basic_block_counters_marker_handle() and
            // must create a new separate handle. Otherwise
            // MacroAssemblerBase::indirect_load_constant would helpfully emit a
            // root-relative load rather than putting this value in the constants
            // table where we expect it to be for patching.
            let counter_array =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer)
                    .heap_constant_heap_object(self.counters_array_handle);
            V::<Word32>::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer).load(
                    counter_array.base,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::uint32(),
                    offset_to_counter_value,
                ),
            )
        } else {
            let counter_array =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer)
                    .word_ptr_constant(self.data.counts().raw() as usize);
            V::<Word32>::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer)
                    .load_off_heap_i32(counter_array.base, offset_to_counter_value, MemoryRepresentation::uint32()),
            )
        }
    }

    #[inline]
    pub unsafe fn store_counter_value(&self, block_number: i32, value: V<Word32>) {
        let mut offset_to_counter_value = block_number.wrapping_mul(INT32_SIZE);
        if self.on_heap_counters {
            offset_to_counter_value = offset_to_counter_value.wrapping_add(ByteArray::offset_of_data_start());
            // Allocation is disallowed here, so rather than referring to an actual
            // counters array, create a reference to a special marker object. This
            // object will get fixed up later in the constants table (see
            // patch_basic_block_counters_reference). An important and subtle point: we
            // cannot use the root handle basic_block_counters_marker_handle() and
            // must create a new separate handle. Otherwise
            // MacroAssemblerBase::indirect_load_constant would helpfully emit a
            // root-relative load rather than putting this value in the constants
            // table where we expect it to be for patching.
            let counter_array =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer)
                    .heap_constant_heap_object(self.counters_array_handle);
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer).store(
                counter_array.base,
                value.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::uint32(),
                WriteBarrierKind::NoWriteBarrier,
                offset_to_counter_value,
                false,
                TRUSTED_POINTER_NULL_TAG,
            );
        } else {
            let counter_array =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer)
                    .word_ptr_constant(self.data.counts().raw() as usize);
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer).store_off_heap(
                counter_array.base,
                value.base,
                MemoryRepresentation::uint32(),
                offset_to_counter_value,
            );
        }
    }

    #[inline]
    pub unsafe fn emit_block_instrumentation(&self, block_number: i32) {
        // Load the current counter value from the array.
        let value = self.load_counter_value(block_number);
        // Increment the counter value.
        let incremented_value =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer)
                .word32_add(ConstOrV::from_v(value), <ConstOrV<Word32, u32>>::new(1));
        // Branchless saturation, because we don't want to introduce additional
        // control flow here.
        let overflow = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer)
            .uint32_less_than(ConstOrV::from_v(incremented_value), ConstOrV::from_v(value));
        let overflow_mask = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer)
            .word32_sub(<ConstOrV<Word32, u32>>::new(0), ConstOrV::from_v(overflow));
        let saturated_value =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer)
                .word32_bitwise_or(ConstOrV::from_v(incremented_value), ConstOrV::from_v(overflow_mask));
        // Store the incremented counter value back into the array.
        self.store_counter_value(block_number, saturated_value);
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(&self, ig_index: V<None_>, branch: Ptr<BranchOp>) -> V<None_> {
        let true_id = branch.if_true.index().id() as i32;
        let false_id = branch.if_false.index().id() as i32;
        self.data.add_branch(true_id, false_id);
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>::reduce_input_graph_branch_assembler_value_numbering_reducer(self, ig_index.base, branch))
    }
}

pub unsafe fn create_counters_array(isolate: Ptr<Isolate>) -> Handle_2<HeapObject> {
    Handle_2::<HeapObject>::make_heap_object(
        ReadOnlyRoots::from_isolate(isolate).basic_block_counters_marker().base.base,
        isolate,
    )
}
