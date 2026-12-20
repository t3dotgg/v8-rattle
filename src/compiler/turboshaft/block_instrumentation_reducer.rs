// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/block-instrumentation-reducer.cc, src/compiler/turboshaft/block-instrumentation-reducer.h

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::array::array;
use crate::lib::optional::optional;
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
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
    AssemblerBlockInstrumentationReducer, AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer,
    EmitProjectionReducer, GraphEmitter, ReduceCatchBlockBegin, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, ConstOrV, LazyFrameState, None_, OpIndex, OptionalOpIndex, OptionalV, V, Word32,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::Bind;
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOpKind, ArraySetOpKind, AtomicRMWOpBinOp, AtomicWord32PairOpKind, BigIntBinopOpKind,
    BigIntComparisonOpKind, BigIntUnaryOpKind, BranchOp, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOpKind,
    ComparisonOpKind, ConstantOp, ConstantOpKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOpKind,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DoubleArrayMinMaxOpKind, FastApiCallParameters,
    FindOrderedHashEntryOpKind, FloatBinopOpKind, FloatUnaryOpKind, FrameConstantOpKind, GenericBinopOpKind,
    GenericUnopOpKind, JSStackCheckOpKind, LaneKind, LoadOpKind, Make, NewArrayOpKind, NumericKind,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, OperationT, OverflowCheckedBinopOpKind,
    OverflowCheckedUnaryOpKind, SameValueOpMode, SelectOpImplementation, ShiftOpKind, Simd128BinopOpKind,
    Simd128ExtractLaneOpKind, Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOpKind,
    Simd128LoadTransformOpTransformKind, Simd128ReduceOpKind, Simd128ReplaceLaneOpKind, Simd128ShiftOpKind,
    Simd128ShuffleOpKind, Simd128SplatOpKind, Simd128TernaryOpKind, Simd128TestOpKind, Simd128UnaryOpKind,
    Simd256BinopOpKind, Simd256LoadTransformOpTransformKind, Simd256ShiftOpKind, Simd256SplatOpKind,
    Simd256TernaryOpKind, Simd256UnaryOpKind, Simd256UnpackOpKind, StringAtOpKind, StringComparisonOpKind,
    StringToCaseIntlOpKind, StructSetOpKind, SwitchOpCase, TSCallDescriptor, TaggedBitcastOpKind,
    TransitionAndStoreArrayElementOpKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, TryChangeOpKind, Word32PairBinopOpKind, Word64AddSub128BinopOpKind,
    Word64MulWideOpKind, WordBinopDeoptOnOverflowOpKind, WordBinopOpKind, WordUnaryOpKind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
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
    ReduceFloatUnaryContinuation, ReduceFrameConstantContinuation, ReduceFrameState, ReduceFrameStateContinuation,
    ReduceGenericBinopContinuation, ReduceGenericUnopContinuation,
    ReduceGetContinuationPreservedEmbedderDataContinuation, ReduceGlobalGetContinuation, ReduceGlobalSetContinuation,
    ReduceGotoContinuation, ReduceIsNullContinuation, ReduceIsRootConstantContinuation, ReduceJSStackCheckContinuation,
    ReduceLoadContinuation, ReduceLoadDataViewElementContinuation, ReduceLoadDictionaryFieldContinuation,
    ReduceLoadExternalPointerContinuation, ReduceLoadFieldByIndexContinuation, ReduceLoadMessageContinuation,
    ReduceLoadRootRegisterContinuation, ReduceLoadStackArgumentContinuation, ReduceLoadStackPointerContinuation,
    ReduceLoadTrustedPointerContinuation, ReduceLoadTypedElementContinuation,
    ReduceMajorGCForCompilerTestingContinuation, ReduceMakeTuple, ReduceMakeTupleContinuation,
    ReduceMaybeGrowFastElementsContinuation, ReduceMemoryBarrierContinuation, ReduceMemoryCopyContinuation,
    ReduceMemoryFillContinuation, ReduceNewArgumentsElementsContinuation, ReduceNewArrayContinuation,
    ReduceNewConsStringContinuation, ReduceNullContinuation, ReduceObjectIsContinuation,
    ReduceObjectIsNumericValueContinuation, ReduceOperation, ReduceOperationWith10Args, ReduceOperationWith11Args,
    ReduceOperationWith2Args, ReduceOperationWith2ArgsArgumentsLengthOpKind, ReduceOperationWith2ArgsBigint,
    ReduceOperationWith2ArgsBlock, ReduceOperationWith2ArgsEagerFrameState, ReduceOperationWith2ArgsFixedArray,
    ReduceOperationWith2ArgsFloat64, ReduceOperationWith2ArgsHeapObject, ReduceOperationWith2ArgsJsWeakCollection,
    ReduceOperationWith2ArgsObject, ReduceOperationWith2ArgsObjectEagerFrameState,
    ReduceOperationWith2ArgsObjectNodeType, ReduceOperationWith2ArgsObjectWord32, ReduceOperationWith2ArgsOpIndex,
    ReduceOperationWith2ArgsOpIndexBool, ReduceOperationWith2ArgsOpIndexDoubleArrayMinMaxOpKind,
    ReduceOperationWith2ArgsOpIndexElementsKind, ReduceOperationWith2ArgsOpIndexElementsTransition,
    ReduceOperationWith2ArgsOpIndexFeedbackSource, ReduceOperationWith2ArgsOpIndexRegisterRepresentation,
    ReduceOperationWith2ArgsOpIndexRootIndex, ReduceOperationWith2ArgsOpIndexSimd128ReduceOpKind,
    ReduceOperationWith2ArgsOpIndexSimd128SplatOpKind, ReduceOperationWith2ArgsOpIndexSimd128TestOpKind,
    ReduceOperationWith2ArgsOpIndexSimd128UnaryOpKind, ReduceOperationWith2ArgsOpIndexSimd256SplatOpKind,
    ReduceOperationWith2ArgsOpIndexSimd256UnaryOpKind, ReduceOperationWith2ArgsOpIndexStackCheckKind,
    ReduceOperationWith2ArgsOpIndexU32, ReduceOperationWith2ArgsOpIndexU8, ReduceOperationWith2ArgsOpIndexU8_2,
    ReduceOperationWith2ArgsOpIndexValueType, ReduceOperationWith2ArgsOpIndexValueType_2,
    ReduceOperationWith2ArgsOpIndexVector, ReduceOperationWith2ArgsOpIndexWasmGlobal,
    ReduceOperationWith2ArgsOpIndex_2, ReduceOperationWith2ArgsOpIndex_3, ReduceOperationWith2ArgsOpIndex_4,
    ReduceOperationWith2ArgsOptionalOpIndex, ReduceOperationWith2ArgsString, ReduceOperationWith2ArgsWord32,
    ReduceOperationWith2ArgsWord32OpIndex, ReduceOperationWith2ArgsWord32Str, ReduceOperationWith2ArgsWord64,
    ReduceOperationWith3Args, ReduceOperationWith3ArgsAny, ReduceOperationWith3ArgsBigint,
    ReduceOperationWith3ArgsContext, ReduceOperationWith3ArgsI32, ReduceOperationWith3ArgsJsPrimitive,
    ReduceOperationWith3ArgsJsPrimitive_2, ReduceOperationWith3ArgsNumericKind, ReduceOperationWith3ArgsObject,
    ReduceOperationWith3ArgsObjectConvertOpKind, ReduceOperationWith3ArgsObjectObjectIsOpKind,
    ReduceOperationWith3ArgsOpIndex, ReduceOperationWith3ArgsOpIndexArrayType,
    ReduceOperationWith3ArgsOpIndexFeedbackCell, ReduceOperationWith3ArgsOpIndexNumericKind,
    ReduceOperationWith3ArgsOpIndexOptionalOpIndex,
    ReduceOperationWith3ArgsOpIndexOptionalOpIndexRegisterRepresentation,
    ReduceOperationWith3ArgsOpIndexOptionalOpIndexWasmTypeCheckConfig,
    ReduceOperationWith3ArgsOpIndexOverflowCheckedUnaryOpKind, ReduceOperationWith3ArgsOpIndexSameValueOpMode,
    ReduceOperationWith3ArgsOpIndexSharedFlag, ReduceOperationWith3ArgsOpIndexSimd128BinopOpKind,
    ReduceOperationWith3ArgsOpIndexSimd128ExtractLaneOpKind, ReduceOperationWith3ArgsOpIndexSimd128ShiftOpKind,
    ReduceOperationWith3ArgsOpIndexSimd256BinopOpKind, ReduceOperationWith3ArgsOpIndexSimd256ShiftOpKind,
    ReduceOperationWith3ArgsOpIndexSimd256UnpackOpKind, ReduceOperationWith3ArgsOpIndexStructType,
    ReduceOperationWith3ArgsOpIndexU8, ReduceOperationWith3ArgsOpIndexVector,
    ReduceOperationWith3ArgsOpIndexVectorVector, ReduceOperationWith3ArgsOpIndexWasmGlobal,
    ReduceOperationWith3ArgsOpIndexWord64MulWideOpKind, ReduceOperationWith3ArgsOpIndex_2,
    ReduceOperationWith3ArgsOpIndex_3, ReduceOperationWith3ArgsOpIndex_4, ReduceOperationWith3ArgsSmi,
    ReduceOperationWith3ArgsSmiCreateArgumentsType, ReduceOperationWith3ArgsString,
    ReduceOperationWith3ArgsStringString, ReduceOperationWith3ArgsStringStringSmi,
    ReduceOperationWith3ArgsStringWord32, ReduceOperationWith3ArgsStringWord32_2, ReduceOperationWith3ArgsWord,
    ReduceOperationWith3ArgsWord32, ReduceOperationWith3ArgsWord64, ReduceOperationWith3ArgsWord64NewArrayOpKind,
    ReduceOperationWith4Args, ReduceOperationWith4ArgsAny, ReduceOperationWith4ArgsBigint,
    ReduceOperationWith4ArgsFloat, ReduceOperationWith4ArgsHeapObject, ReduceOperationWith4ArgsJsPrimitive,
    ReduceOperationWith4ArgsOpIndex, ReduceOperationWith4ArgsOpIndexBlock, ReduceOperationWith4ArgsOpIndexOpIndex,
    ReduceOperationWith4ArgsOpIndexOpIndexLoadOpKind, ReduceOperationWith4ArgsOpIndexOpIndexOpIndex,
    ReduceOperationWith4ArgsOpIndexOpIndexOpIndexConvertReceiverMode,
    ReduceOperationWith4ArgsOpIndexOpIndexOpIndexSimd256TernaryOpKind,
    ReduceOperationWith4ArgsOpIndexOpIndexSimd128ShuffleOpKind, ReduceOperationWith4ArgsOpIndexOptionalOpIndex,
    ReduceOperationWith4ArgsOpIndexOptionalOpIndexCheckForNull,
    ReduceOperationWith4ArgsOpIndexOptionalOpIndexOptionalOpIndex,
    ReduceOperationWith4ArgsOpIndexOptionalOpIndexValueType, ReduceOperationWith4ArgsOpIndexRegisterRepresentation,
    ReduceOperationWith4ArgsWord, ReduceOperationWith4ArgsWord32, ReduceOperationWith4ArgsWord32SwitchOpCase,
    ReduceOperationWith4ArgsWordWord32, ReduceOperationWith4ArgsWordWordBinopOpKind, ReduceOperationWith5Args,
    ReduceOperationWith5ArgsCallTarget, ReduceOperationWith5ArgsEagerFrameState,
    ReduceOperationWith5ArgsJsPrimitiveKind, ReduceOperationWith5ArgsObject,
    ReduceOperationWith5ArgsObjectLazyFrameState, ReduceOperationWith5ArgsObjectLazyFrameStateObjectConversion,
    ReduceOperationWith5ArgsOpIndex, ReduceOperationWith5ArgsOpIndexLoadOpKind,
    ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind, ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2,
    ReduceOperationWith5ArgsOpIndexObject, ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind,
    ReduceOperationWith5ArgsOpIndexStringToCaseIntlOpKind, ReduceOperationWith5ArgsOpIndexWord32PairBinopOpKind,
    ReduceOperationWith5ArgsWord, ReduceOperationWith6Args, ReduceOperationWith6ArgsHeapObject,
    ReduceOperationWith6ArgsJsArray, ReduceOperationWith6ArgsLazyFrameState, ReduceOperationWith6ArgsObject,
    ReduceOperationWith6ArgsObjectObject, ReduceOperationWith6ArgsObjectWord64, ReduceOperationWith6ArgsOpIndex,
    ReduceOperationWith6ArgsOpIndexOpIndex, ReduceOperationWith7Args, ReduceOperationWith7ArgsHeapObject,
    ReduceOperationWith7ArgsJsFunction, ReduceOperationWith7ArgsObject, ReduceOperationWith7ArgsWord,
    ReduceOperationWith8Args, ReduceOperationWith8ArgsOptionalOpIndex, ReduceOperationWith8ArgsOptionalOpIndexOpIndex,
    ReduceOperationWith8ArgsOptionalOpIndexStructType, ReduceOperationWith8ArgsSimd128LaneMemoryOpMode,
    ReduceOperationWith9Args, ReduceOperationWith9ArgsJsReceiver, ReduceOperationWith9ArgsOptionalOpIndex,
    ReduceOperationWithArgs, ReduceOperationWithArgsAbortReason, ReduceOperationWithArgsAtomicMemoryOrder,
    ReduceOperationWithArgsFrameConstantOpKind, ReduceOperationWithArgsI32, ReduceOperationWithArgsJsStackCheckOpKind,
    ReduceOperationWithArgsObject, ReduceOperationWithArgsObject_2, ReduceOperationWithArgsOpIndex,
    ReduceOperationWithArgsOpIndex_2, ReduceOperationWithArgsOpIndex_3, ReduceOperationWithArgsOpIndex_4,
    ReduceOperationWithArgsRootIndex, ReduceOperationWithArgsStr, ReduceOperationWithArgsString,
    ReduceOperationWithArgsU8, ReduceOperationWithArgsU8_2, ReduceOperationWithArgsUsize,
    ReduceOperationWithArgsValueType, ReduceOperationWithArgsWord64, ReduceOperation_2, ReduceOperation_3,
    ReduceOperation_4, ReduceOperation_5, ReduceOperation_6, ReduceOperation_7, ReduceOperation_8, ReduceOperation_9,
    ReduceOsrValueContinuation, ReduceOverflowCheckedBinopContinuation, ReduceOverflowCheckedUnaryContinuation,
    ReducePauseContinuation, ReducePendingLoopPhiContinuation, ReducePhiContinuation, ReducePrepareForLoopContinuation,
    ReduceProcessWasmArgumentContinuation, ReduceProjectionContinuation, ReduceRetainContinuation,
    ReduceReturnContinuation, ReduceRootConstantContinuation, ReduceRttCanon, ReduceRttCanonContinuation,
    ReduceRuntimeAbortContinuation, ReduceSameValueContinuation, ReduceSelectContinuation,
    ReduceSetContinuationPreservedEmbedderDataContinuation, ReduceSetStackPointerContinuation, ReduceShift,
    ReduceShiftContinuation, ReduceSimd128BinopContinuation, ReduceSimd128ConstantContinuation,
    ReduceSimd128ExtractLaneContinuation, ReduceSimd128LaneMemoryContinuation,
    ReduceSimd128LoadPairDeinterleaveContinuation, ReduceSimd128LoadTransformContinuation,
    ReduceSimd128MoveLaneContinuation, ReduceSimd128ReduceContinuation, ReduceSimd128ReplaceLaneContinuation,
    ReduceSimd128ShiftContinuation, ReduceSimd128ShuffleContinuation, ReduceSimd128SplatContinuation,
    ReduceSimd128TernaryContinuation, ReduceSimd128TestContinuation, ReduceSimd128UnaryContinuation,
    ReduceSimd256BinopContinuation, ReduceSimd256ConstantContinuation, ReduceSimd256Extract128LaneContinuation,
    ReduceSimd256LoadTransformContinuation, ReduceSimd256ShiftContinuation, ReduceSimd256ShufdContinuation,
    ReduceSimd256ShufpsContinuation, ReduceSimd256SplatContinuation, ReduceSimd256TernaryContinuation,
    ReduceSimd256UnaryContinuation, ReduceSimd256UnpackContinuation, ReduceSimdPack128To256Continuation,
    ReduceStackPointerGreaterThanContinuation, ReduceStackSlotContinuation, ReduceStaticAssertContinuation,
    ReduceStoreContinuation, ReduceStoreDataViewElementContinuation, ReduceStoreMessageContinuation,
    ReduceStoreTypedElementContinuation, ReduceStringAsWtf16Continuation, ReduceStringAtContinuation,
    ReduceStringComparisonContinuation, ReduceStringConcatContinuation, ReduceStringFromCodePointAtContinuation,
    ReduceStringIndexOfContinuation, ReduceStringLengthContinuation, ReduceStringLocaleCompareIntlContinuation,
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
    ReduceWordBinopDeoptOnOverflowContinuation, ReduceWordBinopWithArgs, ReduceWordUnaryContinuation,
    UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockInstrumentationReducer {
    pub base: UniformReducerAdapter<
        LoadStoreSimplificationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
        >,
    >,
    pub isolate: *mut Isolate,
    pub data: *mut BasicBlockProfilerData,
    pub on_heap_counters: bool,
    pub operations_emitted_in_current_block: usize,
    pub counters_array_handle: Handle<HeapObject>,
}

impl BlockInstrumentationReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniformReducerAdapter::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::destroy(
            this as *mut UniformReducerAdapter<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBlockInstrumentationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBlockInstrumentationReducer
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UniformReducerAdapter::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::construct::<
            AssemblerBlockInstrumentationReducer,
            (),
            AssemblerBlockInstrumentationReducer,
            (),
            (),
            AssemblerBlockInstrumentationReducer,
            AssemblerBlockInstrumentationReducer,
        >(
            this as *mut UniformReducerAdapter<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >,
        );
        (*this).isolate = PipelineData::isolate(AssemblerBlockInstrumentationReducer::data(Self::asm(this)));
        (*this).data = OptimizedCompilationInfo::profiler_data(PipelineData::info(
            AssemblerBlockInstrumentationReducer::data(Self::asm(this)),
        ));
        (*this).on_heap_counters =
            !(*this).isolate.is_null() && Isolate::is_generating_embedded_builtins((*this).isolate);
        (*this).operations_emitted_in_current_block = 0;
        (*this).counters_array_handle = Handle::<HeapObject>::new();
        if (*this).on_heap_counters {
            (*this).counters_array_handle = create_counters_array((*this).isolate);
        }
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer::<AssemblerOpInterfaceBlockInstrumentationReducer>::bind(
            this as *mut ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>,
            new_block,
        );
        let block_number = Block::index(new_block).id() as i32;
        BasicBlockProfilerData::set_block_id((*this).data, block_number as usize, block_number);
        // Reset counter.
        (*this).operations_emitted_in_current_block = 0;
    }

    #[inline]
    pub unsafe fn reduce_operation_abort_csa_dcheck(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceAbortCSADcheckContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_allocate(
        this: *mut Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceAllocateContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_any_convert_extern(
        this: *mut Self,
        args: OpIndex,
        args_2: SharedFlag,
        args_3: bool,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceAnyConvertExternContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_arguments_length(
        this: *mut Self,
        args: ArgumentsLengthOpKind,
        args_2: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceArgumentsLengthContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_atomic_rmw(
        this: *mut Self,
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
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceArrayAtomicRMWContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_get(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional<u8>,
        args_6: SharedFlag,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceArrayGetContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_length(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceArrayLengthContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_set(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: SharedFlag,
        args_6: optional<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceArraySetContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_assert_not_null(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceAssertNotNullContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_assume_map(
        this: *mut Self,
        args: OpIndex,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceAssumeMapContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_rmw(
        this: *mut Self,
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
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceAtomicRMWContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_word32_pair(
        this: *mut Self,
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
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceAtomicWord32PairContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(
            this as *mut LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        )
        .reduce_block_instrumentation_reducer(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceBigIntBinopContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_comparison(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceBigIntComparisonContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_unary(this: *mut Self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceBigIntUnaryContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_bitcast_word32_pair_to_float64(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceBitcastWord32PairToFloat64Continuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_branch(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceBranchContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<V<Word32>, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_call(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceCallContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<Vector<OpIndex>, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, (), AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_change(
        this: *mut Self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceChangeContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, RegisterRepresentation, RegisterRepresentation, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_change_or_deopt(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceChangeOrDeoptContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, (), (), ()>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_equals_internalized_string(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceCheckEqualsInternalizedStringContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_homomorphic(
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
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceCheckHomomorphicContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maglev_type(this: *mut Self, args: OpIndex, args_2: NodeType) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceCheckMaglevTypeContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maps(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceCheckMapsContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_turboshaft_type_of(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceCheckTurboshaftTypeOfContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_checked_closure(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceCheckedClosureContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_comment(this: *mut Self, args: *const i8) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceCommentContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_compare_maps(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceCompareMapsContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_comparison<Args0: Copy, Args3: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: ComparisonOpKind,
        args_4: Args3,
    ) -> OpIndex
    where
        ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>:
            ReduceComparison<Args0, Args3, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceComparisonContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<Args0, Args3, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_constant<Args1: Copy>(
        this: *mut Self,
        args: ConstantOpKind,
        args_2: Args1,
    ) -> OpIndex
    where
        OperationT<ConstantOp>: Make<ConstantOpKind, Args1, ConstantOp>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceConstantContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<Args1, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceConvertContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_object(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceConvertJSPrimitiveToObjectContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceConvertJSPrimitiveToUntaggedContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged_or_deopt(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceConvertUntaggedToJSPrimitiveContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_word_to_smi_or_deopt(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceConvertWordToSmiOrDeoptContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_dead(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceDeadContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>()
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_break(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceDebugBreakContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>()
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_print(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceDebugPrintContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize(
        this: *mut Self,
        args: OpIndex,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceDeoptimizeContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize_if(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceDeoptimizeIfContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_double_array_min_max(
        this: *mut Self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceDoubleArrayMinMaxContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_ensure_writable_fast_elements(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceEnsureWritableFastElementsContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_extern_convert_any(this: *mut Self, args: OpIndex, args_2: bool) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceExternConvertAnyContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_fast_api_call(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceFastApiCallContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, Vector<OpIndex>, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_find_ordered_hash_entry(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceFindOrderedHashEntryContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_float64_same_value(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceFloat64SameValueContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_float_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceFloatBinopContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_float_is(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceFloatIsContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_float_unary(
        this: *mut Self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceFloatUnaryContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_constant(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceFrameConstantContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_frame_state<Args0: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>: ReduceFrameState<
                Args0,
                GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceFrameStateContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<Args0, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceGenericBinopContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_unop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceGenericUnopContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_get_continuation_preserved_embedder_data(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceGetContinuationPreservedEmbedderDataContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>()
    }

    #[inline]
    pub unsafe fn reduce_operation_global_get(this: *mut Self, args: OpIndex, args_2: *const WasmGlobal) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceGlobalGetContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_global_set(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const WasmGlobal,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceGlobalSetContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceGotoContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_is_null(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceIsNullContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_is_root_constant(this: *mut Self, args: OpIndex, args_2: RootIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceIsRootConstantContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_js_stack_check(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceJSStackCheckContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_load(
        this: *mut Self,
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
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceLoadContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(
            this as *mut LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        )
        .reduce_block_instrumentation_reducer(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_data_view_element(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceLoadDataViewElementContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_dictionary_field(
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
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceLoadDictionaryFieldContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer(
        this: *mut Self,
        args: OpIndex,
        args_2: CppHeapPointerTagRange,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceLoadExternalPointerContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, CppHeapPointerTagRange, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_field_by_index(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceLoadFieldByIndexContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_message(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceLoadMessageContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_root_register(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceLoadRootRegisterContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>()
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_argument(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceLoadStackArgumentContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_pointer(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceLoadStackPointerContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>()
    }

    #[inline]
    pub unsafe fn reduce_operation_load_trusted_pointer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceLoadTrustedPointerContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_typed_element(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceLoadTypedElementContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceMajorGCForCompilerTestingContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>()
    }

    #[inline]
    pub unsafe fn reduce_operation_make_tuple<Args0: Copy>(this: *mut Self, args: Args0) -> OpIndex
    where
        GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>: ReduceMakeTuple<
                Args0,
                GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceMakeTupleContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<Args0, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_maybe_grow_fast_elements(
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
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceMaybeGrowFastElementsContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_barrier(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceMemoryBarrierContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_copy(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceMemoryCopyContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_fill(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceMemoryFillContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_new_arguments_elements(
        this: *mut Self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceNewArgumentsElementsContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_new_array(
        this: *mut Self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceNewArrayContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_new_cons_string(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceNewConsStringContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_null(this: *mut Self, args: ValueType) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceNullContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is(
        this: *mut Self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceObjectIsContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, (), (), ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is_numeric_value(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceObjectIsNumericValueContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_osr_value(this: *mut Self, args: i32) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceOsrValueContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceOverflowCheckedBinopContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_unary(
        this: *mut Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceOverflowCheckedUnaryContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_pause(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReducePauseContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>()
    }

    #[inline]
    pub unsafe fn reduce_operation_pending_loop_phi(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReducePendingLoopPhiContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_phi(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReducePhiContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce_op_index::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_prepare_for_loop(this: *mut Self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReducePrepareForLoopContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_process_wasm_argument(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceProcessWasmArgumentContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce_op_index::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_projection(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceProjectionContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<V<Any>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_retain(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceRetainContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_return(this: *mut Self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceReturnContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, Vector<OpIndex>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_root_constant(this: *mut Self, args: RootIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceRootConstantContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_rtt_canon<Args0: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ModuleTypeIndex,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>: ReduceRttCanon<
                Args0,
                GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceRttCanonContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<Args0, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_runtime_abort(this: *mut Self, args: AbortReason) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceRuntimeAbortContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_same_value(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSameValueContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_select(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSelectContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_set_continuation_preserved_embedder_data(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSetContinuationPreservedEmbedderDataContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_set_stack_pointer(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSetStackPointerContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_shift<Args0: Copy, Args1: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>: ReduceShift<
                Args0,
                Args1,
                GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceShiftContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<Args0, Args1, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128BinopContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, AssemblerBlockInstrumentationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_constant(this: *mut Self, args: array<u8, 16>) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128ConstantContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<array<u8, 16>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_extract_lane(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128ExtractLaneContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_lane_memory(
        this: *mut Self,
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
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128LaneMemoryContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_pair_deinterleave(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128LoadPairDeinterleaveContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_simd128_load_transform(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128LoadTransformContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3, args_4, args_5)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_simd128_move_lane(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128MoveLaneContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_reduce(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ReduceOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128ReduceContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_replace_lane(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128ReplaceLaneContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shift(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128ShiftContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shuffle(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128ShuffleContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, array<u8, 16>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_splat(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128SplatOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128SplatContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_ternary(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128TernaryContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_test(this: *mut Self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128TestContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_unary(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128UnaryOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd128UnaryContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd256BinopContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_constant(this: *mut Self, args: array<u8, 32>) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd256ConstantContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<array<u8, 32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_extract128_lane(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd256Extract128LaneContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_simd256_load_transform(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd256LoadTransformContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shift(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd256ShiftContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shufd(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd256ShufdContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shufps(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: u8,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd256ShufpsContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_splat(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256SplatOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd256SplatContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_ternary(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd256TernaryContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_unary(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256UnaryOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd256UnaryContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_unpack(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimd256UnpackContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd_pack128_to256(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSimdPack128To256Continuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_pointer_greater_than(
        this: *mut Self,
        args: OpIndex,
        args_2: StackCheckKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStackPointerGreaterThanContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_slot(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStackSlotContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_static_assert(this: *mut Self, args: OpIndex, args_2: *const i8) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStaticAssertContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_store(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStoreContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::new(
            this as *mut LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        )
        .reduce_block_instrumentation_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_store_data_view_element(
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
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStoreDataViewElementContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_store_message(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStoreMessageContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_store_typed_element(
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
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStoreTypedElementContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_as_wtf16(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStringAsWtf16Continuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_at(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStringAtContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_comparison(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStringComparisonContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_concat(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStringConcatContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_from_code_point_at(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStringFromCodePointAtContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_index_of(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStringIndexOfContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_length(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStringLengthContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_locale_compare_intl(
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
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStringLocaleCompareIntlContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_or_oddball_strict_equal(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStringOrOddballStrictEqualContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_prepare_for_get_code_unit(this: *mut Self, args: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStringPrepareForGetCodeUnitContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_slice(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStringSliceContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce_op_index::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_substring(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStringSubstringContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_to_case_intl(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStringToCaseIntlContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_atomic_rmw(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: AtomicRMWOpBinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStructAtomicRMWContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_get(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional<u8>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStructGetContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_set(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStructSetContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }

    #[inline]
    pub unsafe fn reduce_operation_switch(
        this: *mut Self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceSwitchContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<V<Word32>, ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceTaggedBitcastContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_tail_call(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceTailCallContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, Vector<OpIndex>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_to_number_or_numeric(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceToNumberOrNumericContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_and_store_array_element(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceTransitionAndStoreArrayElementContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceTransitionElementsKindContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind_or_check_map(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceTransitionElementsKindOrCheckMapContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_trap_if(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceTrapIfContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_untagged(
        this: *mut Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceTruncateJSPrimitiveToUntaggedContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_word32_or_deopt(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_try_change(
        this: *mut Self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceTryChangeContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_typed_array_length(this: *mut Self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceTypedArrayLengthContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_unreachable(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceUnreachableContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>()
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_allocate_array(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWasmAllocateArrayContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_allocate_struct(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWasmAllocateStructContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_fx_arg_buffer(this: *mut Self) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWasmFXArgBufferContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>()
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_inc_coverage_counter(this: *mut Self, args: usize) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWasmIncCoverageCounterContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_ref_func(this: *mut Self, args: OpIndex, args_2: u32) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWasmRefFuncContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_stack_check(this: *mut Self, args: JSStackCheckOpKind) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWasmStackCheckContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_trap(this: *mut Self, args: OptionalOpIndex, args_2: TrapId) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWasmTrapContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_annotation(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWasmTypeAnnotationContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_cast(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWasmTypeCastContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OptionalOpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_check(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWasmTypeCheckContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_weak_collection_get(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWeakCollectionGetContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_word32_pair_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWord32PairBinopContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_word64_add3(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWord64Add3Continuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_word64_add_sub128_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWord64AddSub128BinopContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_mul_wide(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWord64MulWideContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation<Args0: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>:
            ReduceWordBinopWithArgs<Args0, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWordBinopContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<Args0, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop_deopt_on_overflow(
        this: *mut Self,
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
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWordBinopDeoptOnOverflowContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_word_unary(
        this: *mut Self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceWordUnaryContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_parameter(
        this: *mut Self,
        parameter_index: i32,
        rep: RegisterRepresentation,
        debug_name: *const i8,
    ) -> V<Object> {
        // Skip generic callback as we don't want to emit instrumentation BEFORE
        // this operation.
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>::reduce_parameter::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, parameter_index, rep, debug_name))
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin(this: *mut Self) -> V<Any> {
        // Skip generic callback as we don't want to emit instrumentation BEFORE
        // this operation.
        V::from_v::<Object>(EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>,
        >::reduce_catch_block_begin::<
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            (),
            (),
            (),
        >(
            this as *mut EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
        ))
    }

    #[inline]
    pub unsafe fn load_counter_value(this: *mut Self, block_number: i32) -> V<Word32> {
        let mut offset_to_counter_value = block_number.wrapping_mul(INT32_SIZE);
        if (*this).on_heap_counters {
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
                AssemblerOpInterfaceBlockInstrumentationReducer::heap_constant_heap_object::<
                    LoadStoreSimplificationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                    >,
                    Self,
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), (*this).counters_array_handle);
            V::<Word32>::from_op_index(AssemblerOpInterfaceBlockInstrumentationReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                counter_array.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::uint32(),
                offset_to_counter_value,
            ))
        } else {
            let counter_array = AssemblerOpInterfaceBlockInstrumentationReducer::word_ptr_constant::<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
                Self,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                BasicBlockProfilerData::counts((*this).data) as usize,
            );
            V::<Word32>::from_op_index(AssemblerOpInterfaceBlockInstrumentationReducer::load_off_heap_i32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                counter_array.base,
                offset_to_counter_value,
                MemoryRepresentation::uint32(),
            ))
        }
    }

    #[inline]
    pub unsafe fn store_counter_value(this: *mut Self, block_number: i32, value: V<Word32>) {
        let mut offset_to_counter_value = block_number.wrapping_mul(INT32_SIZE);
        if (*this).on_heap_counters {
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
                AssemblerOpInterfaceBlockInstrumentationReducer::heap_constant_heap_object::<
                    LoadStoreSimplificationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                    >,
                    Self,
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), (*this).counters_array_handle);
            AssemblerOpInterfaceBlockInstrumentationReducer::store::<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
                Self,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
            let counter_array = AssemblerOpInterfaceBlockInstrumentationReducer::word_ptr_constant::<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
                Self,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                BasicBlockProfilerData::counts((*this).data) as usize,
            );
            AssemblerOpInterfaceBlockInstrumentationReducer::store_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                counter_array.base,
                value.base,
                MemoryRepresentation::uint32(),
                offset_to_counter_value,
            );
        }
    }

    #[inline]
    pub unsafe fn emit_block_instrumentation(this: *mut Self, block_number: i32) {
        // Load the current counter value from the array.
        let value = Self::load_counter_value(this, block_number);
        // Increment the counter value.
        let incremented_value = AssemblerOpInterfaceBlockInstrumentationReducer::word32_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(value),
            ConstOrV::<Word32, u32>::new(1),
        );
        // Branchless saturation, because we don't want to introduce additional
        // control flow here.
        let overflow = AssemblerOpInterfaceBlockInstrumentationReducer::uint32_less_than(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(incremented_value),
            ConstOrV::<Word32, u32>::from_v(value),
        );
        let overflow_mask = AssemblerOpInterfaceBlockInstrumentationReducer::word32_sub(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::new(0),
            ConstOrV::<Word32, u32>::from_v(overflow),
        );
        let saturated_value = AssemblerOpInterfaceBlockInstrumentationReducer::word32_bitwise_or(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(incremented_value),
            ConstOrV::<Word32, u32>::from_v(overflow_mask),
        );
        // Store the incremented counter value back into the array.
        Self::store_counter_value(this, block_number, saturated_value);
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        let true_id = Block::index((*branch).if_true).id() as i32;
        let false_id = Block::index((*branch).if_false).id() as i32;
        BasicBlockProfilerData::add_branch((*this).data, true_id, false_id);
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>::reduce_input_graph_branch_op_index::<AssemblerBlockInstrumentationReducer, List1, Self, LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>, Self, (), ()>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, ig_index.base, branch))
    }
}

rt::forward!(BlockInstrumentationReducer as Destroy: destroy(this: *mut Self) = Self::destroy);
rt::forward!(BlockInstrumentationReducer as Construct<(), (), (), (), (), (), (), (), (), ()>: construct(this: *mut Self) = Self::construct);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(BlockInstrumentationReducer as Bind<(), (), (), (), (), (), (), (), (), (), ()>: bind(this: *mut Self, new_block: *mut Block) = Self::bind);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsOpIndex_2<OpIndex, ReduceAbortCSADcheckContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex = Self::reduce_operation_abort_csa_dcheck);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsWord64<OpIndex, ReduceAllocateContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: AllocationType, args_3: AllocationAlignment) -> OpIndex = Self::reduce_operation_allocate);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexSharedFlag<OpIndex, ReduceAnyConvertExternContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: SharedFlag, args_3: bool) -> OpIndex = Self::reduce_operation_any_convert_extern);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsArgumentsLengthOpKind<ReduceArgumentsLengthContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex = Self::reduce_operation_arguments_length);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith8ArgsOptionalOpIndexOpIndex<OpIndex, OpIndex, OpIndex, OptionalOpIndex, ReduceArrayAtomicRMWContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OptionalOpIndex, args_5: AtomicRMWOpBinOp, args_6: ValueType, args_7: SharedFlag, args_8: AtomicMemoryOrder) -> OpIndex = Self::reduce_operation_array_atomic_rmw);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith6ArgsOpIndexOpIndex<OpIndex, OpIndex, ReduceArrayGetContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: *const ArrayType, args_4: bool, args_5: optional<u8>, args_6: SharedFlag) -> OpIndex = Self::reduce_operation_array_get);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsOpIndexOptionalOpIndexCheckForNull<OpIndex, OptionalOpIndex, ReduceArrayLengthContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: CheckForNull, args_4: SharedFlag) -> OpIndex = Self::reduce_operation_array_length);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith8Args<OpIndex, OpIndex, OpIndex, ReduceArraySetContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: ValueType, args_5: SharedFlag, args_6: optional<u8>, args_7: WriteBarrierKind, args_8: ArraySetOpKind) -> OpIndex = Self::reduce_operation_array_set);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsOpIndexOptionalOpIndexValueType<OpIndex, OptionalOpIndex, ReduceAssertNotNullContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: ValueType, args_4: TrapId) -> OpIndex = Self::reduce_operation_assert_not_null);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsHeapObject<OpIndex, ReduceAssumeMapContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: ZoneCompactSet<MapRef>) -> OpIndex = Self::reduce_operation_assume_map);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith9Args<OpIndex, OpIndex, OptionalOpIndex, ReduceAtomicRMWContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OptionalOpIndex, args_5: AtomicRMWOpBinOp, args_6: RegisterRepresentation, args_7: MemoryRepresentation, args_8: MemoryAccessKind, args_9: RegisterRepresentation) -> OpIndex = Self::reduce_operation_atomic_rmw);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith8ArgsOptionalOpIndex<OpIndex, OptionalOpIndex, OptionalOpIndex, ReduceAtomicWord32PairContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: OptionalOpIndex, args_4: OptionalOpIndex, args_5: OptionalOpIndex, args_6: OptionalOpIndex, args_7: AtomicWord32PairOpKind, args_8: i32) -> OpIndex = Self::reduce_operation_atomic_word32_pair);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsBigint<OpIndex, OpIndex, ReduceBigIntBinopContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: BigIntBinopOpKind) -> OpIndex = Self::reduce_operation_bigint_binop);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsBigint<OpIndex, ReduceBigIntComparisonContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: BigIntComparisonOpKind) -> OpIndex = Self::reduce_operation_bigint_comparison);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsBigint<OpIndex, ReduceBigIntUnaryContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex = Self::reduce_operation_bigint_unary);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndex<OpIndex, ReduceBitcastWord32PairToFloat64Continuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::reduce_operation_bitcast_word32_pair_to_float64);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsOpIndexBlock<V<Word32>, ReduceBranchContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: *mut Block, args_3: *mut Block, args_4: BranchHint) -> OpIndex = Self::reduce_operation_branch);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsCallTarget<Vector<OpIndex>, ReduceCallContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), ()>: reduce_operation(this: *mut Self, args: V<CallTarget>, args_2: OptionalV<LazyFrameState>, args_3: Vector<OpIndex>, args_4: *const TSCallDescriptor, args_5: OpEffects) -> OpIndex = Self::reduce_operation_call);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5Args<OpIndex, RegisterRepresentation, RegisterRepresentation, ReduceChangeContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: ChangeOpKind, args_3: ChangeOpAssumption, args_4: RegisterRepresentation, args_5: RegisterRepresentation) -> OpIndex = Self::reduce_operation_change);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsEagerFrameState<OpIndex, OpIndex, ReduceChangeOrDeoptContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: ChangeOrDeoptOpKind, args_4: CheckForMinusZeroMode, args_5: FeedbackSource) -> OpIndex = Self::reduce_operation_change_or_deopt);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndex_2<OpIndex, OpIndex, ReduceCheckEqualsInternalizedStringContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::reduce_operation_check_equals_internalized_string);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith7ArgsHeapObject<OpIndex, OpIndex, ReduceCheckHomomorphicContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: NameRef, args_4: WeakHomomorphicFixedArrayRef, args_5: i32, args_6: bool, args_7: FeedbackSource) -> OpIndex = Self::reduce_operation_check_homomorphic);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsObjectNodeType<OpIndex, ReduceCheckMaglevTypeContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: NodeType) -> OpIndex = Self::reduce_operation_check_maglev_type);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith6ArgsHeapObject<OpIndex, OpIndex, OptionalOpIndex, ReduceCheckMapsContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OptionalOpIndex, args_4: ZoneCompactSet<MapRef>, args_5: CheckMapsFlags, args_6: FeedbackSource) -> OpIndex = Self::reduce_operation_check_maps);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsOpIndexRegisterRepresentation<ReduceCheckTurboshaftTypeOfContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation, args_3: Type, args_4: bool) -> OpIndex = Self::reduce_operation_check_turboshaft_type_of);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexFeedbackCell<OpIndex, OpIndex, ReduceCheckedClosureContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Handle<FeedbackCell>) -> OpIndex = Self::reduce_operation_checked_closure);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsStr<ReduceCommentContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), ()>: reduce_operation(this: *mut Self, args: *const i8) -> OpIndex = Self::reduce_operation_comment);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexOptionalOpIndex<OpIndex, OptionalOpIndex, ReduceCompareMapsContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: ZoneCompactSet<MapRef>) -> OpIndex = Self::reduce_operation_compare_maps);

impl<Args0: Copy, Args3: Copy>
    ReduceOperationWith4ArgsAny<
        Args0,
        Args3,
        ReduceComparisonContinuation<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >,
        (),
        (),
    > for BlockInstrumentationReducer
where
    ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>:
        ReduceComparison<Args0, Args3, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: ComparisonOpKind,
        args_4: Args3,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_comparison::<Args0, Args3>(this, args, args_2, args_3, args_4)
    }
}

impl<Args1: Copy>
    ReduceOperationWith2Args<
        Args1,
        ReduceConstantContinuation<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >,
        (),
        (),
    > for BlockInstrumentationReducer
where
    OperationT<ConstantOp>: Make<ConstantOpKind, Args1, ConstantOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ConstantOpKind, args_2: Args1) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_constant::<Args1>(this, args, args_2)
    }
}

rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsObjectConvertOpKind<OpIndex, ReduceConvertContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: ConvertOpKind, args_3: ConvertOpKind) -> OpIndex = Self::reduce_operation_convert);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsOpIndexOpIndexOpIndexConvertReceiverMode<OpIndex, OpIndex, OpIndex, ReduceConvertJSPrimitiveToObjectContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: ConvertReceiverMode) -> OpIndex = Self::reduce_operation_convert_js_primitive_to_object);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsJsPrimitive<OpIndex, ReduceConvertJSPrimitiveToUntaggedContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind, args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions) -> OpIndex = Self::reduce_operation_convert_js_primitive_to_untagged);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith6ArgsObject<OpIndex, OpIndex, ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, args_5: CheckForMinusZeroMode, args_6: FeedbackSource) -> OpIndex = Self::reduce_operation_convert_js_primitive_to_untagged_or_deopt);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsJsPrimitiveKind<OpIndex, ReduceConvertUntaggedToJSPrimitiveContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, args_3: RegisterRepresentation, args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation, args_5: CheckForMinusZeroMode) -> OpIndex = Self::reduce_operation_convert_untagged_to_js_primitive);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsWord<OpIndex, OpIndex, ReduceConvertWordToSmiOrDeoptContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: RegisterRepresentation, args_4: ConvertWordToSmiOrDeoptOpInputInterpretation, args_5: FeedbackSource) -> OpIndex = Self::reduce_operation_convert_word_to_smi_or_deopt);
rt::forward!(BlockInstrumentationReducer as ReduceOperation_7<ReduceDeadContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_dead);
rt::forward!(BlockInstrumentationReducer as ReduceOperation_3<ReduceDebugBreakContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_debug_break);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexOptionalOpIndexRegisterRepresentation<ReduceDebugPrintContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: RegisterRepresentation) -> OpIndex = Self::reduce_operation_debug_print);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsEagerFrameState<OpIndex, ReduceDeoptimizeContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: *const DeoptimizeParameters) -> OpIndex = Self::reduce_operation_deoptimize);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsWord32<OpIndex, OpIndex, ReduceDeoptimizeIfContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: bool, args_4: *const DeoptimizeParameters) -> OpIndex = Self::reduce_operation_deoptimize_if);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexDoubleArrayMinMaxOpKind<OpIndex, ReduceDoubleArrayMinMaxContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: DoubleArrayMinMaxOpKind) -> OpIndex = Self::reduce_operation_double_array_min_max);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsObject<OpIndex, ReduceEnsureWritableFastElementsContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::reduce_operation_ensure_writable_fast_elements);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexBool<OpIndex, ReduceExternConvertAnyContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: bool) -> OpIndex = Self::reduce_operation_extern_convert_any);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith6ArgsLazyFrameState<OpIndex, Vector<OpIndex>, ReduceFastApiCallContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), ()>: reduce_operation(this: *mut Self, args: V<LazyFrameState>, args_2: OpIndex, args_3: V<Context>, args_4: Vector<OpIndex>, args_5: *const FastApiCallParameters, args_6: ConstVector<RegisterRepresentation>) -> OpIndex = Self::reduce_operation_fast_api_call);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsObject<OpIndex, ReduceFindOrderedHashEntryContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: FindOrderedHashEntryOpKind) -> OpIndex = Self::reduce_operation_find_ordered_hash_entry);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsFloat64<OpIndex, ReduceFloat64SameValueContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::reduce_operation_float64_same_value);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsFloat<OpIndex, ReduceFloatBinopContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: FloatBinopOpKind, args_4: FloatRepresentation) -> OpIndex = Self::reduce_operation_float_binop);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsNumericKind<OpIndex, ReduceFloatIsContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex = Self::reduce_operation_float_is);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3Args<OpIndex, ReduceFloatUnaryContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: FloatUnaryOpKind, args_3: FloatRepresentation) -> OpIndex = Self::reduce_operation_float_unary);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsFrameConstantOpKind<ReduceFrameConstantContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: FrameConstantOpKind) -> OpIndex = Self::reduce_operation_frame_constant);

#[cfg(not(feature = "libv8.so"))]
impl<Args0: Copy>
    ReduceOperationWith3ArgsOpIndexVectorVector<
        Args0,
        ReduceFrameStateContinuation<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
where
    GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>: ReduceFrameState<
            Args0,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0, args_2: bool, args_3: *const FrameStateData) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_frame_state::<Args0>(this, args, args_2, args_3)
    }
}

rt::forward!(BlockInstrumentationReducer as ReduceOperationWith6ArgsObjectObject<OpIndex, OpIndex, OpIndex, ReduceGenericBinopContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: GenericBinopOpKind, args_6: LazyDeoptOnThrow) -> OpIndex = Self::reduce_operation_generic_binop);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsObjectLazyFrameState<OpIndex, OpIndex, OpIndex, ReduceGenericUnopContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: GenericUnopOpKind, args_5: LazyDeoptOnThrow) -> OpIndex = Self::reduce_operation_generic_unop);
rt::forward!(BlockInstrumentationReducer as ReduceOperation_5<ReduceGetContinuationPreservedEmbedderDataContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_get_continuation_preserved_embedder_data);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexWasmGlobal<OpIndex, ReduceGlobalGetContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: *const WasmGlobal) -> OpIndex = Self::reduce_operation_global_get);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexWasmGlobal<OpIndex, OpIndex, ReduceGlobalSetContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: *const WasmGlobal) -> OpIndex = Self::reduce_operation_global_set);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsBlock<ReduceGotoContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), ()>: reduce_operation(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = Self::reduce_operation_goto);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexValueType_2<OpIndex, ReduceIsNullContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex = Self::reduce_operation_is_null);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexRootIndex<OpIndex, ReduceIsRootConstantContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: RootIndex) -> OpIndex = Self::reduce_operation_is_root_constant);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsContext<OpIndex, OptionalOpIndex, ReduceJSStackCheckContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: JSStackCheckOpKind) -> OpIndex = Self::reduce_operation_js_stack_check);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith7Args<ReduceLoadContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: LoadOpKind, args_4: MemoryRepresentation, args_5: RegisterRepresentation, args_6: i32, args_7: u8) -> OpIndex = Self::reduce_operation_load);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsObject<OpIndex, OpIndex, OpIndex, ReduceLoadDataViewElementContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: ExternalArrayType) -> OpIndex = Self::reduce_operation_load_data_view_element);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith9ArgsJsReceiver<OpIndex, OpIndex, OpIndex, OpIndex, ReduceLoadDictionaryFieldContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: usize, args_6: NameRef, args_7: FeedbackSource, args_8: bool, args_9: LazyDeoptOnThrow) -> OpIndex = Self::reduce_operation_load_dictionary_field);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsWord32<OpIndex, CppHeapPointerTagRange, ReduceLoadExternalPointerContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: CppHeapPointerTagRange) -> OpIndex = Self::reduce_operation_load_external_pointer);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsObjectWord32<OpIndex, OpIndex, ReduceLoadFieldByIndexContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::reduce_operation_load_field_by_index);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsWord64<OpIndex, ReduceLoadMessageContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex = Self::reduce_operation_load_message);
rt::forward!(BlockInstrumentationReducer as ReduceOperation<ReduceLoadRootRegisterContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_load_root_register);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndex_2<OpIndex, OpIndex, ReduceLoadStackArgumentContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::reduce_operation_load_stack_argument);
rt::forward!(BlockInstrumentationReducer as ReduceOperation_4<ReduceLoadStackPointerContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_load_stack_pointer);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsOpIndexLoadOpKind<OpIndex, OpIndex, ReduceLoadTrustedPointerContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: LoadOpKind, args_4: CppHeapPointerTagRange, args_5: i32) -> OpIndex = Self::reduce_operation_load_trusted_pointer);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsOpIndexObject<OpIndex, OpIndex, ReduceLoadTypedElementContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: ExternalArrayType) -> OpIndex = Self::reduce_operation_load_typed_element);
rt::forward!(BlockInstrumentationReducer as ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_major_gc_for_compiler_testing);

impl<Args0: Copy>
    ReduceOperationWithArgs<
        Args0,
        ReduceMakeTupleContinuation<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
where
    GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>: ReduceMakeTuple<
            Args0,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_make_tuple::<Args0>(this, args)
    }
}

rt::forward!(BlockInstrumentationReducer as ReduceOperationWith7ArgsObject<OpIndex, OpIndex, OpIndex, ReduceMaybeGrowFastElementsContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: OpIndex, args_6: GrowFastElementsMode, args_7: FeedbackSource) -> OpIndex = Self::reduce_operation_maybe_grow_fast_elements);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsAtomicMemoryOrder<ReduceMemoryBarrierContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex = Self::reduce_operation_memory_barrier);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndex_4<ReduceMemoryCopyContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::reduce_operation_memory_copy);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndex_3<ReduceMemoryFillContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::reduce_operation_memory_fill);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsSmiCreateArgumentsType<OpIndex, ReduceNewArgumentsElementsContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: CreateArgumentsType, args_3: i32) -> OpIndex = Self::reduce_operation_new_arguments_elements);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsWord64NewArrayOpKind<OpIndex, ReduceNewArrayContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: NewArrayOpKind, args_3: AllocationType) -> OpIndex = Self::reduce_operation_new_array);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsWord32<OpIndex, OpIndex, ReduceNewConsStringContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::reduce_operation_new_cons_string);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsValueType<ReduceNullContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: ValueType) -> OpIndex = Self::reduce_operation_null);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsObjectObjectIsOpKind<OpIndex, ReduceObjectIsContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: ObjectIsOpKind, args_3: ObjectIsOpInputAssumptions) -> OpIndex = Self::reduce_operation_object_is);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexNumericKind<OpIndex, ReduceObjectIsNumericValueContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex = Self::reduce_operation_object_is_numeric_value);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsI32<ReduceOsrValueContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: i32) -> OpIndex = Self::reduce_operation_osr_value);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsWord<OpIndex, ReduceOverflowCheckedBinopContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OverflowCheckedBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_operation_overflow_checked_binop);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexOverflowCheckedUnaryOpKind<OpIndex, ReduceOverflowCheckedUnaryContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OverflowCheckedUnaryOpKind, args_3: WordRepresentation) -> OpIndex = Self::reduce_operation_overflow_checked_unary);
rt::forward!(BlockInstrumentationReducer as ReduceOperation_8<ReducePauseContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_pause);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexRegisterRepresentation<ReducePendingLoopPhiContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex = Self::reduce_operation_pending_loop_phi);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexVector<ReducePhiContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), ()>: reduce_operation(this: *mut Self, args: ConstVector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex = Self::reduce_operation_phi);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexFeedbackSource<OpIndex, ReducePrepareForLoopContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: FeedbackSource) -> OpIndex = Self::reduce_operation_prepare_for_loop);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsObjectEagerFrameState<OpIndex, OpIndex, ReduceProcessWasmArgumentContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::reduce_operation_process_wasm_argument);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsAny<V<Any>, ReduceProjectionContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), ()>: reduce_operation(this: *mut Self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex = Self::reduce_operation_projection);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsObject<OpIndex, ReduceRetainContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex = Self::reduce_operation_retain);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsWord32OpIndex<OpIndex, Vector<OpIndex>, ReduceReturnContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex = Self::reduce_operation_return);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsRootIndex<ReduceRootConstantContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: RootIndex) -> OpIndex = Self::reduce_operation_root_constant);

impl<Args0: Copy>
    ReduceOperationWith2ArgsFixedArray<
        Args0,
        ReduceRttCanonContinuation<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
where
    GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>: ReduceRttCanon<
            Args0,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0, args_2: ModuleTypeIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_rtt_canon::<Args0>(this, args, args_2)
    }
}

rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsAbortReason<ReduceRuntimeAbortContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: AbortReason) -> OpIndex = Self::reduce_operation_runtime_abort);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexSameValueOpMode<OpIndex, ReduceSameValueContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: SameValueOpMode) -> OpIndex = Self::reduce_operation_same_value);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith6Args<OpIndex, OpIndex, OpIndex, ReduceSelectContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: RegisterRepresentation, args_5: BranchHint, args_6: SelectOpImplementation) -> OpIndex = Self::reduce_operation_select);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsObject_2<OpIndex, ReduceSetContinuationPreservedEmbedderDataContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex = Self::reduce_operation_set_continuation_preserved_embedder_data);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsOpIndex<OpIndex, ReduceSetStackPointerContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex = Self::reduce_operation_set_stack_pointer);

impl<Args0: Copy, Args1: Copy>
    ReduceOperationWith4ArgsWordWord32<
        Args0,
        Args1,
        ReduceShiftContinuation<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
where
    GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>: ReduceShift<
            Args0,
            Args1,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_shift::<Args0, Args1>(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexSimd128BinopOpKind<OpIndex, ReduceSimd128BinopContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd128BinopOpKind) -> OpIndex = Self::reduce_operation_simd128_binop);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsU8<array<u8, 16>, ReduceSimd128ConstantContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: array<u8, 16>) -> OpIndex = Self::reduce_operation_simd128_constant);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexSimd128ExtractLaneOpKind<OpIndex, ReduceSimd128ExtractLaneContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128ExtractLaneOpKind, args_3: u8) -> OpIndex = Self::reduce_operation_simd128_extract_lane);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith8ArgsSimd128LaneMemoryOpMode<OpIndex, OpIndex, ReduceSimd128LaneMemoryContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: Simd128LaneMemoryOpMode, args_5: LoadOpKind, args_6: LaneKind, args_7: u8, args_8: i32) -> OpIndex = Self::reduce_operation_simd128_lane_memory);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsOpIndexOpIndexLoadOpKind<ReduceSimd128LoadPairDeinterleaveContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: LoadOpKind, args_4: Simd128LoadPairDeinterleaveOpKind) -> OpIndex = Self::reduce_operation_simd128_load_pair_deinterleave);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<OpIndex, ReduceSimd128LoadTransformContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: LoadOpKind, args_4: Simd128LoadTransformOpTransformKind, args_5: i32) -> OpIndex = Self::reduce_operation_simd128_load_transform);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<ReduceSimd128MoveLaneContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd128ReplaceLaneOpKind, args_4: u8, args_5: u8) -> OpIndex = Self::reduce_operation_simd128_move_lane);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexSimd128ReduceOpKind<ReduceSimd128ReduceContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128ReduceOpKind) -> OpIndex = Self::reduce_operation_simd128_reduce);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsOpIndexOpIndex<OpIndex, OpIndex, ReduceSimd128ReplaceLaneContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd128ReplaceLaneOpKind, args_4: u8) -> OpIndex = Self::reduce_operation_simd128_replace_lane);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexSimd128ShiftOpKind<OpIndex, OpIndex, ReduceSimd128ShiftContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd128ShiftOpKind) -> OpIndex = Self::reduce_operation_simd128_shift);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsOpIndexOpIndexSimd128ShuffleOpKind<OpIndex, array<u8, 16>, ReduceSimd128ShuffleContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd128ShuffleOpKind, args_4: array<u8, 16>) -> OpIndex = Self::reduce_operation_simd128_shuffle);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexSimd128SplatOpKind<OpIndex, ReduceSimd128SplatContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex = Self::reduce_operation_simd128_splat);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsOpIndexOpIndexOpIndex<OpIndex, ReduceSimd128TernaryContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: Simd128TernaryOpKind) -> OpIndex = Self::reduce_operation_simd128_ternary);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexSimd128TestOpKind<OpIndex, ReduceSimd128TestContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex = Self::reduce_operation_simd128_test);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexSimd128UnaryOpKind<OpIndex, ReduceSimd128UnaryContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex = Self::reduce_operation_simd128_unary);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexSimd256BinopOpKind<OpIndex, ReduceSimd256BinopContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd256BinopOpKind) -> OpIndex = Self::reduce_operation_simd256_binop);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsU8_2<array<u8, 32>, ReduceSimd256ConstantContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: array<u8, 32>) -> OpIndex = Self::reduce_operation_simd256_constant);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexU8<OpIndex, ReduceSimd256Extract128LaneContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex = Self::reduce_operation_simd256_extract128_lane);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<OpIndex, ReduceSimd256LoadTransformContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: LoadOpKind, args_4: Simd256LoadTransformOpTransformKind, args_5: i32) -> OpIndex = Self::reduce_operation_simd256_load_transform);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexSimd256ShiftOpKind<OpIndex, OpIndex, ReduceSimd256ShiftContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd256ShiftOpKind) -> OpIndex = Self::reduce_operation_simd256_shift);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexU8_2<OpIndex, ReduceSimd256ShufdContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex = Self::reduce_operation_simd256_shufd);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexU8<OpIndex, ReduceSimd256ShufpsContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: u8) -> OpIndex = Self::reduce_operation_simd256_shufps);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexSimd256SplatOpKind<ReduceSimd256SplatContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd256SplatOpKind) -> OpIndex = Self::reduce_operation_simd256_splat);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsOpIndexOpIndexOpIndexSimd256TernaryOpKind<OpIndex, ReduceSimd256TernaryContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: Simd256TernaryOpKind) -> OpIndex = Self::reduce_operation_simd256_ternary);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexSimd256UnaryOpKind<OpIndex, ReduceSimd256UnaryContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd256UnaryOpKind) -> OpIndex = Self::reduce_operation_simd256_unary);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexSimd256UnpackOpKind<OpIndex, ReduceSimd256UnpackContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd256UnpackOpKind) -> OpIndex = Self::reduce_operation_simd256_unpack);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndex_4<OpIndex, ReduceSimdPack128To256Continuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::reduce_operation_simd_pack128_to256);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexStackCheckKind<OpIndex, ReduceStackPointerGreaterThanContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: StackCheckKind) -> OpIndex = Self::reduce_operation_stack_pointer_greater_than);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsI32<ReduceStackSlotContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex = Self::reduce_operation_stack_slot);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsWord32Str<OpIndex, ReduceStaticAssertContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: *const i8) -> OpIndex = Self::reduce_operation_static_assert);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith11Args<ReduceStoreContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: OpIndex, args_4: LoadOpKind, args_5: MemoryRepresentation, args_6: WriteBarrierKind, args_7: optional<u8>, args_8: i32, args_9: u8, args_10: bool, args_11: TrustedPointerTag) -> OpIndex = Self::reduce_operation_store);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith6ArgsObjectWord64<OpIndex, OpIndex, OpIndex, ReduceStoreDataViewElementContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: OpIndex, args_6: ExternalArrayType) -> OpIndex = Self::reduce_operation_store_data_view_element);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsWord64<OpIndex, OpIndex, ReduceStoreMessageContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::reduce_operation_store_message);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith6ArgsOpIndex<OpIndex, OpIndex, ReduceStoreTypedElementContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: OpIndex, args_6: ExternalArrayType) -> OpIndex = Self::reduce_operation_store_typed_element);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsOpIndex_3<OpIndex, ReduceStringAsWtf16Continuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex = Self::reduce_operation_string_as_wtf16);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsString<OpIndex, OpIndex, ReduceStringAtContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: StringAtOpKind) -> OpIndex = Self::reduce_operation_string_at);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsStringString<OpIndex, ReduceStringComparisonContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: StringComparisonOpKind) -> OpIndex = Self::reduce_operation_string_comparison);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsSmi<OpIndex, OpIndex, ReduceStringConcatContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::reduce_operation_string_concat);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndex_3<OpIndex, OpIndex, ReduceStringFromCodePointAtContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::reduce_operation_string_from_code_point_at);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsStringStringSmi<OpIndex, OpIndex, ReduceStringIndexOfContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::reduce_operation_string_index_of);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsString<OpIndex, ReduceStringLengthContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex = Self::reduce_operation_string_length);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith7ArgsJsFunction<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, ReduceStringLocaleCompareIntlContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: OpIndex, args_6: OpIndex, args_7: LazyDeoptOnThrow) -> OpIndex = Self::reduce_operation_string_locale_compare_intl);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsString<OpIndex, ReduceStringOrOddballStrictEqualContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::reduce_operation_string_or_oddball_strict_equal);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsOpIndex_4<OpIndex, ReduceStringPrepareForGetCodeUnitContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex = Self::reduce_operation_string_prepare_for_get_code_unit);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsStringWord32_2<OpIndex, OpIndex, ReduceStringSliceContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::reduce_operation_string_slice);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsStringWord32<OpIndex, OpIndex, ReduceStringSubstringContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::reduce_operation_string_substring);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsOpIndexStringToCaseIntlOpKind<OpIndex, OpIndex, OpIndex, ReduceStringToCaseIntlContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: StringToCaseIntlOpKind, args_5: LazyDeoptOnThrow) -> OpIndex = Self::reduce_operation_string_to_case_intl);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith9ArgsOptionalOpIndex<OpIndex, OpIndex, OptionalOpIndex, ReduceStructAtomicRMWContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OptionalOpIndex, args_4: AtomicRMWOpBinOp, args_5: *const StructType, args_6: ModuleTypeIndex, args_7: i32, args_8: CheckForNull, args_9: AtomicMemoryOrder) -> OpIndex = Self::reduce_operation_struct_atomic_rmw);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith8ArgsOptionalOpIndexStructType<OpIndex, OptionalOpIndex, ReduceStructGetContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: *const StructType, args_4: ModuleTypeIndex, args_5: i32, args_6: bool, args_7: CheckForNull, args_8: optional<u8>) -> OpIndex = Self::reduce_operation_struct_get);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith10Args<OpIndex, OpIndex, OptionalOpIndex, ReduceStructSetContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OptionalOpIndex, args_4: *const StructType, args_5: ModuleTypeIndex, args_6: i32, args_7: CheckForNull, args_8: optional<u8>, args_9: WriteBarrierKind, args_10: StructSetOpKind) -> OpIndex = Self::reduce_operation_struct_set);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsWord32SwitchOpCase<V<Word32>, ReduceSwitchContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: Vector<SwitchOpCase>, args_3: *mut Block, args_4: BranchHint) -> OpIndex = Self::reduce_operation_switch);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation, args_3: RegisterRepresentation, args_4: TaggedBitcastOpKind) -> OpIndex = Self::reduce_operation_tagged_bitcast);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexVector<OpIndex, Vector<OpIndex>, ReduceTailCallContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: Vector<OpIndex>, args_3: *const TSCallDescriptor) -> OpIndex = Self::reduce_operation_tail_call);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsObjectLazyFrameStateObjectConversion<OpIndex, OpIndex, OpIndex, ReduceToNumberOrNumericContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: ObjectConversion, args_5: LazyDeoptOnThrow) -> OpIndex = Self::reduce_operation_to_number_or_numeric);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith6ArgsJsArray<OpIndex, OpIndex, OpIndex, ReduceTransitionAndStoreArrayElementContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: TransitionAndStoreArrayElementOpKind, args_5: MaybeHandle<Map>, args_6: MaybeHandle<Map>) -> OpIndex = Self::reduce_operation_transition_and_store_array_element);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexElementsTransition<OpIndex, ReduceTransitionElementsKindContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: ElementsTransition) -> OpIndex = Self::reduce_operation_transition_elements_kind);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsHeapObject<OpIndex, OpIndex, OpIndex, ReduceTransitionElementsKindOrCheckMapContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: ElementsTransitionWithMultipleSources) -> OpIndex = Self::reduce_operation_transition_elements_kind_or_check_map);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsOpIndexOptionalOpIndex<OpIndex, OptionalOpIndex, ReduceTrapIfContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: bool, args_4: TrapId) -> OpIndex = Self::reduce_operation_trap_if);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsJsPrimitive_2<OpIndex, ReduceTruncateJSPrimitiveToUntaggedContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind, args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions) -> OpIndex = Self::reduce_operation_truncate_js_primitive_to_untagged);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsJsPrimitive<OpIndex, OpIndex, ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, args_4: FeedbackSource) -> OpIndex = Self::reduce_operation_truncate_js_primitive_to_word32_or_deopt);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsOpIndex<OpIndex, ReduceTryChangeContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: TryChangeOpKind, args_3: FloatRepresentation, args_4: WordRepresentation) -> OpIndex = Self::reduce_operation_try_change);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexElementsKind<OpIndex, ReduceTypedArrayLengthContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: ElementsKind) -> OpIndex = Self::reduce_operation_typed_array_length);
rt::forward!(BlockInstrumentationReducer as ReduceOperation_2<ReduceUnreachableContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_unreachable);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexArrayType<OpIndex, OpIndex, ReduceWasmAllocateArrayContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: *const ArrayType) -> OpIndex = Self::reduce_operation_wasm_allocate_array);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexStructType<OpIndex, ReduceWasmAllocateStructContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: *const StructType, args_3: ModuleTypeIndex) -> OpIndex = Self::reduce_operation_wasm_allocate_struct);
rt::forward!(BlockInstrumentationReducer as ReduceOperation_9<ReduceWasmFXArgBufferContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_wasm_fx_arg_buffer);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsUsize<ReduceWasmIncCoverageCounterContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: usize) -> OpIndex = Self::reduce_operation_wasm_inc_coverage_counter);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexU32<OpIndex, ReduceWasmRefFuncContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: u32) -> OpIndex = Self::reduce_operation_wasm_ref_func);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWithArgsJsStackCheckOpKind<ReduceWasmStackCheckContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: JSStackCheckOpKind) -> OpIndex = Self::reduce_operation_wasm_stack_check);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOptionalOpIndex<OptionalOpIndex, ReduceWasmTrapContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OptionalOpIndex, args_2: TrapId) -> OpIndex = Self::reduce_operation_wasm_trap);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsOpIndexValueType<OpIndex, ReduceWasmTypeAnnotationContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex = Self::reduce_operation_wasm_type_annotation);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith4ArgsOpIndexOptionalOpIndexOptionalOpIndex<OpIndex, OptionalOpIndex, OptionalOpIndex, ReduceWasmTypeCastContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: OptionalOpIndex, args_4: WasmTypeCheckConfig) -> OpIndex = Self::reduce_operation_wasm_type_cast);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexOptionalOpIndexWasmTypeCheckConfig<OpIndex, OptionalOpIndex, ReduceWasmTypeCheckContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: WasmTypeCheckConfig) -> OpIndex = Self::reduce_operation_wasm_type_check);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith2ArgsJsWeakCollection<OpIndex, OpIndex, ReduceWeakCollectionGetContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::reduce_operation_weak_collection_get);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsOpIndexWord32PairBinopOpKind<OpIndex, ReduceWord32PairBinopContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: Word32PairBinopOpKind) -> OpIndex = Self::reduce_operation_word32_pair_binop);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::reduce_operation_word64_add3);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith5ArgsOpIndex<OpIndex, ReduceWord64AddSub128BinopContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: Word64AddSub128BinopOpKind) -> OpIndex = Self::reduce_operation_word64_add_sub128_binop);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsOpIndexWord64MulWideOpKind<OpIndex, ReduceWord64MulWideContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Word64MulWideOpKind) -> OpIndex = Self::reduce_operation_word64_mul_wide);

impl<Args0: Copy>
    ReduceOperationWith4ArgsWordWordBinopOpKind<
        Args0,
        ReduceWordBinopContinuation<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >,
        (),
        (),
    > for BlockInstrumentationReducer
where
    ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>:
        ReduceWordBinopWithArgs<Args0, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation::<Args0>(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(BlockInstrumentationReducer as ReduceOperationWith7ArgsWord<OpIndex, OpIndex, ReduceWordBinopDeoptOnOverflowContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: WordBinopDeoptOnOverflowOpKind, args_5: WordRepresentation, args_6: FeedbackSource, args_7: CheckForMinusZeroMode) -> OpIndex = Self::reduce_operation_word_binop_deopt_on_overflow);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith3ArgsWord<OpIndex, ReduceWordUnaryContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: WordUnaryOpKind, args_3: WordRepresentation) -> OpIndex = Self::reduce_operation_word_unary);
rt::forward!(BlockInstrumentationReducer as ReduceCatchBlockBegin<V<Any>, (), (), (), ()>: reduce_catch_block_begin(this: *mut Self) -> V<Any> = Self::reduce_catch_block_begin);

pub unsafe fn create_counters_array(isolate: *mut Isolate) -> Handle<HeapObject> {
    Handle::<HeapObject>::make_heap_object(
        ReadOnlyRoots::from_isolate(isolate).basic_block_counters_marker().base.base,
        isolate,
    )
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/block_instrumentation_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
