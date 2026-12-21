// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/uniform-reducer-adapter.h

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::array::array;
use crate::lib::optional::optional_2;
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::{List1, List1_3};
use crate::src::base::vector::Vector;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType,
};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor, AssemblerOpInterfaceDuplicationOptimizationReducer,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor,
    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor, AssemblerOpInterfaceLoopPeelingReducerGraphVisitor,
    AssemblerOpInterfaceMachineLoweringReducer, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
    AssemblerOpInterfaceSelectLoweringReducer, AssemblerOpInterfaceStoreStoreEliminationReducer,
    AssemblerOpInterfaceValueNumberingReducer, AssemblerOpInterfaceVariableReducer,
    AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor, EmitProjectionReducer, GraphEmitter, StackBottom,
};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, EagerFrameState, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, Simd128, Simd256, V, Word32,
    Word64,
};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArgumentsLengthOpKind, ArrayAtomicRMWOp,
    ArrayGetOp, ArrayLengthOp, ArraySetOp, ArraySetOpKind, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicRMWOpBinOp,
    AtomicWord32PairOp, AtomicWord32PairOpKind, BigIntBinopOp, BigIntBinopOpKind, BigIntComparisonOp,
    BigIntComparisonOpKind, BigIntUnaryOp, BigIntUnaryOpKind, BitcastWord32PairToFloat64Op, BranchOp, CallOp,
    CatchBlockBeginOp, ChangeOp, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOp, ChangeOrDeoptOpKind,
    CheckEqualsInternalizedStringOp, CheckExceptionOp, CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp,
    CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp, CompareMapsOp, ComparisonOp, ComparisonOpKind, ConstantOp,
    ConstantOpKind, ConstantOpStorage, ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOp, ConvertOpKind, ConvertUntaggedToJSPrimitiveOp,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp, ConvertWordToSmiOrDeoptOpInputInterpretation, DeadOp, DebugBreakOp, DebugPrintOp,
    DeoptimizeIfOp, DeoptimizeOp, DidntThrowOp, DoubleArrayMinMaxOp, DoubleArrayMinMaxOpKind,
    EnsureWritableFastElementsOp, ExternConvertAnyOp, FastApiCallOp, FastApiCallParameters, FindOrderedHashEntryOp,
    FindOrderedHashEntryOpKind, Float64SameValueOp, FloatBinopOp, FloatBinopOpKind, FloatIsOp, FloatUnaryOp,
    FloatUnaryOpKind, FrameConstantOp, FrameConstantOpKind, FrameStateOp, GenericBinopOp, GenericBinopOpKind,
    GenericUnopOp, GenericUnopOpKind, GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, IsNullOp,
    IsRootConstantOp, JSStackCheckOp, JSStackCheckOpKind, LaneKind, LoadDataViewElementOp, LoadDictionaryFieldOp,
    LoadExternalPointerOp, LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOpKind, LoadRootRegisterOp,
    LoadStackArgumentOp, LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp,
    MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp, MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp,
    NewArrayOp, NewArrayOpKind, NewConsStringOp, NullOp, NumericKind, ObjectIsNumericValueOp, ObjectIsOp,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, OsrValueOp, OverflowCheckedBinopOp,
    OverflowCheckedBinopOpKind, OverflowCheckedUnaryOp, OverflowCheckedUnaryOpKind, ParameterOp, PauseOp,
    PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp, ProjectionOp, RetainOp, ReturnOp, RootConstantOp,
    RttCanonOp, RuntimeAbortOp, SameValueOp, SameValueOpMode, SelectOp, SelectOpImplementation,
    SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, ShiftOpKind, Simd128BinopOp,
    Simd128BinopOpKind, Simd128ConstantOp, Simd128ExtractLaneOp, Simd128ExtractLaneOpKind, Simd128LaneMemoryOp,
    Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOp, Simd128LoadPairDeinterleaveOpKind, Simd128LoadTransformOp,
    Simd128LoadTransformOpTransformKind, Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReduceOpKind, Simd128ReplaceLaneOp,
    Simd128ReplaceLaneOpKind, Simd128ShiftOp, Simd128ShiftOpKind, Simd128ShuffleOp, Simd128ShuffleOpKind,
    Simd128SplatOp, Simd128SplatOpKind, Simd128TernaryOp, Simd128TernaryOpKind, Simd128TestOp, Simd128TestOpKind,
    Simd128UnaryOp, Simd128UnaryOpKind, Simd256BinopOp, Simd256BinopOpKind, Simd256ConstantOp, Simd256Extract128LaneOp,
    Simd256LoadTransformOp, Simd256LoadTransformOpTransformKind, Simd256PermqOp, Simd256ShiftOp, Simd256ShiftOpKind,
    Simd256ShufdOp, Simd256ShufpsOp, Simd256SplatOp, Simd256SplatOpKind, Simd256TernaryOp, Simd256TernaryOpKind,
    Simd256UnaryOp, Simd256UnaryOpKind, Simd256UnpackOp, Simd256UnpackOpKind, SimdPack128To256Op,
    StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp, StoreDataViewElementOp, StoreMessageOp, StoreOp,
    StoreTypedElementOp, StringAsWtf16Op, StringAtOp, StringAtOpKind, StringComparisonOp, StringComparisonOpKind,
    StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp, StringLocaleCompareIntlOp,
    StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp, StringSliceOp, StringSubstringOp, StringToCaseIntlOp,
    StringToCaseIntlOpKind, StructAtomicRMWOp, StructGetOp, StructSetOp, StructSetOpKind, SwitchOp, SwitchOpCase,
    TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOpKind, TailCallOp, ToNumberOrNumericOp,
    TransitionAndStoreArrayElementOp, TransitionAndStoreArrayElementOpKind, TransitionElementsKindOp,
    TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions, TruncateJSPrimitiveToUntaggedOpUntaggedKind,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOpKind, TypedArrayLengthOp, UnreachableOp,
    WasmAllocateArrayOp, WasmAllocateStructOp, WasmFXArgBufferOp, WasmIncCoverageCounterOp, WasmRefFuncOp,
    WasmStackCheckOp, WasmTrapOp, WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, WeakCollectionGetOp,
    Word32PairBinopOp, Word32PairBinopOpKind, Word64Add3Op, Word64AddSub128BinopOp, Word64AddSub128BinopOpKind,
    Word64MulWideOp, Word64MulWideOpKind, WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOpKind, WordBinopOp,
    WordBinopOpKind, WordUnaryOp, WordUnaryOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAbortCSADcheckContinuation_2, ReduceAllocateContinuation_2, ReduceAnyConvertExternContinuation_2,
    ReduceArgumentsLengthContinuation_2, ReduceArrayAtomicRMWContinuation_2, ReduceArrayGetContinuation_2,
    ReduceArrayLengthContinuation_2, ReduceArraySetContinuation_2, ReduceAssertNotNullContinuation_2,
    ReduceAssumeMapContinuation_2, ReduceAtomicRMWContinuation_2, ReduceAtomicWord32PairContinuation_2,
    ReduceBigIntBinopContinuation_2, ReduceBigIntComparisonContinuation_2, ReduceBigIntUnaryContinuation_2,
    ReduceBitcastWord32PairToFloat64Continuation_2, ReduceBranchContinuation_2, ReduceCallContinuation_2,
    ReduceCatchBlockBeginContinuation_2, ReduceChangeContinuation_2, ReduceChangeOrDeoptContinuation_2,
    ReduceCheckEqualsInternalizedStringContinuation_2, ReduceCheckExceptionContinuation_2,
    ReduceCheckHomomorphicContinuation_2, ReduceCheckMaglevTypeContinuation_2, ReduceCheckMapsContinuation_2,
    ReduceCheckTurboshaftTypeOfContinuation_2, ReduceCheckedClosureContinuation_2, ReduceCommentContinuation_2,
    ReduceCompareMapsContinuation_2, ReduceComparisonContinuation_2, ReduceConstantContinuation_2,
    ReduceConvertContinuation_2, ReduceConvertJSPrimitiveToObjectContinuation_2,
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
    ReduceGlobalSetContinuation_2, ReduceGotoContinuation_2, ReduceIsNullContinuation_2,
    ReduceIsRootConstantContinuation_2, ReduceJSStackCheckContinuation_2, ReduceLoadContinuation_2,
    ReduceLoadDataViewElementContinuation_2, ReduceLoadDictionaryFieldContinuation_2,
    ReduceLoadExternalPointerContinuation_2, ReduceLoadFieldByIndexContinuation_2, ReduceLoadMessageContinuation_2,
    ReduceLoadRootRegisterContinuation_2, ReduceLoadStackArgumentContinuation_2, ReduceLoadStackPointerContinuation_2,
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
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::objects::string::String;
use crate::src::objects::union::JSPrimitive;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerDeadCodeEliminationReducer, AssemblerInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    AssemblerLateLoadEliminationReducer, AssemblerLoadStoreSimplificationReducer, AssemblerMachineLoweringReducer,
    AssemblerMachineOptimizationReducer, AssemblerSelectLoweringReducer, AssemblerVariableReducer,
};
use rt::{Place as _, Ptr, Text as _};

impl
    ReduceAbortCSADcheckContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex { self.this_.reduce_abort_csa_dcheck_op_index_3(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AbortCSADcheckOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_abort_csa_dcheck_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceAllocateContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: AllocationType, args_3: AllocationAlignment) -> OpIndex {
        self.this_.reduce_allocate_2::<OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AllocateOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_allocate_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceAnyConvertExternContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: SharedFlag, args_3: bool) -> OpIndex {
        self.this_.reduce_any_convert_extern_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AnyConvertExternOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_any_convert_extern_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceArgumentsLengthContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        self.this_.reduce_arguments_length_2(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArgumentsLengthOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_arguments_length_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceArrayAtomicRMWContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex {
        self.this_.reduce_array_atomic_rmw_op_index_3(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayAtomicRMWOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_array_atomic_rmw_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceArrayGetContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ptr<ArrayType>,
        args_4: bool,
        args_5: optional_2<u8>,
        args_6: SharedFlag,
    ) -> OpIndex {
        self.this_.reduce_array_get_op_index_3(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayGetOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_array_get_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceArrayLengthContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex {
        self.this_.reduce_array_length_op_index_3(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayLengthOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_array_length_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceArraySetContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: SharedFlag,
        args_6: optional_2<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOpKind,
    ) -> OpIndex {
        self.this_.reduce_array_set_op_index_3(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArraySetOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_array_set_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceAssertNotNullContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OptionalOpIndex, args_3: ValueType, args_4: TrapId) -> OpIndex {
        self.this_.reduce_assert_not_null_2::<OpIndex, OptionalOpIndex>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssertNotNullOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_assert_not_null_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceAssumeMapContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ZoneCompactSet<MapRef>) -> OpIndex {
        self.this_.reduce_assume_map_2::<OpIndex>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<AssumeMapOp>) -> OpIndex {
        self.this_.reduce_input_graph_assume_map_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceAtomicRMWContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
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
        self.this_.reduce_atomic_rmw_op_index_3(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicRMWOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_atomic_rmw_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceAtomicWord32PairContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        self.this_.reduce_atomic_word32_pair_2::<OpIndex, OptionalOpIndex, OptionalOpIndex>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicWord32PairOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_atomic_word32_pair_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceBigIntBinopContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: BigIntBinopOpKind) -> OpIndex {
        self.this_.reduce_bigint_binop_op_index_3(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<BigIntBinopOp>) -> OpIndex {
        self.this_.reduce_input_graph_bigint_binop_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceBigIntComparisonContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: BigIntComparisonOpKind) -> OpIndex {
        self.this_.reduce_bigint_comparison_2::<OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntComparisonOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_bigint_comparison_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceBigIntUnaryContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        self.this_.reduce_bigint_unary_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<BigIntUnaryOp>) -> OpIndex {
        self.this_.reduce_input_graph_bigint_unary_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceBitcastWord32PairToFloat64Continuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_bitcast_word32_pair_to_float64_2::<OpIndex>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BitcastWord32PairToFloat64Op>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_bitcast_word32_pair_to_float64_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceBranchContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: V<Word32>, args_2: Ptr<Block>, args_3: Ptr<Block>, args_4: BranchHint) -> OpIndex {
        self.this_.reduce_branch_2::<V<Word32>>(args, args_2, args_3, args_4)
    }
}

impl ReduceCallContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> OpIndex {
        self.this_.reduce_call_4(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<CallOp>) -> OpIndex {
        self.this_.reduce_input_graph_call_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceCatchBlockBeginContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self) -> V<Object> { self.this_.reduce_catch_block_begin() }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CatchBlockBeginOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_catch_block_begin_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceChangeContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        self.this_.reduce_change_4::<OpIndex, RegisterRepresentation, RegisterRepresentation, 0>(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_change_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceChangeOrDeoptContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        self.this_.reduce_change_or_deopt_op_index_3(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOrDeoptOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_change_or_deopt_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceCheckEqualsInternalizedStringContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_check_equals_internalized_string_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckEqualsInternalizedStringOp>,
    ) -> OpIndex {
        self.this_
            .reduce_input_graph_check_equals_internalized_string_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceCheckExceptionContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckExceptionOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_check_exception_2::<AssemblerDeadCodeEliminationReducer, List1, DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>>(ig_index, operation)
    }
}

impl
    ReduceCheckHomomorphicContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        self.this_.reduce_check_homomorphic_op_index_3(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckHomomorphicOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_check_homomorphic_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceCheckMaglevTypeContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: NodeType) -> OpIndex {
        self.this_.reduce_check_maglev_type_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMaglevTypeOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_check_maglev_type_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceCheckMapsContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        self.this_.reduce_check_maps_op_index_3(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<CheckMapsOp>) -> OpIndex {
        self.this_.reduce_input_graph_check_maps_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceCheckTurboshaftTypeOfContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: RegisterRepresentation, args_3: Type, args_4: bool) -> OpIndex {
        self.this_.reduce_check_turboshaft_type_of_2(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckTurboshaftTypeOfOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_check_turboshaft_type_of_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceCheckedClosureContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Handle_2<FeedbackCell>) -> OpIndex {
        self.this_.reduce_checked_closure_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckedClosureOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_checked_closure_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceCommentContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: Ptr<i8>) -> OpIndex { self.this_.reduce_comment_2(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CommentOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_comment_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceCompareMapsContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OptionalOpIndex, args_3: ZoneCompactSet<MapRef>) -> OpIndex {
        self.this_.reduce_compare_maps_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<CompareMapsOp>) -> OpIndex {
        self.this_.reduce_input_graph_compare_maps_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceComparisonContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        self.this_.reduce_comparison_4::<OpIndex, RegisterRepresentation>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ComparisonOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_comparison_2::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >, EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>(
            ig_index, operation
        )
    }
}

impl ReduceConstantContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: ConstantOpKind, args_2: ConstantOpStorage) -> OpIndex {
        self.this_.reduce_constant_4::<ConstantOpStorage>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConstantOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_constant_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceConvertContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ConvertOpKind, args_3: ConvertOpKind) -> OpIndex {
        self.this_.reduce_convert_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<ConvertOp>) -> OpIndex {
        self.this_.reduce_input_graph_convert_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceConvertJSPrimitiveToObjectContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        self.this_.reduce_convert_js_primitive_to_object_op_index_3(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToObjectOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_convert_js_primitive_to_object_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceConvertJSPrimitiveToUntaggedContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        self.this_.reduce_convert_js_primitive_to_untagged_2::<OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        self.this_
            .reduce_input_graph_convert_js_primitive_to_untagged_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        self.this_
            .reduce_convert_js_primitive_to_untagged_or_deopt_op_index_3(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_convert_js_primitive_to_untagged_or_deopt_dead_code_elimination_reducer(
            ig_index, operation,
        )
    }
}

impl
    ReduceConvertUntaggedToJSPrimitiveContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        self.this_.reduce_convert_untagged_to_js_primitive_op_index_3(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertUntaggedToJSPrimitiveOp>,
    ) -> OpIndex {
        self.this_
            .reduce_input_graph_convert_untagged_to_js_primitive_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceConvertWordToSmiOrDeoptContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        self.this_.reduce_convert_word_to_smi_or_deopt_op_index_3(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertWordToSmiOrDeoptOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_convert_word_to_smi_or_deopt_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceDeadContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_dead_4() }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeadOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_dead_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceDebugBreakContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_debug_break_4() }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugBreakOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_debug_break_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceDebugPrintContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OptionalOpIndex, args_3: RegisterRepresentation) -> OpIndex {
        self.this_.reduce_debug_print_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugPrintOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_debug_print_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceDeoptimizeContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Ptr<DeoptimizeParameters>) -> OpIndex {
        self.this_.reduce_deoptimize_2::<OpIndex>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_deoptimize_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceDeoptimizeIfContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: Ptr<DeoptimizeParameters>,
    ) -> OpIndex {
        self.this_.reduce_deoptimize_if_2::<OpIndex, OpIndex>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_deoptimize_if_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceDidntThrowContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DidntThrowOp>,
    ) -> OpIndex {
        self.this_
            .reduce_input_graph_didnt_throw_2::<AssemblerDeadCodeEliminationReducer, List1, DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>(ig_index, operation)
    }
}

impl
    ReduceDoubleArrayMinMaxContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: DoubleArrayMinMaxOpKind) -> OpIndex {
        self.this_.reduce_double_array_min_max_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DoubleArrayMinMaxOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_double_array_min_max_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceEnsureWritableFastElementsContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_ensure_writable_fast_elements_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<EnsureWritableFastElementsOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_ensure_writable_fast_elements_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceExternConvertAnyContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: bool) -> OpIndex {
        self.this_.reduce_extern_convert_any_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ExternConvertAnyOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_extern_convert_any_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceFastApiCallContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: Ptr<FastApiCallParameters>,
        args_6: Vector<RegisterRepresentation>,
    ) -> OpIndex {
        self.this_.reduce_fast_api_call_op_index_3(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FastApiCallOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_fast_api_call_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceFindOrderedHashEntryContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: FindOrderedHashEntryOpKind) -> OpIndex {
        self.this_.reduce_find_ordered_hash_entry_2::<OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FindOrderedHashEntryOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_find_ordered_hash_entry_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceFloat64SameValueContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_float64_same_value_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Float64SameValueOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_float64_same_value_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceFloatBinopContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        self.this_.reduce_float_binop_2::<OpIndex>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatBinopOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_float_binop_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceFloatIsContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex {
        self.this_.reduce_float_is_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<FloatIsOp>) -> OpIndex {
        self.this_.reduce_input_graph_float_is_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceFloatUnaryContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: FloatUnaryOpKind, args_3: FloatRepresentation) -> OpIndex {
        self.this_.reduce_float_unary_2::<OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<FloatUnaryOp>) -> OpIndex {
        self.this_.reduce_input_graph_float_unary_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceFrameConstantContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: FrameConstantOpKind) -> OpIndex { self.this_.reduce_frame_constant_2(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameConstantOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_frame_constant_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceFrameStateContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: Vector<OpIndex>, args_2: bool, args_3: Ptr<FrameStateData>) -> OpIndex {
        self.this_.reduce_frame_state_4(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_dead_code_elimination_reducer(
        self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.this_.reduce_frame_state_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameStateOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_frame_state_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceGenericBinopContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.this_.reduce_generic_binop_op_index_3(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericBinopOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_generic_binop_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceGenericUnopContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.this_.reduce_generic_unop_op_index_3(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericUnopOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_generic_unop_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceGetContinuationPreservedEmbedderDataContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_get_continuation_preserved_embedder_data_4() }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_get_continuation_preserved_embedder_data_dead_code_elimination_reducer(
            ig_index, operation,
        )
    }
}

impl ReduceGlobalGetContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Ptr<WasmGlobal>) -> OpIndex {
        self.this_.reduce_global_get_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalGetOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_global_get_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceGlobalSetContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Ptr<WasmGlobal>) -> OpIndex {
        self.this_.reduce_global_set_2::<OpIndex, OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalSetOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_global_set_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceGotoContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: Ptr<Block>, args_2: bool) -> OpIndex { self.this_.reduce_goto_2(args, args_2) }
}

impl ReduceIsNullContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ValueType) -> OpIndex {
        self.this_.reduce_is_null_2::<OpIndex>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsNullOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_is_null_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceIsRootConstantContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: RootIndex) -> OpIndex {
        self.this_.reduce_is_root_constant_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsRootConstantOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_is_root_constant_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceJSStackCheckContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OptionalOpIndex, args_3: JSStackCheckOpKind) -> OpIndex {
        self.this_.reduce_js_stack_check_2::<OpIndex, OptionalOpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<JSStackCheckOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_js_stack_check_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceLoadContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        self.this_.reduce_load_2(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<LoadOp>) -> OpIndex {
        self.this_.reduce_input_graph_load_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceLoadDataViewElementContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        self.this_.reduce_load_data_view_element_op_index_3(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDataViewElementOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_load_data_view_element_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceLoadDictionaryFieldContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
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
        self.this_.reduce_load_dictionary_field_op_index_3(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDictionaryFieldOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_load_dictionary_field_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceLoadExternalPointerContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: CppHeapPointerTagRange) -> OpIndex {
        self.this_.reduce_load_external_pointer_2::<OpIndex, CppHeapPointerTagRange>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadExternalPointerOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_load_external_pointer_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceLoadFieldByIndexContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_load_field_by_index_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadFieldByIndexOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_load_field_by_index_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceLoadMessageContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex { self.this_.reduce_load_message_op_index_3(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<LoadMessageOp>) -> OpIndex {
        self.this_.reduce_input_graph_load_message_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceLoadRootRegisterContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_load_root_register_4() }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadRootRegisterOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_load_root_register_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceLoadStackArgumentContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_load_stack_argument_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackArgumentOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_load_stack_argument_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceLoadStackPointerContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_load_stack_pointer_4() }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackPointerOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_load_stack_pointer_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceLoadTrustedPointerContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        self.this_.reduce_load_trusted_pointer_op_index_3(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTrustedPointerOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_load_trusted_pointer_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceLoadTypedElementContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        self.this_.reduce_load_typed_element_op_index_3(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTypedElementOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_load_typed_element_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceMajorGCForCompilerTestingContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_major_gc_for_compiler_testing_4() }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MajorGCForCompilerTestingOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_major_gc_for_compiler_testing_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceMakeTupleContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MakeTupleOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_make_tuple_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceMaybeGrowFastElementsContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        self.this_.reduce_maybe_grow_fast_elements_op_index_3(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MaybeGrowFastElementsOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_maybe_grow_fast_elements_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceMemoryBarrierContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: AtomicMemoryOrder) -> OpIndex { self.this_.reduce_memory_barrier_2(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryBarrierOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_memory_barrier_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceMemoryCopyContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_memory_copy_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryCopyOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_memory_copy_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceMemoryFillContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_memory_fill_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryFillOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_memory_fill_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceNewArgumentsElementsContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: CreateArgumentsType, args_3: i32) -> OpIndex {
        self.this_.reduce_new_arguments_elements_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArgumentsElementsOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_new_arguments_elements_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceNewArrayContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: NewArrayOpKind, args_3: AllocationType) -> OpIndex {
        self.this_.reduce_new_array_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<NewArrayOp>) -> OpIndex {
        self.this_.reduce_input_graph_new_array_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceNewConsStringContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_new_cons_string_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewConsStringOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_new_cons_string_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceNullContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: ValueType) -> OpIndex { self.this_.reduce_null_2(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NullOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_null_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceObjectIsContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ObjectIsOpKind, args_3: ObjectIsOpInputAssumptions) -> OpIndex {
        self.this_.reduce_object_is_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<ObjectIsOp>) -> OpIndex {
        self.this_.reduce_input_graph_object_is_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceObjectIsNumericValueContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex {
        self.this_.reduce_object_is_numeric_value_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsNumericValueOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_object_is_numeric_value_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceOsrValueContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: i32) -> OpIndex { self.this_.reduce_osr_value_2(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OsrValueOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_osr_value_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceOverflowCheckedBinopContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.this_.reduce_overflow_checked_binop_2::<OpIndex>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedBinopOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_overflow_checked_binop_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceOverflowCheckedUnaryContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        self.this_.reduce_overflow_checked_unary_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedUnaryOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_overflow_checked_unary_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceParameterContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: i32, args_2: RegisterRepresentation, args_3: Ptr<i8>) -> OpIndex {
        self.this_.reduce_parameter_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ParameterOp>,
    ) -> OpIndex {
        self.this_
            .reduce_input_graph_parameter_2::<AssemblerDeadCodeEliminationReducer, List1, DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>(ig_index, operation)
    }
}

impl ReducePauseContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_pause_4() }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PauseOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_pause_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReducePendingLoopPhiContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        self.this_.reduce_pending_loop_phi_2(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PendingLoopPhiOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_pending_loop_phi_2::<AssemblerDeadCodeEliminationReducer, List1, DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>>(ig_index, operation)
    }
}

impl ReducePhiContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: Vector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        self.this_.reduce_phi_2(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PhiOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_phi_2::<AssemblerDeadCodeEliminationReducer, List1, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>(ig_index, operation)
    }
}

impl
    ReducePrepareForLoopContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        self.this_.reduce_prepare_for_loop_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PrepareForLoopOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_prepare_for_loop_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceProcessWasmArgumentContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_process_wasm_argument_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ProcessWasmArgumentOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_process_wasm_argument_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceProjectionContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        self.this_.reduce_projection_any_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ProjectionOp>,
    ) -> OpIndex {
        self.this_
            .reduce_input_graph_projection_2::<AssemblerDeadCodeEliminationReducer, List1, DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>(ig_index, operation)
    }
}

impl ReduceRetainContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex { self.this_.reduce_retain_2::<OpIndex>(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RetainOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_retain_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceReturnContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        self.this_.reduce_return_2::<OpIndex>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ReturnOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_return_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceRootConstantContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: RootIndex) -> OpIndex { self.this_.reduce_root_constant_2(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RootConstantOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_root_constant_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceRttCanonContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ModuleTypeIndex) -> OpIndex {
        self.this_.reduce_rtt_canon_op_index_2(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_dead_code_elimination_reducer(self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        self.this_.reduce_rtt_canon_5(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RttCanonOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_rtt_canon_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceRuntimeAbortContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: AbortReason) -> OpIndex { self.this_.reduce_runtime_abort_2(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RuntimeAbortOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_runtime_abort_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceSameValueContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: SameValueOpMode) -> OpIndex {
        self.this_.reduce_same_value_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<SameValueOp>) -> OpIndex {
        self.this_.reduce_input_graph_same_value_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceSelectContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        self.this_.reduce_select_3::<OpIndex, OpIndex, 0>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<SelectOp>) -> OpIndex {
        self.this_.reduce_input_graph_select_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceSetContinuationPreservedEmbedderDataContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex {
        self.this_.reduce_set_continuation_preserved_embedder_data_op_index_3(args)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_set_continuation_preserved_embedder_data_dead_code_elimination_reducer(
            ig_index, operation,
        )
    }
}

impl
    ReduceSetStackPointerContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex { self.this_.reduce_set_stack_pointer_op_index_3(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetStackPointerOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_set_stack_pointer_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceShiftContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.this_.reduce_shift_5::<OpIndex, OpIndex>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ShiftOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_shift_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128BinopContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Simd128BinopOpKind) -> OpIndex {
        self.this_.reduce_simd128_binop_2::<OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128BinopOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_binop_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128ConstantContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: array<u8, 16>) -> OpIndex {
        self.this_.reduce_simd128_constant_2::<array<u8, 16>>(args)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ConstantOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_constant_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128ExtractLaneContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd128ExtractLaneOpKind, args_3: u8) -> OpIndex {
        self.this_.reduce_simd128_extract_lane_2::<OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ExtractLaneOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_extract_lane_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128LaneMemoryContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128LaneMemoryOpMode,
        args_5: LoadOpKind,
        args_6: LaneKind,
        args_7: u8,
        args_8: i32,
    ) -> OpIndex {
        self.this_.reduce_simd128_lane_memory_op_index_3(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LaneMemoryOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_lane_memory_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128LoadPairDeinterleaveContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        self.this_.reduce_simd128_load_pair_deinterleave_2(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadPairDeinterleaveOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_load_pair_deinterleave_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128LoadTransformContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        self.this_.reduce_simd128_load_transform_2::<OpIndex>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadTransformOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_load_transform_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128MoveLaneContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        self.this_.reduce_simd128_move_lane_2(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128MoveLaneOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_move_lane_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128ReduceContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd128ReduceOpKind) -> OpIndex {
        self.this_.reduce_simd128_reduce_2(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReduceOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_reduce_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128ReplaceLaneContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        self.this_.reduce_simd128_replace_lane_op_index_3(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReplaceLaneOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_replace_lane_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128ShiftContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Simd128ShiftOpKind) -> OpIndex {
        self.this_.reduce_simd128_shift_2::<OpIndex, OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShiftOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_shift_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128ShuffleContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        self.this_.reduce_simd128_shuffle_2::<OpIndex, array<u8, 16>>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShuffleOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_shuffle_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128SplatContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        self.this_.reduce_simd128_splat_2::<OpIndex>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128SplatOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_splat_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128TernaryContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        self.this_.reduce_simd128_ternary_2::<OpIndex>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TernaryOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_ternary_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128TestContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        self.this_.reduce_simd128_test_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TestOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_test_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd128UnaryContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        self.this_.reduce_simd128_unary_3::<OpIndex>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128UnaryOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd128_unary_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd256BinopContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Simd256BinopOpKind) -> OpIndex {
        self.this_.reduce_simd256_binop_3::<OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256BinopOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd256_binop_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd256ConstantContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: array<u8, 32>) -> OpIndex {
        self.this_.reduce_simd256_constant_3::<array<u8, 32>>(args)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ConstantOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd256_constant_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd256Extract128LaneContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: u8) -> OpIndex {
        self.this_.reduce_simd256_extract128_lane_3::<OpIndex>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256Extract128LaneOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd256_extract128_lane_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd256LoadTransformContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        self.this_.reduce_simd256_load_transform_op_index_2(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256LoadTransformOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd256_load_transform_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd256PermqContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: u8) -> OpIndex {
        self.this_.reduce_simd256_permq_op_index_2(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256PermqOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd256_permq_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd256ShiftContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Simd256ShiftOpKind) -> OpIndex {
        self.this_.reduce_simd256_shift_op_index_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShiftOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd256_shift_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd256ShufdContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: u8) -> OpIndex {
        self.this_.reduce_simd256_shufd_op_index_2(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufdOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd256_shufd_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd256ShufpsContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: u8) -> OpIndex {
        self.this_.reduce_simd256_shufps_op_index_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufpsOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd256_shufps_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd256SplatContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd256SplatOpKind) -> OpIndex {
        self.this_.reduce_simd256_splat_2(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256SplatOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd256_splat_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd256TernaryContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        self.this_.reduce_simd256_ternary_op_index_2(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256TernaryOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd256_ternary_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd256UnaryContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd256UnaryOpKind) -> OpIndex {
        self.this_.reduce_simd256_unary_op_index_2(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnaryOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd256_unary_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimd256UnpackContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Simd256UnpackOpKind) -> OpIndex {
        self.this_.reduce_simd256_unpack_op_index_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnpackOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd256_unpack_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceSimdPack128To256Continuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_simd_pack128_to256_op_index_2(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SimdPack128To256Op>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_simd_pack128_to256_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceStackPointerGreaterThanContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        self.this_.reduce_stack_pointer_greater_than_op_index_2(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackPointerGreaterThanOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_stack_pointer_greater_than_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceStackSlotContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        self.this_.reduce_stack_slot_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackSlotOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_stack_slot_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceStaticAssertContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Ptr<i8>) -> OpIndex {
        self.this_.reduce_static_assert_2::<OpIndex>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StaticAssertOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_static_assert_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceStoreContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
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
        self.this_
            .reduce_store_2(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<StoreOp>) -> OpIndex {
        self.this_.reduce_input_graph_store_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStoreDataViewElementContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        self.this_.reduce_store_data_view_element_op_index_3(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreDataViewElementOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_store_data_view_element_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceStoreMessageContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_store_message_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreMessageOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_store_message_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStoreTypedElementContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        self.this_.reduce_store_typed_element_op_index_3(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreTypedElementOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_store_typed_element_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStringAsWtf16Continuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex { self.this_.reduce_string_as_wtf16_2::<OpIndex>(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAsWtf16Op>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_string_as_wtf16_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceStringAtContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: StringAtOpKind) -> OpIndex {
        self.this_.reduce_string_at_2::<OpIndex, OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<StringAtOp>) -> OpIndex {
        self.this_.reduce_input_graph_string_at_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStringComparisonContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: StringComparisonOpKind) -> OpIndex {
        self.this_.reduce_string_comparison_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringComparisonOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_string_comparison_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStringConcatContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_string_concat_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringConcatOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_string_concat_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStringFromCodePointAtContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_string_from_code_point_at_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringFromCodePointAtOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_string_from_code_point_at_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStringIndexOfContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_string_index_of_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringIndexOfOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_string_index_of_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStringLengthContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex { self.this_.reduce_string_length_2::<OpIndex>(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLengthOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_string_length_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStringLocaleCompareIntlContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.this_.reduce_string_locale_compare_intl_op_index_3(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLocaleCompareIntlOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_string_locale_compare_intl_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStringOrOddballStrictEqualContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_string_or_oddball_strict_equal_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringOrOddballStrictEqualOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_string_or_oddball_strict_equal_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStringPrepareForGetCodeUnitContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex {
        self.this_.reduce_string_prepare_for_get_code_unit_op_index_3(args)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringPrepareForGetCodeUnitOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_string_prepare_for_get_code_unit_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceStringSliceContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_string_slice_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<StringSliceOp>) -> OpIndex {
        self.this_.reduce_input_graph_string_slice_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStringSubstringContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_string_substring_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSubstringOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_string_substring_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStringToCaseIntlContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.this_.reduce_string_to_case_intl_op_index_3(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringToCaseIntlOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_string_to_case_intl_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceStructAtomicRMWContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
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
        self.this_
            .reduce_struct_atomic_rmw_op_index_3(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructAtomicRMWOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_struct_atomic_rmw_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceStructGetContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: Ptr<StructType>,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional_2<u8>,
    ) -> OpIndex {
        self.this_.reduce_struct_get_2::<OpIndex, OptionalOpIndex>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructGetOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_struct_get_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceStructSetContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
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
        self.this_.reduce_struct_set_2::<OpIndex, OpIndex, OptionalOpIndex>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructSetOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_struct_set_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceSwitchContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        self.this_.reduce_switch_word32_3(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SwitchOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_switch_2::<AssemblerDeadCodeEliminationReducer, List1, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>(ig_index, operation)
    }
}

impl
    ReduceTaggedBitcastContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        self.this_.reduce_tagged_bitcast_2::<OpIndex>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TaggedBitcastOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_tagged_bitcast_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceTailCallContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Vector<OpIndex>, args_3: Ptr<TSCallDescriptor>) -> OpIndex {
        self.this_.reduce_tail_call_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TailCallOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_tail_call_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceToNumberOrNumericContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.this_.reduce_to_number_or_numeric_op_index_3(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ToNumberOrNumericOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_to_number_or_numeric_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceTransitionAndStoreArrayElementContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        self.this_.reduce_transition_and_store_array_element_op_index_3(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionAndStoreArrayElementOp>,
    ) -> OpIndex {
        self.this_
            .reduce_input_graph_transition_and_store_array_element_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceTransitionElementsKindContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ElementsTransition) -> OpIndex {
        self.this_.reduce_transition_elements_kind_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_transition_elements_kind_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceTransitionElementsKindOrCheckMapContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        self.this_.reduce_transition_elements_kind_or_check_map_op_index_3(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOrCheckMapOp>,
    ) -> OpIndex {
        self.this_
            .reduce_input_graph_transition_elements_kind_or_check_map_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceTrapIfContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OptionalOpIndex, args_3: bool, args_4: TrapId) -> OpIndex {
        self.this_.reduce_trap_if_2::<OpIndex, OptionalOpIndex>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TrapIfOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_trap_if_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceTruncateJSPrimitiveToUntaggedContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        self.this_.reduce_truncate_js_primitive_to_untagged_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        self.this_
            .reduce_input_graph_truncate_js_primitive_to_untagged_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        self.this_.reduce_truncate_js_primitive_to_word32_or_deopt_op_index_3(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToWord32OrDeoptOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_truncate_js_primitive_to_word32_or_deopt_dead_code_elimination_reducer(
            ig_index, operation,
        )
    }
}

impl ReduceTryChangeContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.this_.reduce_try_change_op_index_3(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TryChangeOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_try_change_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceTypedArrayLengthContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        self.this_.reduce_typed_array_length_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TypedArrayLengthOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_typed_array_length_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceUnreachableContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_unreachable_4() }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<UnreachableOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_unreachable_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceWasmAllocateArrayContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Ptr<ArrayType>) -> OpIndex {
        self.this_.reduce_wasm_allocate_array_op_index_3(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateArrayOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_wasm_allocate_array_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceWasmAllocateStructContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Ptr<StructType>, args_3: ModuleTypeIndex) -> OpIndex {
        self.this_.reduce_wasm_allocate_struct_2::<OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateStructOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_wasm_allocate_struct_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceWasmFXArgBufferContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_wasm_fx_arg_buffer_4() }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmFXArgBufferOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_wasm_fx_arg_buffer_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceWasmIncCoverageCounterContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: usize) -> OpIndex { self.this_.reduce_wasm_inc_coverage_counter_2(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmIncCoverageCounterOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_wasm_inc_coverage_counter_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceWasmRefFuncContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: u32) -> OpIndex {
        self.this_.reduce_wasm_ref_func_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmRefFuncOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_wasm_ref_func_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceWasmStackCheckContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: JSStackCheckOpKind) -> OpIndex { self.this_.reduce_wasm_stack_check_2(args) }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmStackCheckOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_wasm_stack_check_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceWasmTrapContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OptionalOpIndex, args_2: TrapId) -> OpIndex {
        self.this_.reduce_wasm_trap_2::<OptionalOpIndex>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTrapOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_wasm_trap_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceWasmTypeAnnotationContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ValueType) -> OpIndex {
        self.this_.reduce_wasm_type_annotation_2::<OpIndex>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeAnnotationOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_wasm_type_annotation_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceWasmTypeCastContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        self.this_.reduce_wasm_type_cast_2::<OpIndex, OptionalOpIndex, OptionalOpIndex>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCastOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_wasm_type_cast_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceWasmTypeCheckContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OptionalOpIndex, args_3: WasmTypeCheckConfig) -> OpIndex {
        self.this_.reduce_wasm_type_check_2::<OpIndex, OptionalOpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCheckOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_wasm_type_check_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceWeakCollectionGetContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_weak_collection_get_op_index_3(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WeakCollectionGetOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_weak_collection_get_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceWord32PairBinopContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        self.this_.reduce_word32_pair_binop_op_index_3(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word32PairBinopOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_word32_pair_binop_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceWord64Add3Continuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_word64_add3_2::<OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64Add3Op>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_word64_add3_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceWord64AddSub128BinopContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        self.this_.reduce_word64_add_sub128_binop_2::<OpIndex>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64AddSub128BinopOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_word64_add_sub128_binop_emit_projection_reducer(ig_index, operation)
    }
}

impl
    ReduceWord64MulWideContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Word64MulWideOpKind) -> OpIndex {
        self.this_.reduce_word64_mul_wide_2::<OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64MulWideOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_word64_mul_wide_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceWordBinopContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.this_.reduce_word_binop_4::<OpIndex>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<WordBinopOp>) -> OpIndex {
        self.this_.reduce_input_graph_word_binop_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl
    ReduceWordBinopDeoptOnOverflowContinuation_2<
        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        self.this_.reduce_word_binop_deopt_on_overflow_op_index_3(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopDeoptOnOverflowOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_word_binop_deopt_on_overflow_dead_code_elimination_reducer(ig_index, operation)
    }
}

impl ReduceWordUnaryContinuation_2<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: WordUnaryOpKind, args_3: WordRepresentation) -> OpIndex {
        self.this_.reduce_word_unary_2::<OpIndex>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordUnaryOp>,
    ) -> OpIndex {
        self.this_.reduce_input_graph_word_unary_emit_projection_reducer(ig_index, operation)
    }
}

impl ReduceAbortCSADcheckContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AbortCSADcheckOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_abort_csa_dcheck_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceAllocateContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AllocateOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_allocate_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceAnyConvertExternContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AnyConvertExternOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_any_convert_extern_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceArgumentsLengthContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArgumentsLengthOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_arguments_length_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceArrayAtomicRMWContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayAtomicRMWOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_array_atomic_rmw_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceArrayGetContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayGetOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_array_get_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceArrayLengthContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayLengthOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_array_length_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceArraySetContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArraySetOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_array_set_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceAssertNotNullContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssertNotNullOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_assert_not_null_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceAssumeMapContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssumeMapOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_assume_map_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceAtomicRMWContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicRMWOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_atomic_rmw_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceAtomicWord32PairContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicWord32PairOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_atomic_word32_pair_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceBigIntBinopContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntBinopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_bigint_binop_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceBigIntComparisonContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntComparisonOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_bigint_comparison_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceBigIntUnaryContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntUnaryOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_bigint_unary_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceBitcastWord32PairToFloat64Continuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BitcastWord32PairToFloat64Op>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_bitcast_word32_pair_to_float64_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceBranchContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BranchOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_branch_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceCallContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CallOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_call_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceCatchBlockBeginContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CatchBlockBeginOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_catch_block_begin_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceChangeContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_change_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceChangeOrDeoptContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOrDeoptOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_change_or_deopt_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceCheckEqualsInternalizedStringContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckEqualsInternalizedStringOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_check_equals_internalized_string_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceCheckHomomorphicContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckHomomorphicOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_check_homomorphic_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceCheckMaglevTypeContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMaglevTypeOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_check_maglev_type_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceCheckMapsContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMapsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_check_maps_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceCheckTurboshaftTypeOfContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckTurboshaftTypeOfOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_check_turboshaft_type_of_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceCheckedClosureContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckedClosureOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_checked_closure_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceCommentContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CommentOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_comment_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceCompareMapsContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CompareMapsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_compare_maps_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceConstantContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConstantOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_constant_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceConvertContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_convert_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceConvertJSPrimitiveToObjectContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToObjectOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_convert_js_primitive_to_object_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceConvertJSPrimitiveToUntaggedContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_convert_js_primitive_to_untagged_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl
    ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>
{
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_convert_js_primitive_to_untagged_or_deopt_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceConvertUntaggedToJSPrimitiveContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertUntaggedToJSPrimitiveOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_convert_untagged_to_js_primitive_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceConvertWordToSmiOrDeoptContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertWordToSmiOrDeoptOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_convert_word_to_smi_or_deopt_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceDeadContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeadOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_dead_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceDebugBreakContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugBreakOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_debug_break_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceDebugPrintContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugPrintOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_debug_print_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceDeoptimizeContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_deoptimize_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceDeoptimizeIfContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_deoptimize_if_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceDoubleArrayMinMaxContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DoubleArrayMinMaxOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_double_array_min_max_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceEnsureWritableFastElementsContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<EnsureWritableFastElementsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_ensure_writable_fast_elements_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceExternConvertAnyContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ExternConvertAnyOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_extern_convert_any_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceFastApiCallContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FastApiCallOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_fast_api_call_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceFindOrderedHashEntryContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FindOrderedHashEntryOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_find_ordered_hash_entry_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceFloat64SameValueContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Float64SameValueOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_float64_same_value_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceFloatBinopContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatBinopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_float_binop_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceFloatIsContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatIsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_float_is_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceFloatUnaryContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatUnaryOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_float_unary_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceFrameConstantContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameConstantOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_frame_constant_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceFrameStateContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameStateOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_frame_state_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceGenericBinopContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericBinopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_generic_binop_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceGenericUnopContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericUnopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_generic_unop_assembler(&*self.this_, ig_index, operation)
    }
}

impl
    ReduceGetContinuationPreservedEmbedderDataContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>
{
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_get_continuation_preserved_embedder_data_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceGlobalGetContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalGetOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_global_get_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceGlobalSetContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalSetOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_global_set_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceIsNullContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsNullOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_is_null_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceIsRootConstantContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsRootConstantOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_is_root_constant_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceJSStackCheckContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<JSStackCheckOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_js_stack_check_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_load_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadDataViewElementContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDataViewElementOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_load_data_view_element_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadDictionaryFieldContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDictionaryFieldOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_load_dictionary_field_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadExternalPointerContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadExternalPointerOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_load_external_pointer_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadFieldByIndexContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadFieldByIndexOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_load_field_by_index_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadMessageContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadMessageOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_load_message_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadRootRegisterContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadRootRegisterOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_load_root_register_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadStackArgumentContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackArgumentOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_load_stack_argument_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadStackPointerContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackPointerOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_load_stack_pointer_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadTrustedPointerContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTrustedPointerOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_load_trusted_pointer_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadTypedElementContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTypedElementOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_load_typed_element_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceMajorGCForCompilerTestingContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MajorGCForCompilerTestingOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_major_gc_for_compiler_testing_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceMakeTupleContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MakeTupleOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_make_tuple_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceMaybeGrowFastElementsContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MaybeGrowFastElementsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_maybe_grow_fast_elements_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceMemoryBarrierContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryBarrierOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_memory_barrier_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceMemoryCopyContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryCopyOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_memory_copy_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceMemoryFillContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryFillOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_memory_fill_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceNewArgumentsElementsContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArgumentsElementsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_new_arguments_elements_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceNewArrayContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArrayOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_new_array_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceNewConsStringContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewConsStringOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_new_cons_string_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceNullContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NullOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_null_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceObjectIsContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_object_is_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceObjectIsNumericValueContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsNumericValueOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_object_is_numeric_value_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceOsrValueContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OsrValueOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_osr_value_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceOverflowCheckedBinopContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedBinopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_overflow_checked_binop_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceOverflowCheckedUnaryContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedUnaryOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_overflow_checked_unary_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReducePauseContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PauseOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_pause_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReducePrepareForLoopContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PrepareForLoopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_prepare_for_loop_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceProcessWasmArgumentContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ProcessWasmArgumentOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_process_wasm_argument_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceRetainContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RetainOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_retain_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceReturnContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ReturnOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_return_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceRootConstantContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RootConstantOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_root_constant_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceRttCanonContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RttCanonOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_rtt_canon_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceRuntimeAbortContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RuntimeAbortOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_runtime_abort_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceSameValueContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SameValueOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_same_value_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceSelectContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SelectOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_select_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl
    ReduceSetContinuationPreservedEmbedderDataContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>
{
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_set_continuation_preserved_embedder_data_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceSetStackPointerContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetStackPointerOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_set_stack_pointer_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceShiftContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ShiftOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_shift_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceSimd128BinopContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128BinopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_binop_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128ConstantContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ConstantOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_constant_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128ExtractLaneContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ExtractLaneOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_extract_lane_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128LaneMemoryContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LaneMemoryOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_lane_memory_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128LoadPairDeinterleaveContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadPairDeinterleaveOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_load_pair_deinterleave_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128LoadTransformContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadTransformOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_load_transform_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128MoveLaneContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128MoveLaneOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_move_lane_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128ReduceContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReduceOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_reduce_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128ReplaceLaneContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReplaceLaneOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_replace_lane_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128ShiftContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShiftOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_shift_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128ShuffleContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShuffleOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_shuffle_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128SplatContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128SplatOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_splat_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128TernaryContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TernaryOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_ternary_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128TestContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TestOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_test_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128UnaryContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128UnaryOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd128_unary_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd256BinopContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256BinopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd256_binop_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd256ConstantContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ConstantOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd256_constant_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd256Extract128LaneContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256Extract128LaneOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd256_extract128_lane_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd256LoadTransformContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256LoadTransformOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd256_load_transform_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd256PermqContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256PermqOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd256_permq_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd256ShiftContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShiftOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd256_shift_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd256ShufdContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufdOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd256_shufd_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd256ShufpsContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufpsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd256_shufps_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd256SplatContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256SplatOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd256_splat_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd256TernaryContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256TernaryOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd256_ternary_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd256UnaryContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnaryOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd256_unary_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd256UnpackContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnpackOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd256_unpack_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimdPack128To256Continuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SimdPack128To256Op>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_simd_pack128_to256_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceStackPointerGreaterThanContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackPointerGreaterThanOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_stack_pointer_greater_than_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceStackSlotContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackSlotOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_stack_slot_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceStaticAssertContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StaticAssertOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_static_assert_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceStoreContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_store_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStoreDataViewElementContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreDataViewElementOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_store_data_view_element_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceStoreMessageContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreMessageOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_store_message_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStoreTypedElementContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreTypedElementOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_store_typed_element_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringAsWtf16Continuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAsWtf16Op>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_string_as_wtf16_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringAtContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAtOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_string_at_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringComparisonContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringComparisonOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_string_comparison_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringConcatContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringConcatOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_string_concat_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringFromCodePointAtContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringFromCodePointAtOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_string_from_code_point_at_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringIndexOfContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringIndexOfOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_string_index_of_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringLengthContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLengthOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_string_length_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringLocaleCompareIntlContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLocaleCompareIntlOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_string_locale_compare_intl_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringOrOddballStrictEqualContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringOrOddballStrictEqualOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_string_or_oddball_strict_equal_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringPrepareForGetCodeUnitContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringPrepareForGetCodeUnitOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_string_prepare_for_get_code_unit_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringSliceContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSliceOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_string_slice_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringSubstringContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSubstringOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_string_substring_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringToCaseIntlContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringToCaseIntlOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_string_to_case_intl_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStructAtomicRMWContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructAtomicRMWOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_struct_atomic_rmw_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceStructGetContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructGetOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_struct_get_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceStructSetContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructSetOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_struct_set_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceTaggedBitcastContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TaggedBitcastOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_tagged_bitcast_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceTailCallContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TailCallOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_tail_call_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceToNumberOrNumericContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ToNumberOrNumericOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_to_number_or_numeric_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceTransitionAndStoreArrayElementContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionAndStoreArrayElementOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_transition_and_store_array_element_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceTransitionElementsKindContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_transition_elements_kind_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceTransitionElementsKindOrCheckMapContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOrCheckMapOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_transition_elements_kind_or_check_map_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceTrapIfContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TrapIfOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_trap_if_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceTruncateJSPrimitiveToUntaggedContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_truncate_js_primitive_to_untagged_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>
{
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToWord32OrDeoptOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_truncate_js_primitive_to_word32_or_deopt_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceTryChangeContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TryChangeOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_try_change_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceTypedArrayLengthContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TypedArrayLengthOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_typed_array_length_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceUnreachableContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<UnreachableOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_unreachable_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWasmAllocateArrayContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateArrayOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_wasm_allocate_array_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWasmAllocateStructContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateStructOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_wasm_allocate_struct_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWasmFXArgBufferContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmFXArgBufferOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_wasm_fx_arg_buffer_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWasmIncCoverageCounterContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmIncCoverageCounterOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_wasm_inc_coverage_counter_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWasmRefFuncContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmRefFuncOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_wasm_ref_func_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWasmStackCheckContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmStackCheckOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_wasm_stack_check_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWasmTrapContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTrapOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_wasm_trap_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceWasmTypeAnnotationContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeAnnotationOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_wasm_type_annotation_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWasmTypeCastContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCastOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_wasm_type_cast_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWasmTypeCheckContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCheckOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_wasm_type_check_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWeakCollectionGetContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WeakCollectionGetOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_weak_collection_get_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceWord32PairBinopContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word32PairBinopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_word32_pair_binop_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWord64Add3Continuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64Add3Op>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_word64_add3_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWord64AddSub128BinopContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64AddSub128BinopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_word64_add_sub128_binop_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWord64MulWideContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64MulWideOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_word64_mul_wide_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceWordBinopContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_word_binop_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceWordBinopDeoptOnOverflowContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopDeoptOnOverflowOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_word_binop_deopt_on_overflow_dead_code_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceWordUnaryContinuation_2<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordUnaryOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerDeadCodeEliminationReducer, List1>>::reduce_input_graph_word_unary_assembler(
            &*self.this_,
            ig_index,
            operation,
        )
    }
}

impl ReduceComparisonContinuation_2<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ComparisonOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerInstructionSelectionNormalizationReducerGraphVisitor, List1>>::reduce_input_graph_comparison_assembler(&*self.this_, ig_index, operation)
    }
}

impl ReduceSimd128BinopContinuation_2<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_instruction_selection_normalization_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128BinopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerInstructionSelectionNormalizationReducerGraphVisitor, List1>>::reduce_input_graph_simd128_binop_instruction_selection_normalization_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceWordBinopContinuation_2<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_instruction_selection_normalization_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerInstructionSelectionNormalizationReducerGraphVisitor, List1>>::reduce_input_graph_word_binop_instruction_selection_normalization_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceAssumeMapContinuation_2<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_late_load_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssumeMapOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerLateLoadEliminationReducer, List1>>::reduce_input_graph_assume_map_late_load_elimination_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceAtomicWord32PairContinuation_2<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_load_store_simplification_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicWord32PairOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerLoadStoreSimplificationReducer, List1>>::reduce_input_graph_atomic_word32_pair_load_store_simplification_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadContinuation_2<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_load_store_simplification_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerLoadStoreSimplificationReducer, List1>>::reduce_input_graph_load_load_store_simplification_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStoreContinuation_2<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_load_store_simplification_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerLoadStoreSimplificationReducer, List1>>::reduce_input_graph_store_load_store_simplification_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceArgumentsLengthContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArgumentsLengthOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_arguments_length_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceAssumeMapContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_heap_object(self, args: V<HeapObject>, args_2: ZoneCompactSet<MapRef>) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_assume_map_heap_object_2(
            &*self.this_,
            args,
            args_2,
        )
    }
}

impl ReduceBigIntBinopContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntBinopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_bigint_binop_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceBigIntComparisonContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntComparisonOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_bigint_comparison_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceBigIntUnaryContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntUnaryOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_bigint_unary_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceCallContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CallOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_call_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceChangeOrDeoptContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOrDeoptOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_change_or_deopt_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceCheckEqualsInternalizedStringContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckEqualsInternalizedStringOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_check_equals_internalized_string_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceCheckHomomorphicContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckHomomorphicOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_check_homomorphic_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceCheckMapsContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMapsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_check_maps_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceCheckedClosureContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckedClosureOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_checked_closure_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceCompareMapsContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CompareMapsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_compare_maps_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceConvertContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_convert_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceConvertJSPrimitiveToObjectContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToObjectOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_convert_js_primitive_to_object_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceConvertJSPrimitiveToUntaggedContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_convert_js_primitive_to_untagged_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_convert_js_primitive_to_untagged_or_deopt_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceConvertUntaggedToJSPrimitiveContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertUntaggedToJSPrimitiveOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_convert_untagged_to_js_primitive_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceConvertWordToSmiOrDeoptContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertWordToSmiOrDeoptOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_convert_word_to_smi_or_deopt_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceDeoptimizeIfContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_deoptimize_if_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceDoubleArrayMinMaxContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DoubleArrayMinMaxOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_double_array_min_max_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceEnsureWritableFastElementsContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<EnsureWritableFastElementsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_ensure_writable_fast_elements_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceFindOrderedHashEntryContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FindOrderedHashEntryOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_find_ordered_hash_entry_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceFloat64SameValueContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Float64SameValueOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_float64_same_value_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceFloatIsContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatIsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_float_is_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceFloatUnaryContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatUnaryOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_float_unary_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceGetContinuationPreservedEmbedderDataContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_get_continuation_preserved_embedder_data_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadDictionaryFieldContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDictionaryFieldOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_load_dictionary_field_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadFieldByIndexContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadFieldByIndexOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_load_field_by_index_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadMessageContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadMessageOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_load_message_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadStackArgumentContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackArgumentOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_load_stack_argument_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceLoadTypedElementContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTypedElementOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_load_typed_element_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceMaybeGrowFastElementsContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MaybeGrowFastElementsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_maybe_grow_fast_elements_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceNewArgumentsElementsContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArgumentsElementsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_new_arguments_elements_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceNewArrayContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArrayOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_new_array_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceNewConsStringContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewConsStringOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_new_cons_string_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceObjectIsContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_object_is_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceObjectIsNumericValueContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsNumericValueOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_object_is_numeric_value_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReducePrepareForLoopContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PrepareForLoopOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_prepare_for_loop_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceRuntimeAbortContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RuntimeAbortOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_runtime_abort_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceSameValueContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SameValueOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_same_value_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceSetContinuationPreservedEmbedderDataContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_set_continuation_preserved_embedder_data_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStoreMessageContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreMessageOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_store_message_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStoreTypedElementContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreTypedElementOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_store_typed_element_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringAtContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAtOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_string_at_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringComparisonContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringComparisonOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_string_comparison_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringConcatContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringConcatOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_string_concat_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringFromCodePointAtContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringFromCodePointAtOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_string_from_code_point_at_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringIndexOfContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringIndexOfOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_string_index_of_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringLengthContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLengthOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_string_length_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringLocaleCompareIntlContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLocaleCompareIntlOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_string_locale_compare_intl_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringOrOddballStrictEqualContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringOrOddballStrictEqualOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_string_or_oddball_strict_equal_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringSliceContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSliceOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_string_slice_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringSubstringContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSubstringOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_string_substring_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceStringToCaseIntlContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringToCaseIntlOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_string_to_case_intl_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceTransitionAndStoreArrayElementContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionAndStoreArrayElementOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_transition_and_store_array_element_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceTransitionElementsKindContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_transition_elements_kind_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceTransitionElementsKindOrCheckMapContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOrCheckMapOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_transition_elements_kind_or_check_map_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceTruncateJSPrimitiveToUntaggedContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_truncate_js_primitive_to_untagged_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToWord32OrDeoptOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_truncate_js_primitive_to_word32_or_deopt_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceTypedArrayLengthContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TypedArrayLengthOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_typed_array_length_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceWeakCollectionGetContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WeakCollectionGetOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_weak_collection_get_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceWordBinopDeoptOnOverflowContinuation_2<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopDeoptOnOverflowOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineLoweringReducer, List1>>::reduce_input_graph_word_binop_deopt_on_overflow_machine_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceBranchContinuation_2<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_optimization_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BranchOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineOptimizationReducer, List1>>::reduce_input_graph_branch_machine_optimization_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceDeoptimizeIfContinuation_2<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_optimization_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineOptimizationReducer, List1>>::reduce_input_graph_deoptimize_if_machine_optimization_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceSelectContinuation_2<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_machine_optimization_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SelectOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerMachineOptimizationReducer, List1>>::reduce_input_graph_select_machine_optimization_reducer(&*self.this_, ig_index, operation)
    }
}

impl ReduceSelectContinuation_2<AssemblerOpInterfaceSelectLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_select_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SelectOp>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerSelectLoweringReducer, List1>>::reduce_input_graph_select_select_lowering_reducer(&*self.this_, ig_index, operation)
    }
}

impl
    ReduceSimd128LoadTransformContinuation_2<
        AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    >
{
    #[inline]
    pub unsafe fn reduce_word64(
        self,
        args: V<Word64>,
        args_2: V<Word64>,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        GraphEmitter::<
            StackBottom<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, List1>,
        >::reduce_simd128_load_transform_word64(&*self.this_, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceSimd128TernaryContinuation_2<
        AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    >
{
    #[inline]
    pub unsafe fn reduce_simd128(
        self,
        args: V<Simd128>,
        args_2: V<Simd128>,
        args_3: V<Simd128>,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        GraphEmitter::<
            StackBottom<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, List1>,
        >::reduce_simd128_ternary_simd128_2(&*self.this_, args, args_2, args_3, args_4)
    }
}

impl
    ReduceWord64MulWideContinuation_2<
        AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    >
{
    #[inline]
    pub unsafe fn reduce_word64(self, args: V<Word64>, args_2: V<Word64>, args_3: Word64MulWideOpKind) -> OpIndex {
        GraphEmitter::<
            StackBottom<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, List1>,
        >::reduce_word64_mul_wide_word64(&*self.this_, args, args_2, args_3)
    }
}

impl ReduceAssertNotNullContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_object(
        self,
        args: V<Object>,
        args_2: OptionalV<EagerFrameState>,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_assert_not_null_object_2(
            &*self.this_,
            args,
            args_2,
            args_3,
            args_4,
        )
    }
}

impl ReduceBigIntComparisonContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_bigint(self, args: V<BigInt>, args_2: V<BigInt>, args_3: BigIntComparisonOpKind) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_bigint_comparison_bigint_2(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }
}

impl ReduceConvertJSPrimitiveToUntaggedContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_js_primitive(
        self,
        args: V<JSPrimitive>,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_convert_js_primitive_to_untagged_js_primitive_2(&*self.this_, args, args_2, args_3)
    }
}

impl ReduceFindOrderedHashEntryContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_object(self, args: V<Object>, args_2: OpIndex, args_3: FindOrderedHashEntryOpKind) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_find_ordered_hash_entry_object_2(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }
}

impl ReduceGlobalSetContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_wasm_trusted_instance_data(
        self,
        args: V<WasmTrustedInstanceData>,
        args_2: V<Any>,
        args_3: Ptr<WasmGlobal>,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_global_set_wasm_trusted_instance_data_2(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }
}

impl ReduceIsNullContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_object(self, args: V<Object>, args_2: ValueType) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_is_null_object_2(
            &*self.this_,
            args,
            args_2,
        )
    }
}

impl ReduceJSStackCheckContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_context(
        self,
        args: V<Context>,
        args_2: OptionalV<LazyFrameState>,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_js_stack_check_context_2(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }
}

impl ReduceSimd128ExtractLaneContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_simd128(self, args: V<Simd128>, args_2: Simd128ExtractLaneOpKind, args_3: u8) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_simd128_extract_lane_simd128_2(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }
}

impl ReduceSimd256BinopContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_simd256(self, args: V<Simd256>, args_2: V<Simd256>, args_3: Simd256BinopOpKind) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_simd256_binop_simd256(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }
}

impl ReduceSimd256ConstantContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_str(self, args: Ptr<u8>) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_simd256_constant_2::<Ptr<u8>>(
            &*self.this_,
            args,
        )
    }
}

impl ReduceStringAsWtf16Continuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_string(self, args: V<String>) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_string_as_wtf16_string(
            &*self.this_,
            args,
        )
    }
}

impl ReduceStringAtContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_string(self, args: V<String>, args_2: V<Word64>, args_3: StringAtOpKind) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_string_at_string_2(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }
}

impl ReduceStringLengthContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_string(self, args: V<String>) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_string_length_string_2(
            &*self.this_,
            args,
        )
    }
}

impl ReduceWasmAllocateStructContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_map(self, args: V<Map>, args_2: Ptr<StructType>, args_3: ModuleTypeIndex) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_wasm_allocate_struct_map(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }
}

impl ReduceWasmTypeCastContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_object(
        self,
        args: V<Object>,
        args_2: OptionalV<Map>,
        args_3: OptionalV<EagerFrameState>,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_wasm_type_cast_object_2(
            &*self.this_,
            args,
            args_2,
            args_3,
            args_4,
        )
    }
}

impl ReduceWasmTypeCheckContinuation_2<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn reduce_object(self, args: V<Object>, args_2: OptionalV<Map>, args_3: WasmTypeCheckConfig) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerVariableReducer, List1_3>>::reduce_wasm_type_check_object(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }
}

impl ReduceAbortCSADcheckContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex { self.this_.reduce_abort_csa_dcheck_op_index(args) }
}

impl ReduceAllocateContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: AllocationType, args_3: AllocationAlignment) -> OpIndex {
        self.this_.reduce_allocate_op_index(args, args_2, args_3)
    }
}

impl ReduceAnyConvertExternContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: SharedFlag, args_3: bool) -> OpIndex {
        self.this_.reduce_any_convert_extern_op_index(args, args_2, args_3)
    }
}

impl ReduceArgumentsLengthContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        self.this_.reduce_arguments_length(args, args_2)
    }
}

impl ReduceArrayAtomicRMWContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex {
        self.this_.reduce_array_atomic_rmw(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl ReduceArrayGetContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ptr<ArrayType>,
        args_4: bool,
        args_5: optional_2<u8>,
        args_6: SharedFlag,
    ) -> OpIndex {
        self.this_.reduce_array_get_op_index(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceArrayLengthContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex {
        self.this_.reduce_array_length_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceArraySetContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: SharedFlag,
        args_6: optional_2<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOpKind,
    ) -> OpIndex {
        self.this_.reduce_array_set_op_index(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl ReduceAssertNotNullContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OptionalOpIndex, args_3: ValueType, args_4: TrapId) -> OpIndex {
        self.this_.reduce_assert_not_null_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceAssumeMapContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ZoneCompactSet<MapRef>) -> OpIndex {
        self.this_.reduce_assume_map_op_index(args, args_2)
    }
}

impl ReduceAtomicRMWContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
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
        self.this_.reduce_atomic_rmw_op_index(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl ReduceAtomicWord32PairContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        self.this_.reduce_atomic_word32_pair_op_index(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl ReduceBigIntBinopContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: BigIntBinopOpKind) -> OpIndex {
        self.this_.reduce_bigint_binop_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceBigIntComparisonContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: BigIntComparisonOpKind) -> OpIndex {
        self.this_.reduce_bigint_comparison_op_index(args, args_2, args_3)
    }
}

impl ReduceBigIntUnaryContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        self.this_.reduce_bigint_unary_op_index(args, args_2)
    }
}

impl ReduceBitcastWord32PairToFloat64Continuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_bitcast_word32_pair_to_float64_op_index(args, args_2)
    }
}

impl ReduceBranchContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: V<Word32>, args_2: Ptr<Block>, args_3: Ptr<Block>, args_4: BranchHint) -> OpIndex {
        self.this_.reduce_branch_word32(args, args_2, args_3, args_4)
    }
}

impl ReduceCallContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> OpIndex {
        self.this_.reduce_call(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceChangeContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        self.this_.reduce_change_op_index(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceChangeOrDeoptContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        self.this_.reduce_change_or_deopt_op_index(args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceCheckEqualsInternalizedStringContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_check_equals_internalized_string_op_index(args, args_2, args_3)
    }
}

impl ReduceCheckHomomorphicContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        self.this_.reduce_check_homomorphic_op_index(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ReduceCheckMaglevTypeContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: NodeType) -> OpIndex {
        self.this_.reduce_check_maglev_type_op_index(args, args_2)
    }
}

impl ReduceCheckMapsContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        self.this_.reduce_check_maps_op_index(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceCheckTurboshaftTypeOfContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: RegisterRepresentation, args_3: Type, args_4: bool) -> OpIndex {
        self.this_.reduce_check_turboshaft_type_of(args, args_2, args_3, args_4)
    }
}

impl ReduceCheckedClosureContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Handle_2<FeedbackCell>) -> OpIndex {
        self.this_.reduce_checked_closure_op_index(args, args_2, args_3)
    }
}

impl ReduceCommentContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: Ptr<i8>) -> OpIndex { self.this_.reduce_comment(args) }
}

impl ReduceCompareMapsContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OptionalOpIndex, args_3: ZoneCompactSet<MapRef>) -> OpIndex {
        self.this_.reduce_compare_maps_op_index(args, args_2, args_3)
    }
}

impl ReduceComparisonContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        self.this_.reduce_comparison_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceConstantContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: ConstantOpKind, args_2: ConstantOpStorage) -> OpIndex {
        self.this_.reduce_constant_constant_op_storage(args, args_2)
    }
}

impl ReduceConvertContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ConvertOpKind, args_3: ConvertOpKind) -> OpIndex {
        self.this_.reduce_convert_op_index(args, args_2, args_3)
    }
}

impl ReduceConvertJSPrimitiveToObjectContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        self.this_.reduce_convert_js_primitive_to_object_op_index(args, args_2, args_3, args_4)
    }
}

impl
    ReduceConvertJSPrimitiveToUntaggedContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        self.this_.reduce_convert_js_primitive_to_untagged_op_index(args, args_2, args_3)
    }
}

impl
    ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2<
        ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        self.this_
            .reduce_convert_js_primitive_to_untagged_or_deopt_op_index(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl
    ReduceConvertUntaggedToJSPrimitiveContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        self.this_.reduce_convert_untagged_to_js_primitive_op_index(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceConvertWordToSmiOrDeoptContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        self.this_.reduce_convert_word_to_smi_or_deopt_op_index(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceDeadContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_dead() }
}

impl ReduceDebugBreakContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_debug_break() }
}

impl ReduceDebugPrintContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OptionalOpIndex, args_3: RegisterRepresentation) -> OpIndex {
        self.this_.reduce_debug_print(args, args_2, args_3)
    }
}

impl ReduceDeoptimizeContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Ptr<DeoptimizeParameters>) -> OpIndex {
        self.this_.reduce_deoptimize_op_index(args, args_2)
    }
}

impl ReduceDeoptimizeIfContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: Ptr<DeoptimizeParameters>,
    ) -> OpIndex {
        self.this_.reduce_deoptimize_if_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceDoubleArrayMinMaxContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: DoubleArrayMinMaxOpKind) -> OpIndex {
        self.this_.reduce_double_array_min_max_op_index(args, args_2)
    }
}

impl ReduceEnsureWritableFastElementsContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_ensure_writable_fast_elements_op_index(args, args_2)
    }
}

impl ReduceExternConvertAnyContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: bool) -> OpIndex {
        self.this_.reduce_extern_convert_any_op_index(args, args_2)
    }
}

impl ReduceFastApiCallContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: Ptr<FastApiCallParameters>,
        args_6: Vector<RegisterRepresentation>,
    ) -> OpIndex {
        self.this_.reduce_fast_api_call_op_index(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceFindOrderedHashEntryContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: FindOrderedHashEntryOpKind) -> OpIndex {
        self.this_.reduce_find_ordered_hash_entry_op_index(args, args_2, args_3)
    }
}

impl ReduceFloat64SameValueContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_float64_same_value_op_index(args, args_2)
    }
}

impl ReduceFloatBinopContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        self.this_.reduce_float_binop_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceFloatIsContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex {
        self.this_.reduce_float_is_op_index(args, args_2, args_3)
    }
}

impl ReduceFloatUnaryContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: FloatUnaryOpKind, args_3: FloatRepresentation) -> OpIndex {
        self.this_.reduce_float_unary_op_index(args, args_2, args_3)
    }
}

impl ReduceFrameConstantContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: FrameConstantOpKind) -> OpIndex { self.this_.reduce_frame_constant(args) }
}

impl ReduceFrameStateContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: Vector<OpIndex>, args_2: bool, args_3: Ptr<FrameStateData>) -> OpIndex {
        self.this_.reduce_frame_state(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.this_.reduce_frame_state_2(args, args_2, args_3)
    }
}

impl ReduceGenericBinopContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.this_.reduce_generic_binop_op_index(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceGenericUnopContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.this_.reduce_generic_unop_op_index(args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceGetContinuationPreservedEmbedderDataContinuation_2<
        ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
    >
{
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_get_continuation_preserved_embedder_data() }
}

impl ReduceGlobalGetContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Ptr<WasmGlobal>) -> OpIndex {
        self.this_.reduce_global_get_op_index(args, args_2)
    }
}

impl ReduceGlobalSetContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Ptr<WasmGlobal>) -> OpIndex {
        self.this_.reduce_global_set_op_index(args, args_2, args_3)
    }
}

impl ReduceGotoContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: Ptr<Block>, args_2: bool) -> OpIndex { self.this_.reduce_goto(args, args_2) }
}

impl ReduceIsNullContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ValueType) -> OpIndex {
        self.this_.reduce_is_null_op_index(args, args_2)
    }
}

impl ReduceIsRootConstantContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: RootIndex) -> OpIndex {
        self.this_.reduce_is_root_constant(args, args_2)
    }
}

impl ReduceJSStackCheckContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OptionalOpIndex, args_3: JSStackCheckOpKind) -> OpIndex {
        self.this_.reduce_js_stack_check_op_index(args, args_2, args_3)
    }
}

impl ReduceLoadContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        self.this_.reduce_load(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ReduceLoadDataViewElementContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        self.this_.reduce_load_data_view_element_op_index(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceLoadDictionaryFieldContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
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
        self.this_
            .reduce_load_dictionary_field_op_index(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl ReduceLoadExternalPointerContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: CppHeapPointerTagRange) -> OpIndex {
        self.this_.reduce_load_external_pointer_op_index(args, args_2)
    }
}

impl ReduceLoadFieldByIndexContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_load_field_by_index_op_index(args, args_2)
    }
}

impl ReduceLoadMessageContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex { self.this_.reduce_load_message_op_index(args) }
}

impl ReduceLoadRootRegisterContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_load_root_register() }
}

impl ReduceLoadStackArgumentContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_load_stack_argument_op_index(args, args_2)
    }
}

impl ReduceLoadStackPointerContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_load_stack_pointer() }
}

impl ReduceLoadTrustedPointerContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        self.this_.reduce_load_trusted_pointer_op_index(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceLoadTypedElementContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        self.this_.reduce_load_typed_element_op_index(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceMajorGCForCompilerTestingContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_major_gc_for_compiler_testing() }
}

impl ReduceMaybeGrowFastElementsContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        self.this_.reduce_maybe_grow_fast_elements_op_index(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ReduceMemoryBarrierContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: AtomicMemoryOrder) -> OpIndex { self.this_.reduce_memory_barrier(args) }
}

impl ReduceMemoryCopyContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_memory_copy(args, args_2, args_3)
    }
}

impl ReduceMemoryFillContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_memory_fill(args, args_2, args_3)
    }
}

impl ReduceNewArgumentsElementsContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: CreateArgumentsType, args_3: i32) -> OpIndex {
        self.this_.reduce_new_arguments_elements_op_index(args, args_2, args_3)
    }
}

impl ReduceNewArrayContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: NewArrayOpKind, args_3: AllocationType) -> OpIndex {
        self.this_.reduce_new_array_op_index(args, args_2, args_3)
    }
}

impl ReduceNewConsStringContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_new_cons_string_op_index(args, args_2, args_3)
    }
}

impl ReduceNullContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: ValueType) -> OpIndex { self.this_.reduce_null(args) }
}

impl ReduceObjectIsContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ObjectIsOpKind, args_3: ObjectIsOpInputAssumptions) -> OpIndex {
        self.this_.reduce_object_is_op_index(args, args_2, args_3)
    }
}

impl ReduceObjectIsNumericValueContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex {
        self.this_.reduce_object_is_numeric_value_op_index(args, args_2, args_3)
    }
}

impl ReduceOsrValueContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: i32) -> OpIndex { self.this_.reduce_osr_value(args) }
}

impl ReduceOverflowCheckedBinopContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.this_.reduce_overflow_checked_binop_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceOverflowCheckedUnaryContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        self.this_.reduce_overflow_checked_unary_op_index(args, args_2, args_3)
    }
}

impl ReduceParameterContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: i32, args_2: RegisterRepresentation, args_3: Ptr<i8>) -> OpIndex {
        self.this_.reduce_parameter(args, args_2, args_3)
    }
}

impl ReducePauseContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_pause() }
}

impl ReducePendingLoopPhiContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        self.this_.reduce_pending_loop_phi(args, args_2)
    }
}

impl ReducePhiContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: Vector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        self.this_.reduce_phi(args, args_2)
    }
}

impl ReducePrepareForLoopContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        self.this_.reduce_prepare_for_loop_op_index(args, args_2)
    }
}

impl ReduceProcessWasmArgumentContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_process_wasm_argument_op_index(args, args_2)
    }
}

impl ReduceProjectionContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        self.this_.reduce_projection_any(args, args_2, args_3)
    }
}

impl ReduceRetainContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex { self.this_.reduce_retain_op_index(args) }
}

impl ReduceReturnContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        self.this_.reduce_return_op_index(args, args_2)
    }
}

impl ReduceRootConstantContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: RootIndex) -> OpIndex { self.this_.reduce_root_constant(args) }
}

impl ReduceRuntimeAbortContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: AbortReason) -> OpIndex { self.this_.reduce_runtime_abort(args) }
}

impl ReduceSameValueContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: SameValueOpMode) -> OpIndex {
        self.this_.reduce_same_value_op_index(args, args_2, args_3)
    }
}

impl ReduceSelectContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        self.this_.reduce_select_op_index(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl
    ReduceSetContinuationPreservedEmbedderDataContinuation_2<
        ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
    >
{
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex {
        self.this_.reduce_set_continuation_preserved_embedder_data_op_index(args)
    }
}

impl ReduceSetStackPointerContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex { self.this_.reduce_set_stack_pointer_op_index(args) }
}

impl ReduceShiftContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.this_.reduce_shift_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceSimd128BinopContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Simd128BinopOpKind) -> OpIndex {
        self.this_.reduce_simd128_binop_op_index(args, args_2, args_3)
    }
}

impl ReduceSimd128ConstantContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: array<u8, 16>) -> OpIndex { self.this_.reduce_simd128_constant_u8(args) }
}

impl ReduceSimd128ExtractLaneContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd128ExtractLaneOpKind, args_3: u8) -> OpIndex {
        self.this_.reduce_simd128_extract_lane_op_index(args, args_2, args_3)
    }
}

impl ReduceSimd128LaneMemoryContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128LaneMemoryOpMode,
        args_5: LoadOpKind,
        args_6: LaneKind,
        args_7: u8,
        args_8: i32,
    ) -> OpIndex {
        self.this_.reduce_simd128_lane_memory(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl ReduceSimd128LoadPairDeinterleaveContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        self.this_.reduce_simd128_load_pair_deinterleave(args, args_2, args_3, args_4)
    }
}

impl ReduceSimd128LoadTransformContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        self.this_.reduce_simd128_load_transform(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceSimd128MoveLaneContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        self.this_.reduce_simd128_move_lane(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceSimd128ReduceContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd128ReduceOpKind) -> OpIndex {
        self.this_.reduce_simd128_reduce(args, args_2)
    }
}

impl ReduceSimd128ReplaceLaneContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        self.this_.reduce_simd128_replace_lane_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceSimd128ShiftContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Simd128ShiftOpKind) -> OpIndex {
        self.this_.reduce_simd128_shift_op_index(args, args_2, args_3)
    }
}

impl ReduceSimd128ShuffleContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        self.this_.reduce_simd128_shuffle(args, args_2, args_3, args_4)
    }
}

impl ReduceSimd128SplatContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        self.this_.reduce_simd128_splat_op_index(args, args_2)
    }
}

impl ReduceSimd128TernaryContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        self.this_.reduce_simd128_ternary_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceSimd128TestContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        self.this_.reduce_simd128_test_op_index(args, args_2)
    }
}

impl ReduceSimd128UnaryContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        self.this_.reduce_simd128_unary_op_index(args, args_2)
    }
}

impl ReduceSimd256BinopContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Simd256BinopOpKind) -> OpIndex {
        self.this_.reduce_simd256_binop(args, args_2, args_3)
    }
}

impl ReduceSimd256ConstantContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: array<u8, 32>) -> OpIndex { self.this_.reduce_simd256_constant(args) }
}

impl ReduceSimd256Extract128LaneContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: u8) -> OpIndex {
        self.this_.reduce_simd256_extract128_lane_op_index(args, args_2)
    }
}

impl ReduceSimd256LoadTransformContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        self.this_.reduce_simd256_load_transform(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceSimd256PermqContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: u8) -> OpIndex { self.this_.reduce_simd256_permq(args, args_2) }
}

impl ReduceSimd256ShiftContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Simd256ShiftOpKind) -> OpIndex {
        self.this_.reduce_simd256_shift(args, args_2, args_3)
    }
}

impl ReduceSimd256ShufdContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: u8) -> OpIndex { self.this_.reduce_simd256_shufd(args, args_2) }
}

impl ReduceSimd256ShufpsContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: u8) -> OpIndex {
        self.this_.reduce_simd256_shufps(args, args_2, args_3)
    }
}

impl ReduceSimd256SplatContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd256SplatOpKind) -> OpIndex {
        self.this_.reduce_simd256_splat(args, args_2)
    }
}

impl ReduceSimd256TernaryContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        self.this_.reduce_simd256_ternary(args, args_2, args_3, args_4)
    }
}

impl ReduceSimd256UnaryContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Simd256UnaryOpKind) -> OpIndex {
        self.this_.reduce_simd256_unary(args, args_2)
    }
}

impl ReduceSimd256UnpackContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Simd256UnpackOpKind) -> OpIndex {
        self.this_.reduce_simd256_unpack(args, args_2, args_3)
    }
}

impl ReduceSimdPack128To256Continuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_simd_pack128_to256(args, args_2)
    }
}

impl ReduceStackPointerGreaterThanContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        self.this_.reduce_stack_pointer_greater_than_op_index(args, args_2)
    }
}

impl ReduceStackSlotContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        self.this_.reduce_stack_slot(args, args_2, args_3)
    }
}

impl ReduceStaticAssertContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Ptr<i8>) -> OpIndex {
        self.this_.reduce_static_assert_op_index(args, args_2)
    }
}

impl ReduceStoreContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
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
        self.this_.reduce_store(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }
}

impl ReduceStoreDataViewElementContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        self.this_.reduce_store_data_view_element_op_index(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceStoreMessageContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_store_message_op_index(args, args_2)
    }
}

impl ReduceStoreTypedElementContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        self.this_.reduce_store_typed_element_op_index(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceStringAsWtf16Continuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex { self.this_.reduce_string_as_wtf16(args) }
}

impl ReduceStringAtContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: StringAtOpKind) -> OpIndex {
        self.this_.reduce_string_at_op_index(args, args_2, args_3)
    }
}

impl ReduceStringComparisonContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: StringComparisonOpKind) -> OpIndex {
        self.this_.reduce_string_comparison_op_index(args, args_2, args_3)
    }
}

impl ReduceStringConcatContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_string_concat_op_index(args, args_2, args_3)
    }
}

impl ReduceStringFromCodePointAtContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_string_from_code_point_at_op_index(args, args_2)
    }
}

impl ReduceStringIndexOfContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_string_index_of_op_index(args, args_2, args_3)
    }
}

impl ReduceStringLengthContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex { self.this_.reduce_string_length_op_index(args) }
}

impl ReduceStringLocaleCompareIntlContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.this_.reduce_string_locale_compare_intl_op_index(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ReduceStringOrOddballStrictEqualContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_string_or_oddball_strict_equal_op_index(args, args_2)
    }
}

impl ReduceStringPrepareForGetCodeUnitContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex) -> OpIndex { self.this_.reduce_string_prepare_for_get_code_unit(args) }
}

impl ReduceStringSliceContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_string_slice_op_index(args, args_2, args_3)
    }
}

impl ReduceStringSubstringContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_string_substring_op_index(args, args_2, args_3)
    }
}

impl ReduceStringToCaseIntlContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.this_.reduce_string_to_case_intl_op_index(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceStructAtomicRMWContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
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
        self.this_.reduce_struct_atomic_rmw(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl ReduceStructGetContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: Ptr<StructType>,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional_2<u8>,
    ) -> OpIndex {
        self.this_.reduce_struct_get_op_index(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl ReduceStructSetContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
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
        self.this_
            .reduce_struct_set_op_index(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }
}

impl ReduceSwitchContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        self.this_.reduce_switch_word32(args, args_2, args_3, args_4)
    }
}

impl ReduceTaggedBitcastContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        self.this_.reduce_tagged_bitcast_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceTailCallContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Vector<OpIndex>, args_3: Ptr<TSCallDescriptor>) -> OpIndex {
        self.this_.reduce_tail_call_op_index(args, args_2, args_3)
    }
}

impl ReduceToNumberOrNumericContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.this_.reduce_to_number_or_numeric_op_index(args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceTransitionAndStoreArrayElementContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        self.this_.reduce_transition_and_store_array_element_op_index(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceTransitionElementsKindContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ElementsTransition) -> OpIndex {
        self.this_.reduce_transition_elements_kind_op_index(args, args_2)
    }
}

impl
    ReduceTransitionElementsKindOrCheckMapContinuation_2<
        ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        self.this_.reduce_transition_elements_kind_or_check_map_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceTrapIfContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OptionalOpIndex, args_3: bool, args_4: TrapId) -> OpIndex {
        self.this_.reduce_trap_if_op_index(args, args_2, args_3, args_4)
    }
}

impl
    ReduceTruncateJSPrimitiveToUntaggedContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        self.this_.reduce_truncate_js_primitive_to_untagged_op_index(args, args_2, args_3)
    }
}

impl
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2<
        ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
    >
{
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        self.this_.reduce_truncate_js_primitive_to_word32_or_deopt_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceTryChangeContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.this_.reduce_try_change_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceTypedArrayLengthContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        self.this_.reduce_typed_array_length_op_index(args, args_2)
    }
}

impl ReduceUnreachableContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_unreachable() }
}

impl ReduceWasmAllocateArrayContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Ptr<ArrayType>) -> OpIndex {
        self.this_.reduce_wasm_allocate_array(args, args_2, args_3)
    }
}

impl ReduceWasmAllocateStructContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: Ptr<StructType>, args_3: ModuleTypeIndex) -> OpIndex {
        self.this_.reduce_wasm_allocate_struct(args, args_2, args_3)
    }
}

impl ReduceWasmFXArgBufferContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex { self.this_.reduce_wasm_fx_arg_buffer() }
}

impl ReduceWasmIncCoverageCounterContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: usize) -> OpIndex { self.this_.reduce_wasm_inc_coverage_counter(args) }
}

impl ReduceWasmRefFuncContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: u32) -> OpIndex {
        self.this_.reduce_wasm_ref_func_op_index(args, args_2)
    }
}

impl ReduceWasmStackCheckContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: JSStackCheckOpKind) -> OpIndex { self.this_.reduce_wasm_stack_check(args) }
}

impl ReduceWasmTrapContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OptionalOpIndex, args_2: TrapId) -> OpIndex {
        self.this_.reduce_wasm_trap_optional_op_index(args, args_2)
    }
}

impl ReduceWasmTypeAnnotationContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: ValueType) -> OpIndex {
        self.this_.reduce_wasm_type_annotation_op_index(args, args_2)
    }
}

impl ReduceWasmTypeCastContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        self.this_.reduce_wasm_type_cast_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceWasmTypeCheckContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OptionalOpIndex, args_3: WasmTypeCheckConfig) -> OpIndex {
        self.this_.reduce_wasm_type_check(args, args_2, args_3)
    }
}

impl ReduceWeakCollectionGetContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.this_.reduce_weak_collection_get_op_index(args, args_2)
    }
}

impl ReduceWord32PairBinopContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        self.this_.reduce_word32_pair_binop_op_index(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceWord64Add3Continuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.this_.reduce_word64_add3_op_index(args, args_2, args_3)
    }
}

impl ReduceWord64AddSub128BinopContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        self.this_.reduce_word64_add_sub128_binop_op_index(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceWord64MulWideContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: OpIndex, args_3: Word64MulWideOpKind) -> OpIndex {
        self.this_.reduce_word64_mul_wide(args, args_2, args_3)
    }
}

impl ReduceWordBinopContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.this_.reduce_word_binop_op_index(args, args_2, args_3, args_4)
    }
}

impl ReduceWordBinopDeoptOnOverflowContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        self.this_.reduce_word_binop_deopt_on_overflow_op_index(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ReduceWordUnaryContinuation_2<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: WordUnaryOpKind, args_3: WordRepresentation) -> OpIndex {
        self.this_.reduce_word_unary_op_index(args, args_2, args_3)
    }
}

impl UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce_operation_with_arg_abort_csa_dcheck(&self, args: OpIndex) -> OpIndex {
        ReduceAbortCSADcheckContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_allocate_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        ReduceAllocateContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_any_convert_extern_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: SharedFlag,
        args_3: bool,
    ) -> OpIndex {
        ReduceAnyConvertExternContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_arguments_length_dead_code_elimination_reducer(
        &self,
        args: ArgumentsLengthOpKind,
        args_2: i32,
    ) -> OpIndex {
        ReduceArgumentsLengthContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_atomic_rmw_dead_code_elimination_reducer(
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
        ReduceArrayAtomicRMWContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_get_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ptr<ArrayType>,
        args_4: bool,
        args_5: optional_2<u8>,
        args_6: SharedFlag,
    ) -> OpIndex {
        ReduceArrayGetContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_length_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex {
        ReduceArrayLengthContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_set_dead_code_elimination_reducer(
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
        ReduceArraySetContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_assert_not_null_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        ReduceAssertNotNullContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_assume_map_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        ReduceAssumeMapContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_rmw_dead_code_elimination_reducer(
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
        ReduceAtomicRMWContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_word32_pair_dead_code_elimination_reducer(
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
        ReduceAtomicWord32PairContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_binop_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        ReduceBigIntBinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_comparison_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        ReduceBigIntComparisonContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_unary_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: BigIntUnaryOpKind,
    ) -> OpIndex {
        ReduceBigIntUnaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_bitcast_word32_pair_to_float64(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        ReduceBitcastWord32PairToFloat64Continuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_branch_dead_code_elimination_reducer(
        &self,
        args: V<Word32>,
        args_2: Ptr<Block>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        ReduceBranchContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_call_assembler(
        &self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> OpIndex {
        ReduceCallContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_catch_block_begin_dead_code_elimination_reducer(&self) -> V<Object> {
        ReduceCatchBlockBeginContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce()
    }

    #[inline]
    pub unsafe fn reduce_operation_change_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        ReduceChangeContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_change_or_deopt_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        ReduceChangeOrDeoptContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_check_equals_internalized_string(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        ReduceCheckEqualsInternalizedStringContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_homomorphic_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        ReduceCheckHomomorphicContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maglev_type_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: NodeType,
    ) -> OpIndex {
        ReduceCheckMaglevTypeContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maps_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        ReduceCheckMapsContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_turboshaft_type_of_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        ReduceCheckTurboshaftTypeOfContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_checked_closure_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle_2<FeedbackCell>,
    ) -> OpIndex {
        ReduceCheckedClosureContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_comment_dead_code_elimination_reducer(&self, args: Ptr<i8>) -> OpIndex {
        ReduceCommentContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_compare_maps_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        ReduceCompareMapsContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_comparison_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        ReduceComparisonContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_constant_dead_code_elimination_reducer(
        &self,
        args: ConstantOpKind,
        args_2: ConstantOpStorage,
    ) -> OpIndex {
        ReduceConstantContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        ReduceConvertContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_object_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        ReduceConvertJSPrimitiveToObjectContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        ReduceConvertJSPrimitiveToUntaggedContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged_or_deopt_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        ReduceConvertUntaggedToJSPrimitiveContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_word_to_smi_or_deopt_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        ReduceConvertWordToSmiOrDeoptContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_dead_dead_code_elimination_reducer(&self) -> OpIndex {
        ReduceDeadContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce()
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_break_dead_code_elimination_reducer(&self) -> OpIndex {
        ReduceDebugBreakContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce()
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_print_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        ReduceDebugPrintContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Ptr<DeoptimizeParameters>,
    ) -> OpIndex {
        ReduceDeoptimizeContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize_if_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: Ptr<DeoptimizeParameters>,
    ) -> OpIndex {
        ReduceDeoptimizeIfContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_double_array_min_max_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        ReduceDoubleArrayMinMaxContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_ensure_writable_fast_elements_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        ReduceEnsureWritableFastElementsContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_extern_convert_any_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: bool,
    ) -> OpIndex {
        ReduceExternConvertAnyContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_fast_api_call_dead_code_elimination_reducer(
        &self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: Ptr<FastApiCallParameters>,
        args_6: Vector<RegisterRepresentation>,
    ) -> OpIndex {
        ReduceFastApiCallContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_find_ordered_hash_entry_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        ReduceFindOrderedHashEntryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_float64_same_value_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        ReduceFloat64SameValueContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_float_binop_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        ReduceFloatBinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_float_is_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        ReduceFloatIsContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_float_unary_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        ReduceFloatUnaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_constant_dead_code_elimination_reducer(
        &self,
        args: FrameConstantOpKind,
    ) -> OpIndex {
        ReduceFrameConstantContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_state_dead_code_elimination_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        ReduceFrameStateContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_state_dead_code_elimination_reducer_2(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        ReduceFrameStateContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_binop_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        ReduceGenericBinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_unop_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        ReduceGenericUnopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_get_continuation_preserved_embedder_data_dead_code_elimination_reducer(
        &self,
    ) -> OpIndex {
        ReduceGetContinuationPreservedEmbedderDataContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce()
    }

    #[inline]
    pub unsafe fn reduce_operation_global_get_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Ptr<WasmGlobal>,
    ) -> OpIndex {
        ReduceGlobalGetContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_global_set_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ptr<WasmGlobal>,
    ) -> OpIndex {
        ReduceGlobalSetContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_goto_dead_code_elimination_reducer(
        &self,
        args: Ptr<Block>,
        args_2: bool,
    ) -> OpIndex {
        ReduceGotoContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_is_null_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex {
        ReduceIsNullContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_is_root_constant_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: RootIndex,
    ) -> OpIndex {
        ReduceIsRootConstantContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_js_stack_check_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        ReduceJSStackCheckContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        ReduceLoadContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_data_view_element_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        ReduceLoadDataViewElementContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_dictionary_field_dead_code_elimination_reducer(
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
        ReduceLoadDictionaryFieldContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: CppHeapPointerTagRange,
    ) -> OpIndex {
        ReduceLoadExternalPointerContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_load_field_by_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        ReduceLoadFieldByIndexContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_load_message_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
    ) -> OpIndex {
        ReduceLoadMessageContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_root_register_dead_code_elimination_reducer(&self) -> OpIndex {
        ReduceLoadRootRegisterContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce()
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_load_stack_argument_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        ReduceLoadStackArgumentContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_pointer_dead_code_elimination_reducer(&self) -> OpIndex {
        ReduceLoadStackPointerContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce()
    }

    #[inline]
    pub unsafe fn reduce_operation_load_trusted_pointer_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        ReduceLoadTrustedPointerContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_typed_element_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        ReduceLoadTypedElementContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing_dead_code_elimination_reducer(&self) -> OpIndex {
        ReduceMajorGCForCompilerTestingContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce()
    }

    #[inline]
    pub unsafe fn reduce_operation_maybe_grow_fast_elements_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        ReduceMaybeGrowFastElementsContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_barrier_dead_code_elimination_reducer(
        &self,
        args: AtomicMemoryOrder,
    ) -> OpIndex {
        ReduceMemoryBarrierContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_memory_copy_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        ReduceMemoryCopyContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_memory_fill_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        ReduceMemoryFillContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_new_arguments_elements_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        ReduceNewArgumentsElementsContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_new_array_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        ReduceNewArrayContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_new_cons_string_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        ReduceNewConsStringContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_null_dead_code_elimination_reducer(&self, args: ValueType) -> OpIndex {
        ReduceNullContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        ReduceObjectIsContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is_numeric_value_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        ReduceObjectIsNumericValueContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_osr_value_dead_code_elimination_reducer(&self, args: i32) -> OpIndex {
        ReduceOsrValueContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_binop_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ReduceOverflowCheckedBinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_unary_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        ReduceOverflowCheckedUnaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_parameter_dead_code_elimination_reducer(
        &self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: Ptr<i8>,
    ) -> OpIndex {
        ReduceParameterContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_pause_dead_code_elimination_reducer(&self) -> OpIndex {
        ReducePauseContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce()
    }

    #[inline]
    pub unsafe fn reduce_operation_pending_loop_phi_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        ReducePendingLoopPhiContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_phi_dead_code_elimination_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        ReducePhiContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_prepare_for_loop_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: FeedbackSource,
    ) -> OpIndex {
        ReducePrepareForLoopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_process_wasm_argument_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        ReduceProcessWasmArgumentContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_projection_dead_code_elimination_reducer(
        &self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        ReduceProjectionContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_retain_dead_code_elimination_reducer(&self, args: OpIndex) -> OpIndex {
        ReduceRetainContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_return_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
    ) -> OpIndex {
        ReduceReturnContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_root_constant_dead_code_elimination_reducer(&self, args: RootIndex) -> OpIndex {
        ReduceRootConstantContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_runtime_abort_dead_code_elimination_reducer(&self, args: AbortReason) -> OpIndex {
        ReduceRuntimeAbortContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_same_value_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        ReduceSameValueContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_select_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        ReduceSelectContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_set_continuation_preserved_embedder_data_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
    ) -> OpIndex {
        ReduceSetContinuationPreservedEmbedderDataContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_set_stack_pointer_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
    ) -> OpIndex {
        ReduceSetStackPointerContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_shift(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ReduceShiftContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_binop_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        ReduceSimd128BinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_constant_dead_code_elimination_reducer(
        &self,
        args: array<u8, 16>,
    ) -> OpIndex {
        ReduceSimd128ConstantContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_extract_lane_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        ReduceSimd128ExtractLaneContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_lane_memory_dead_code_elimination_reducer(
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
        ReduceSimd128LaneMemoryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_pair_deinterleave_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        ReduceSimd128LoadPairDeinterleaveContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_transform_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_move_lane_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        ReduceSimd128MoveLaneContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_reduce_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Simd128ReduceOpKind,
    ) -> OpIndex {
        ReduceSimd128ReduceContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_replace_lane_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        ReduceSimd128ReplaceLaneContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shift_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        ReduceSimd128ShiftContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shuffle_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        ReduceSimd128ShuffleContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_splat_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Simd128SplatOpKind,
    ) -> OpIndex {
        ReduceSimd128SplatContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_ternary_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        ReduceSimd128TernaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_test_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Simd128TestOpKind,
    ) -> OpIndex {
        ReduceSimd128TestContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_unary_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Simd128UnaryOpKind,
    ) -> OpIndex {
        ReduceSimd128UnaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_binop_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex {
        ReduceSimd256BinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_constant_dead_code_elimination_reducer(
        &self,
        args: array<u8, 32>,
    ) -> OpIndex {
        ReduceSimd256ConstantContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_extract128_lane_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex {
        ReduceSimd256Extract128LaneContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_load_transform_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_permq_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex {
        ReduceSimd256PermqContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shift_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOpKind,
    ) -> OpIndex {
        ReduceSimd256ShiftContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shufd_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex {
        ReduceSimd256ShufdContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shufps_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: u8,
    ) -> OpIndex {
        ReduceSimd256ShufpsContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_splat_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Simd256SplatOpKind,
    ) -> OpIndex {
        ReduceSimd256SplatContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_ternary_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        ReduceSimd256TernaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_unary_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Simd256UnaryOpKind,
    ) -> OpIndex {
        ReduceSimd256UnaryContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_unpack_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex {
        ReduceSimd256UnpackContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_simd_pack128_to256(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceSimdPack128To256Continuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_pointer_greater_than_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: StackCheckKind,
    ) -> OpIndex {
        ReduceStackPointerGreaterThanContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_slot_dead_code_elimination_reducer(
        &self,
        args: i32,
        args_2: i32,
        args_3: bool,
    ) -> OpIndex {
        ReduceStackSlotContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_static_assert_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Ptr<i8>,
    ) -> OpIndex {
        ReduceStaticAssertContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_store_dead_code_elimination_reducer(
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
        ReduceStoreContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }

    #[inline]
    pub unsafe fn reduce_operation_store_data_view_element_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        ReduceStoreDataViewElementContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_store_message_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        ReduceStoreMessageContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_store_typed_element_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        ReduceStoreTypedElementContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_string_as_wtf16_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
    ) -> OpIndex {
        ReduceStringAsWtf16Continuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_at_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        ReduceStringAtContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_comparison_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        ReduceStringComparisonContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_string_concat_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        ReduceStringConcatContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_string_from_code_point_at_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        ReduceStringFromCodePointAtContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_string_index_of_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        ReduceStringIndexOfContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_string_length_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
    ) -> OpIndex {
        ReduceStringLengthContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_locale_compare_intl_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        ReduceStringLocaleCompareIntlContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_string_or_oddball_strict_equal_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        ReduceStringOrOddballStrictEqualContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg_string_prepare_for_get_code_unit_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
    ) -> OpIndex {
        ReduceStringPrepareForGetCodeUnitContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_string_slice_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        ReduceStringSliceContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_string_substring_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        ReduceStringSubstringContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_to_case_intl_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        ReduceStringToCaseIntlContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_atomic_rmw_dead_code_elimination_reducer(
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
        ReduceStructAtomicRMWContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_get_dead_code_elimination_reducer(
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
        ReduceStructGetContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_set_dead_code_elimination_reducer(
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
        ReduceStructSetContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }

    #[inline]
    pub unsafe fn reduce_operation_switch_dead_code_elimination_reducer(
        &self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        ReduceSwitchContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        ReduceTaggedBitcastContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_tail_call_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: Ptr<TSCallDescriptor>,
    ) -> OpIndex {
        ReduceTailCallContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_to_number_or_numeric_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        ReduceToNumberOrNumericContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_and_store_array_element_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        ReduceTransitionAndStoreArrayElementContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        ReduceTransitionElementsKindContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind_or_check_map_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        ReduceTransitionElementsKindOrCheckMapContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_trap_if_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        ReduceTrapIfContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_untagged_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        ReduceTruncateJSPrimitiveToUntaggedContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_word32_or_deopt_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_try_change_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ReduceTryChangeContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_typed_array_length_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ElementsKind,
    ) -> OpIndex {
        ReduceTypedArrayLengthContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_unreachable_dead_code_elimination_reducer(&self) -> OpIndex {
        ReduceUnreachableContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce()
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_allocate_array_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ptr<ArrayType>,
    ) -> OpIndex {
        ReduceWasmAllocateArrayContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_allocate_struct_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Ptr<StructType>,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        ReduceWasmAllocateStructContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_fx_arg_buffer_dead_code_elimination_reducer(&self) -> OpIndex {
        ReduceWasmFXArgBufferContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce()
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_inc_coverage_counter_dead_code_elimination_reducer(
        &self,
        args: usize,
    ) -> OpIndex {
        ReduceWasmIncCoverageCounterContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_ref_func_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: u32,
    ) -> OpIndex {
        ReduceWasmRefFuncContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_stack_check_dead_code_elimination_reducer(
        &self,
        args: JSStackCheckOpKind,
    ) -> OpIndex {
        ReduceWasmStackCheckContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_trap_dead_code_elimination_reducer(
        &self,
        args: OptionalOpIndex,
        args_2: TrapId,
    ) -> OpIndex {
        ReduceWasmTrapContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_annotation_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex {
        ReduceWasmTypeAnnotationContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_cast_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        ReduceWasmTypeCastContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_check_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        ReduceWasmTypeCheckContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args_weak_collection_get_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        ReduceWeakCollectionGetContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_word32_pair_binop_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        ReduceWord32PairBinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args_word64_add3_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        ReduceWord64Add3Continuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add_sub128_binop_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_mul_wide_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        ReduceWord64MulWideContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ReduceWordBinopContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop_deopt_on_overflow_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        ReduceWordBinopDeoptOnOverflowContinuation_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::new(self.p().cast())
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_word_unary_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        ReduceWordUnaryContinuation_2::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::new(self.p().cast()).reduce(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_abort_csa_dcheck_op_index_dead_code_elimination_reducer(&self, args: OpIndex) -> OpIndex {
        self.reduce_operation_with_arg_abort_csa_dcheck(args)
    }

    #[inline]
    pub unsafe fn reduce_allocate_op_index_3(
        &self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        self.reduce_operation_allocate_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_any_convert_extern_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: SharedFlag,
        args_3: bool,
    ) -> OpIndex {
        self.reduce_operation_any_convert_extern_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_arguments_length_dead_code_elimination_reducer(
        &self,
        args: ArgumentsLengthOpKind,
        args_2: i32,
    ) -> OpIndex {
        self.reduce_operation_arguments_length_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_array_atomic_rmw_op_index_dead_code_elimination_reducer(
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
        self.reduce_operation_array_atomic_rmw_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_array_get_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ptr<ArrayType>,
        args_4: bool,
        args_5: optional_2<u8>,
        args_6: SharedFlag,
    ) -> OpIndex {
        self.reduce_operation_array_get_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_array_length_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex {
        self.reduce_operation_array_length_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_array_set_op_index_dead_code_elimination_reducer(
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
        self.reduce_operation_array_set_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_assert_not_null_op_index_3(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        self.reduce_operation_assert_not_null_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_assume_map_op_index_3(&self, args: OpIndex, args_2: ZoneCompactSet<MapRef>) -> OpIndex {
        self.reduce_operation_assume_map_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_atomic_rmw_op_index_dead_code_elimination_reducer(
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
        self.reduce_operation_atomic_rmw_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }

    #[inline]
    pub unsafe fn reduce_atomic_word32_pair_op_index_3(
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
        self.reduce_operation_atomic_word32_pair_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_bigint_binop_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        self.reduce_operation_bigint_binop_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_bigint_comparison_op_index_3(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        self.reduce_operation_bigint_comparison_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_bigint_unary_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: BigIntUnaryOpKind,
    ) -> OpIndex {
        self.reduce_operation_bigint_unary_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_bitcast_word32_pair_to_float64_op_index_3(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        self.reduce_operation_with_2_args_bitcast_word32_pair_to_float64(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_branch_word32_3(
        &self,
        args: V<Word32>,
        args_2: Ptr<Block>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        self.reduce_operation_branch_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_call_dead_code_elimination_reducer(
        &self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> OpIndex {
        self.reduce_operation_call_assembler(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin_3(&self) -> V<Object> {
        self.reduce_operation_catch_block_begin_dead_code_elimination_reducer()
    }

    #[inline]
    pub unsafe fn reduce_change_op_index(
        &self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        self.reduce_operation_change_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        self.reduce_operation_change_or_deopt_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_check_equals_internalized_string_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_3_args_check_equals_internalized_string(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_check_homomorphic_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        self.reduce_operation_check_homomorphic_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_check_maglev_type_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: NodeType,
    ) -> OpIndex {
        self.reduce_operation_check_maglev_type_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_check_maps_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        self.reduce_operation_check_maps_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_check_turboshaft_type_of_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        self.reduce_operation_check_turboshaft_type_of_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_checked_closure_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle_2<FeedbackCell>,
    ) -> OpIndex {
        self.reduce_operation_checked_closure_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_comment_dead_code_elimination_reducer(&self, args: Ptr<i8>) -> OpIndex {
        self.reduce_operation_comment_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_compare_maps_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        self.reduce_operation_compare_maps_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_comparison_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        self.reduce_operation_comparison_op_index(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_constant_constant_op_storage(
        &self,
        args: ConstantOpKind,
        args_2: ConstantOpStorage,
    ) -> OpIndex {
        self.reduce_operation_constant_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_convert_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        self.reduce_operation_convert_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_object_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        self.reduce_operation_convert_js_primitive_to_object_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_op_index_3(
        &self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        self.reduce_operation_convert_js_primitive_to_untagged_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_or_deopt_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        self.reduce_operation_convert_js_primitive_to_untagged_or_deopt_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_convert_untagged_to_js_primitive_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        self.reduce_operation_convert_untagged_to_js_primitive_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_convert_word_to_smi_or_deopt_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        self.reduce_operation_convert_word_to_smi_or_deopt_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_dead_dead_code_elimination_reducer(&self) -> OpIndex {
        self.reduce_operation_dead_dead_code_elimination_reducer()
    }

    #[inline]
    pub unsafe fn reduce_debug_break_dead_code_elimination_reducer(&self) -> OpIndex {
        self.reduce_operation_debug_break_dead_code_elimination_reducer()
    }

    #[inline]
    pub unsafe fn reduce_debug_print_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        self.reduce_operation_debug_print_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_op_index_4(&self, args: OpIndex, args_2: Ptr<DeoptimizeParameters>) -> OpIndex {
        self.reduce_operation_deoptimize_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if_op_index_3(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: Ptr<DeoptimizeParameters>,
    ) -> OpIndex {
        self.reduce_operation_deoptimize_if_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_double_array_min_max_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        self.reduce_operation_double_array_min_max_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_ensure_writable_fast_elements_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_2_args_ensure_writable_fast_elements_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_extern_convert_any_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: bool,
    ) -> OpIndex {
        self.reduce_operation_extern_convert_any_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_fast_api_call_op_index_dead_code_elimination_reducer(
        &self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: Ptr<FastApiCallParameters>,
        args_6: Vector<RegisterRepresentation>,
    ) -> OpIndex {
        self.reduce_operation_fast_api_call_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_find_ordered_hash_entry_op_index_3(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        self.reduce_operation_find_ordered_hash_entry_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_float64_same_value_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_2_args_float64_same_value_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_float_binop_op_index_2(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        self.reduce_operation_float_binop_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_float_is_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        self.reduce_operation_float_is_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_float_unary_op_index_3(
        &self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        self.reduce_operation_float_unary_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_frame_constant_dead_code_elimination_reducer(&self, args: FrameConstantOpKind) -> OpIndex {
        self.reduce_operation_frame_constant_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_graph_visitor_dead_code_elimination_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.reduce_operation_frame_state_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_graph_visitor_dead_code_elimination_reducer_2(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.reduce_operation_frame_state_dead_code_elimination_reducer_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_generic_binop_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.reduce_operation_generic_binop_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_generic_unop_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.reduce_operation_generic_unop_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_get_continuation_preserved_embedder_data_dead_code_elimination_reducer(&self) -> OpIndex {
        self.reduce_operation_get_continuation_preserved_embedder_data_dead_code_elimination_reducer()
    }

    #[inline]
    pub unsafe fn reduce_global_get_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Ptr<WasmGlobal>,
    ) -> OpIndex {
        self.reduce_operation_global_get_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_global_set_op_index_3(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ptr<WasmGlobal>,
    ) -> OpIndex {
        self.reduce_operation_global_set_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_goto_dead_code_elimination_reducer(&self, args: Ptr<Block>, args_2: bool) -> OpIndex {
        self.reduce_operation_goto_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_abort_csa_dcheck_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AbortCSADcheckOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_allocate_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AllocateOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_allocate_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_any_convert_extern_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AnyConvertExternOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_any_convert_extern_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_arguments_length_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArgumentsLengthOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_arguments_length_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_atomic_rmw_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayAtomicRMWOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_array_atomic_rmw_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_get_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayGetOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_array_get_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_length_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayLengthOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_array_length_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_set_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArraySetOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_array_set_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_assert_not_null_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssertNotNullOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_assert_not_null_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_assume_map_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssumeMapOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_assume_map_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_atomic_rmw_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicRMWOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_atomic_rmw_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_atomic_word32_pair_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicWord32PairOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_atomic_word32_pair_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_binop_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntBinopOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_bigint_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_comparison_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntComparisonOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_bigint_comparison_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_unary_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntUnaryOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_bigint_unary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bitcast_word32_pair_to_float64_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BitcastWord32PairToFloat64Op>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_bitcast_word32_pair_to_float64_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_call_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<CallOp>) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_call_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_catch_block_begin_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CatchBlockBeginOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_catch_block_begin_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_change_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_or_deopt_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOrDeoptOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_change_or_deopt_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_equals_internalized_string_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckEqualsInternalizedStringOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_check_equals_internalized_string_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_exception_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckExceptionOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_check_exception_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_homomorphic_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckHomomorphicOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_check_homomorphic_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_maglev_type_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMaglevTypeOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_check_maglev_type_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_maps_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMapsOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_check_maps_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_turboshaft_type_of_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckTurboshaftTypeOfOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_check_turboshaft_type_of_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_checked_closure_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckedClosureOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_checked_closure_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_comment_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CommentOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_comment_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_compare_maps_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CompareMapsOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_compare_maps_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_comparison_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ComparisonOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_comparison_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_constant_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConstantOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_constant_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_convert_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_object_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToObjectOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_convert_js_primitive_to_object_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_convert_js_primitive_to_untagged_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_or_deopt_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_convert_js_primitive_to_untagged_or_deopt_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_untagged_to_js_primitive_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertUntaggedToJSPrimitiveOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_convert_untagged_to_js_primitive_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_word_to_smi_or_deopt_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertWordToSmiOrDeoptOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_convert_word_to_smi_or_deopt_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeadOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_dead_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_debug_break_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugBreakOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_debug_break_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_debug_print_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugPrintOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_debug_print_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_deoptimize_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_deoptimize_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_deoptimize_if_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_deoptimize_if_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_didnt_throw_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DidntThrowOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_didnt_throw_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_double_array_min_max_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DoubleArrayMinMaxOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_double_array_min_max_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_ensure_writable_fast_elements_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<EnsureWritableFastElementsOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_ensure_writable_fast_elements_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_extern_convert_any_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ExternConvertAnyOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_extern_convert_any_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_fast_api_call_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FastApiCallOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_fast_api_call_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_find_ordered_hash_entry_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FindOrderedHashEntryOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_find_ordered_hash_entry_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float64_same_value_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Float64SameValueOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_float64_same_value_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_binop_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatBinopOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_float_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_is_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatIsOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_float_is_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_unary_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatUnaryOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_float_unary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_constant_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameConstantOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_frame_constant_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_state_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameStateOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_frame_state_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_generic_binop_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericBinopOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_generic_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_generic_unop_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericUnopOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_generic_unop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_get_continuation_preserved_embedder_data_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_get_continuation_preserved_embedder_data_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_global_get_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalGetOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_global_get_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_global_set_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalSetOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_global_set_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_is_null_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsNullOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_is_null_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_is_root_constant_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsRootConstantOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_is_root_constant_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_js_stack_check_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<JSStackCheckOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_js_stack_check_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<LoadOp>) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_load_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_data_view_element_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDataViewElementOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_load_data_view_element_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_dictionary_field_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDictionaryFieldOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_load_dictionary_field_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_external_pointer_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadExternalPointerOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_load_external_pointer_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_field_by_index_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadFieldByIndexOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_load_field_by_index_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_message_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadMessageOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_load_message_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_root_register_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadRootRegisterOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_load_root_register_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_stack_argument_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackArgumentOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_load_stack_argument_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_stack_pointer_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackPointerOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_load_stack_pointer_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_trusted_pointer_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTrustedPointerOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_load_trusted_pointer_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_typed_element_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTypedElementOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_load_typed_element_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_major_gc_for_compiler_testing_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MajorGCForCompilerTestingOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_major_gc_for_compiler_testing_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_make_tuple_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MakeTupleOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_make_tuple_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_maybe_grow_fast_elements_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MaybeGrowFastElementsOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_maybe_grow_fast_elements_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_barrier_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryBarrierOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_memory_barrier_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_copy_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryCopyOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_memory_copy_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_fill_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryFillOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_memory_fill_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_arguments_elements_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArgumentsElementsOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_new_arguments_elements_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_array_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArrayOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_new_array_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_cons_string_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewConsStringOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_new_cons_string_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_null_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NullOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_null_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_object_is_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_numeric_value_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsNumericValueOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_object_is_numeric_value_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_osr_value_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OsrValueOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_osr_value_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_overflow_checked_binop_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedBinopOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_overflow_checked_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_overflow_checked_unary_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedUnaryOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_overflow_checked_unary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_parameter_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ParameterOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_parameter_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_pause_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PauseOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_pause_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_pending_loop_phi_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PendingLoopPhiOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_pending_loop_phi_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_phi_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PhiOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_phi_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_prepare_for_loop_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PrepareForLoopOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_prepare_for_loop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_process_wasm_argument_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ProcessWasmArgumentOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_process_wasm_argument_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_projection_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ProjectionOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_projection_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_retain_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RetainOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_retain_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_return_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ReturnOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_return_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_root_constant_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RootConstantOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_root_constant_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_rtt_canon_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RttCanonOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_rtt_canon_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_runtime_abort_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RuntimeAbortOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_runtime_abort_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_same_value_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SameValueOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_same_value_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SelectOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_select_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_set_continuation_preserved_embedder_data_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_set_continuation_preserved_embedder_data_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_set_stack_pointer_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetStackPointerOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_set_stack_pointer_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_shift_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ShiftOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_shift_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_binop_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128BinopOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_constant_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ConstantOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_constant_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_extract_lane_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ExtractLaneOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_extract_lane_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_lane_memory_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LaneMemoryOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_lane_memory_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_pair_deinterleave_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadPairDeinterleaveOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_load_pair_deinterleave_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_transform_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadTransformOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_load_transform_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_move_lane_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128MoveLaneOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_move_lane_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_reduce_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReduceOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_reduce_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_replace_lane_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReplaceLaneOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_replace_lane_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shift_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShiftOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_shift_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shuffle_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShuffleOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_shuffle_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_splat_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128SplatOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_splat_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_ternary_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TernaryOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_ternary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_test_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TestOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_test_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_unary_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128UnaryOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd128_unary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_binop_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256BinopOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd256_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_constant_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ConstantOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd256_constant_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_extract128_lane_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256Extract128LaneOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd256_extract128_lane_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_load_transform_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256LoadTransformOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd256_load_transform_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_permq_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256PermqOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd256_permq_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shift_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShiftOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd256_shift_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shufd_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufdOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd256_shufd_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shufps_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufpsOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd256_shufps_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_splat_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256SplatOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd256_splat_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_ternary_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256TernaryOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd256_ternary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_unary_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnaryOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd256_unary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_unpack_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnpackOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd256_unpack_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd_pack128_to256_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SimdPack128To256Op>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_simd_pack128_to256_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_stack_pointer_greater_than_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackPointerGreaterThanOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_stack_pointer_greater_than_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_stack_slot_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackSlotOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_stack_slot_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_static_assert_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StaticAssertOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_static_assert_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_graph_visitor(&self, ig_index: OpIndex, operation: Ptr<StoreOp>) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_store_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_data_view_element_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreDataViewElementOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_store_data_view_element_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_message_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreMessageOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_store_message_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_typed_element_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreTypedElementOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_store_typed_element_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_as_wtf16_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAsWtf16Op>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_string_as_wtf16_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_at_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAtOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_string_at_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_comparison_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringComparisonOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_string_comparison_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_concat_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringConcatOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_string_concat_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_from_code_point_at_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringFromCodePointAtOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_string_from_code_point_at_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_index_of_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringIndexOfOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_string_index_of_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_length_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLengthOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_string_length_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_locale_compare_intl_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLocaleCompareIntlOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_string_locale_compare_intl_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_or_oddball_strict_equal_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringOrOddballStrictEqualOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_string_or_oddball_strict_equal_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_prepare_for_get_code_unit_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringPrepareForGetCodeUnitOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_string_prepare_for_get_code_unit_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_slice_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSliceOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_string_slice_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_substring_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSubstringOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_string_substring_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_to_case_intl_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringToCaseIntlOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_string_to_case_intl_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_atomic_rmw_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructAtomicRMWOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_struct_atomic_rmw_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_get_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructGetOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_struct_get_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_set_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructSetOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_struct_set_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_switch_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SwitchOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_switch_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TaggedBitcastOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_tagged_bitcast_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tail_call_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TailCallOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_tail_call_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_to_number_or_numeric_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ToNumberOrNumericOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_to_number_or_numeric_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_and_store_array_element_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionAndStoreArrayElementOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_transition_and_store_array_element_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_transition_elements_kind_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_or_check_map_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOrCheckMapOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_transition_elements_kind_or_check_map_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_trap_if_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TrapIfOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_trap_if_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_untagged_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_truncate_js_primitive_to_untagged_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_word32_or_deopt_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToWord32OrDeoptOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_truncate_js_primitive_to_word32_or_deopt_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_try_change_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TryChangeOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_try_change_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_typed_array_length_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TypedArrayLengthOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_typed_array_length_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_unreachable_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<UnreachableOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_unreachable_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_allocate_array_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateArrayOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_wasm_allocate_array_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_allocate_struct_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateStructOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_wasm_allocate_struct_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_fx_arg_buffer_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmFXArgBufferOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_wasm_fx_arg_buffer_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_inc_coverage_counter_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmIncCoverageCounterOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_wasm_inc_coverage_counter_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_ref_func_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmRefFuncOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_wasm_ref_func_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_stack_check_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmStackCheckOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_wasm_stack_check_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_trap_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTrapOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_wasm_trap_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_annotation_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeAnnotationOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_wasm_type_annotation_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_cast_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCastOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_wasm_type_cast_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_check_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCheckOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_wasm_type_check_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_weak_collection_get_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WeakCollectionGetOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_weak_collection_get_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word32_pair_binop_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word32PairBinopOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_word32_pair_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add3_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64Add3Op>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_word64_add3_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add_sub128_binop_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64AddSub128BinopOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_word64_add_sub128_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_mul_wide_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64MulWideOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_word64_mul_wide_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_word_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_deopt_on_overflow_graph_visitor(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopDeoptOnOverflowOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_word_binop_deopt_on_overflow_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_unary_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordUnaryOp>,
    ) -> OpIndex {
        self.p()
            .cast::<DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>()
            .reduce_input_graph_operation_word_unary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_is_null_op_index_3(&self, args: OpIndex, args_2: ValueType) -> OpIndex {
        self.reduce_operation_is_null_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_is_root_constant_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: RootIndex,
    ) -> OpIndex {
        self.reduce_operation_is_root_constant_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_js_stack_check_op_index_3(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        self.reduce_operation_js_stack_check_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_load_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        self.reduce_operation_load_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_load_data_view_element_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        self.reduce_operation_load_data_view_element_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_load_dictionary_field_op_index_dead_code_elimination_reducer(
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
        self.reduce_operation_load_dictionary_field_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer_op_index_3(
        &self,
        args: OpIndex,
        args_2: CppHeapPointerTagRange,
    ) -> OpIndex {
        self.reduce_operation_load_external_pointer_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_load_field_by_index_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_2_args_load_field_by_index_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_load_message_op_index_dead_code_elimination_reducer(&self, args: OpIndex) -> OpIndex {
        self.reduce_operation_with_arg_load_message_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_load_root_register_dead_code_elimination_reducer(&self) -> OpIndex {
        self.reduce_operation_load_root_register_dead_code_elimination_reducer()
    }

    #[inline]
    pub unsafe fn reduce_load_stack_argument_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_2_args_load_stack_argument_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_load_stack_pointer_dead_code_elimination_reducer(&self) -> OpIndex {
        self.reduce_operation_load_stack_pointer_dead_code_elimination_reducer()
    }

    #[inline]
    pub unsafe fn reduce_load_trusted_pointer_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        self.reduce_operation_load_trusted_pointer_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_load_typed_element_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        self.reduce_operation_load_typed_element_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing_dead_code_elimination_reducer(&self) -> OpIndex {
        self.reduce_operation_major_gc_for_compiler_testing_dead_code_elimination_reducer()
    }

    #[inline]
    pub unsafe fn reduce_maybe_grow_fast_elements_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        self.reduce_operation_maybe_grow_fast_elements_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_memory_barrier_dead_code_elimination_reducer(&self, args: AtomicMemoryOrder) -> OpIndex {
        self.reduce_operation_memory_barrier_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_memory_copy_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_3_args_memory_copy_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_memory_fill_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_3_args_memory_fill_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_new_arguments_elements_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        self.reduce_operation_new_arguments_elements_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_new_array_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        self.reduce_operation_new_array_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_new_cons_string_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_3_args_new_cons_string_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_null_dead_code_elimination_reducer(&self, args: ValueType) -> OpIndex {
        self.reduce_operation_null_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_object_is_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        self.reduce_operation_object_is_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_object_is_numeric_value_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        self.reduce_operation_object_is_numeric_value_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_osr_value_dead_code_elimination_reducer(&self, args: i32) -> OpIndex {
        self.reduce_operation_osr_value_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop_op_index_2(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.reduce_operation_overflow_checked_binop_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_unary_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        self.reduce_operation_overflow_checked_unary_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_parameter_dead_code_elimination_reducer(
        &self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: Ptr<i8>,
    ) -> OpIndex {
        self.reduce_operation_parameter_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_pause_dead_code_elimination_reducer(&self) -> OpIndex {
        self.reduce_operation_pause_dead_code_elimination_reducer()
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        self.reduce_operation_pending_loop_phi_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_phi_dead_code_elimination_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        self.reduce_operation_phi_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_prepare_for_loop_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: FeedbackSource,
    ) -> OpIndex {
        self.reduce_operation_prepare_for_loop_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_process_wasm_argument_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_2_args_process_wasm_argument_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_projection_any_dead_code_elimination_reducer(
        &self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        self.reduce_operation_projection_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_retain_op_index_3(&self, args: OpIndex) -> OpIndex {
        self.reduce_operation_with_arg_retain_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_return_op_index_3(&self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        self.reduce_operation_return_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_root_constant_dead_code_elimination_reducer(&self, args: RootIndex) -> OpIndex {
        self.reduce_operation_root_constant_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_runtime_abort_dead_code_elimination_reducer(&self, args: AbortReason) -> OpIndex {
        self.reduce_operation_runtime_abort_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_same_value_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        self.reduce_operation_same_value_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_select_op_index_2(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        self.reduce_operation_select_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_set_continuation_preserved_embedder_data_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_arg_set_continuation_preserved_embedder_data_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_set_stack_pointer_op_index_dead_code_elimination_reducer(&self, args: OpIndex) -> OpIndex {
        self.reduce_operation_with_arg_set_stack_pointer_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_shift_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.reduce_operation_shift(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_simd128_binop_op_index_3(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        self.reduce_operation_simd128_binop_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd128_constant_u8_4(&self, args: array<u8, 16>) -> OpIndex {
        self.reduce_operation_simd128_constant_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_simd128_extract_lane_op_index_3(
        &self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        self.reduce_operation_simd128_extract_lane_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd128_lane_memory_op_index_dead_code_elimination_reducer(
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
        self.reduce_operation_simd128_lane_memory_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd128_load_pair_deinterleave_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        self.reduce_operation_simd128_load_pair_deinterleave_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_simd128_load_transform_op_index_3(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        self.reduce_operation_simd128_load_transform_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_simd128_move_lane_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        self.reduce_operation_simd128_move_lane_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_simd128_reduce_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Simd128ReduceOpKind,
    ) -> OpIndex {
        self.reduce_operation_simd128_reduce_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd128_replace_lane_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        self.reduce_operation_simd128_replace_lane_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_simd128_shift_op_index_3(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        self.reduce_operation_simd128_shift_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd128_shuffle_op_index_3(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        self.reduce_operation_simd128_shuffle_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_simd128_splat_op_index_3(&self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        self.reduce_operation_simd128_splat_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd128_ternary_op_index_3(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        self.reduce_operation_simd128_ternary_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_simd128_test_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Simd128TestOpKind,
    ) -> OpIndex {
        self.reduce_operation_simd128_test_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd128_unary_op_index_2(&self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        self.reduce_operation_simd128_unary_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd256_binop_op_index_2(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex {
        self.reduce_operation_simd256_binop_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd256_constant_u8_2(&self, args: array<u8, 32>) -> OpIndex {
        self.reduce_operation_simd256_constant_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane_op_index_3(&self, args: OpIndex, args_2: u8) -> OpIndex {
        self.reduce_operation_simd256_extract128_lane_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd256_load_transform_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        self.reduce_operation_simd256_load_transform_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_simd256_permq_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex {
        self.reduce_operation_simd256_permq_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shift_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOpKind,
    ) -> OpIndex {
        self.reduce_operation_simd256_shift_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shufd_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex {
        self.reduce_operation_simd256_shufd_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shufps_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: u8,
    ) -> OpIndex {
        self.reduce_operation_simd256_shufps_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd256_splat_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Simd256SplatOpKind,
    ) -> OpIndex {
        self.reduce_operation_simd256_splat_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd256_ternary_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        self.reduce_operation_simd256_ternary_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_simd256_unary_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Simd256UnaryOpKind,
    ) -> OpIndex {
        self.reduce_operation_simd256_unary_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd256_unpack_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex {
        self.reduce_operation_simd256_unpack_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd_pack128_to256_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_2_args_simd_pack128_to256(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_stack_pointer_greater_than_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: StackCheckKind,
    ) -> OpIndex {
        self.reduce_operation_stack_pointer_greater_than_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_stack_slot_dead_code_elimination_reducer(
        &self,
        args: i32,
        args_2: i32,
        args_3: bool,
    ) -> OpIndex {
        self.reduce_operation_stack_slot_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_static_assert_op_index_3(&self, args: OpIndex, args_2: Ptr<i8>) -> OpIndex {
        self.reduce_operation_static_assert_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_store_dead_code_elimination_reducer(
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
        self.reduce_operation_store_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }

    #[inline]
    pub unsafe fn reduce_store_data_view_element_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        self.reduce_operation_store_data_view_element_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_store_message_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_2_args_store_message_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_store_typed_element_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        self.reduce_operation_store_typed_element_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_string_as_wtf16_op_index_3(&self, args: OpIndex) -> OpIndex {
        self.reduce_operation_with_arg_string_as_wtf16_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_string_at_op_index_3(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        self.reduce_operation_string_at_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_string_comparison_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        self.reduce_operation_string_comparison_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_string_concat_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_3_args_string_concat_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_string_from_code_point_at_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_2_args_string_from_code_point_at_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_string_index_of_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_3_args_string_index_of_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_string_length_op_index_3(&self, args: OpIndex) -> OpIndex {
        self.reduce_operation_with_arg_string_length_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_string_locale_compare_intl_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.reduce_operation_string_locale_compare_intl_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_string_or_oddball_strict_equal_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_2_args_string_or_oddball_strict_equal_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_arg_string_prepare_for_get_code_unit_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_string_slice_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_3_args_string_slice_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_string_substring_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_3_args_string_substring_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_string_to_case_intl_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.reduce_operation_string_to_case_intl_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_struct_atomic_rmw_op_index_dead_code_elimination_reducer(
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
        self.reduce_operation_struct_atomic_rmw_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }

    #[inline]
    pub unsafe fn reduce_struct_get_op_index_3(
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
        self.reduce_operation_struct_get_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_struct_set_op_index_3(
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
        self.reduce_operation_struct_set_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }

    #[inline]
    pub unsafe fn reduce_switch_word32_dead_code_elimination_reducer(
        &self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        self.reduce_operation_switch_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast_op_index_3(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        self.reduce_operation_tagged_bitcast_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_tail_call_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: Ptr<TSCallDescriptor>,
    ) -> OpIndex {
        self.reduce_operation_tail_call_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_to_number_or_numeric_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        self.reduce_operation_to_number_or_numeric_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_transition_and_store_array_element_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        self.reduce_operation_transition_and_store_array_element_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        self.reduce_operation_transition_elements_kind_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind_or_check_map_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        self.reduce_operation_transition_elements_kind_or_check_map_dead_code_elimination_reducer(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_trap_if_op_index_3(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        self.reduce_operation_trap_if_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        self.reduce_operation_truncate_js_primitive_to_untagged_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        self.reduce_operation_truncate_js_primitive_to_word32_or_deopt_dead_code_elimination_reducer(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_try_change_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.reduce_operation_try_change_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_typed_array_length_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: ElementsKind,
    ) -> OpIndex {
        self.reduce_operation_typed_array_length_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_unreachable_dead_code_elimination_reducer(&self) -> OpIndex {
        self.reduce_operation_unreachable_dead_code_elimination_reducer()
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_array_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ptr<ArrayType>,
    ) -> OpIndex {
        self.reduce_operation_wasm_allocate_array_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_struct_op_index_3(
        &self,
        args: OpIndex,
        args_2: Ptr<StructType>,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        self.reduce_operation_wasm_allocate_struct_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_wasm_fx_arg_buffer_dead_code_elimination_reducer(&self) -> OpIndex {
        self.reduce_operation_wasm_fx_arg_buffer_dead_code_elimination_reducer()
    }

    #[inline]
    pub unsafe fn reduce_wasm_inc_coverage_counter_dead_code_elimination_reducer(&self, args: usize) -> OpIndex {
        self.reduce_operation_wasm_inc_coverage_counter_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_wasm_ref_func_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: u32,
    ) -> OpIndex {
        self.reduce_operation_wasm_ref_func_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_wasm_stack_check_dead_code_elimination_reducer(&self, args: JSStackCheckOpKind) -> OpIndex {
        self.reduce_operation_wasm_stack_check_dead_code_elimination_reducer(args)
    }

    #[inline]
    pub unsafe fn reduce_wasm_trap_optional_op_index_4(&self, args: OptionalOpIndex, args_2: TrapId) -> OpIndex {
        self.reduce_operation_wasm_trap_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_annotation_op_index_3(&self, args: OpIndex, args_2: ValueType) -> OpIndex {
        self.reduce_operation_wasm_type_annotation_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_op_index_3(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        self.reduce_operation_wasm_type_cast_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check_op_index_3(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        self.reduce_operation_wasm_type_check_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_weak_collection_get_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        self.reduce_operation_with_2_args_weak_collection_get_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_word32_pair_binop_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        self.reduce_operation_word32_pair_binop_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_word64_add3_op_index_4(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        self.reduce_operation_with_3_args_word64_add3_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop_op_index_3(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        self.reduce_operation_word64_add_sub128_binop_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_word64_mul_wide_op_index_3(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        self.reduce_operation_word64_mul_wide_dead_code_elimination_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_word_binop_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.reduce_operation_word_binop_op_index(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow_op_index_dead_code_elimination_reducer(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        self.reduce_operation_word_binop_deopt_on_overflow_dead_code_elimination_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_word_unary_op_index_3(
        &self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        self.reduce_operation_word_unary_dead_code_elimination_reducer(args, args_2, args_3)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_abort_csa_dcheck_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AbortCSADcheckOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceAbortCSADcheckContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_allocate_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AllocateOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceAllocateContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_any_convert_extern_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AnyConvertExternOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceAnyConvertExternContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_arguments_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArgumentsLengthOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceArgumentsLengthContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_array_atomic_rmw_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayAtomicRMWOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceArrayAtomicRMWContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_array_get_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayGetOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceArrayGetContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_array_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayLengthOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceArrayLengthContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_array_set_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArraySetOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceArraySetContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_assert_not_null_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssertNotNullOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceAssertNotNullContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_assume_map_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssumeMapOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceAssumeMapContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_atomic_rmw_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicRMWOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceAtomicRMWContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_atomic_word32_pair_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicWord32PairOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceAtomicWord32PairContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_bigint_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntBinopOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceBigIntBinopContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_bigint_comparison_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntComparisonOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceBigIntComparisonContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_bigint_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntUnaryOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceBigIntUnaryContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_bitcast_word32_pair_to_float64_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BitcastWord32PairToFloat64Op>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceBitcastWord32PairToFloat64Continuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_branch_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BranchOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceBranchContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_call_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CallOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceCallContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_catch_block_begin_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CatchBlockBeginOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceCatchBlockBeginContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_change_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceChangeContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_change_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOrDeoptOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceChangeOrDeoptContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_check_equals_internalized_string_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckEqualsInternalizedStringOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceCheckEqualsInternalizedStringContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_check_homomorphic_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckHomomorphicOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceCheckHomomorphicContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_check_maglev_type_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMaglevTypeOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceCheckMaglevTypeContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_check_maps_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMapsOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceCheckMapsContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_check_turboshaft_type_of_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckTurboshaftTypeOfOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceCheckTurboshaftTypeOfContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_checked_closure_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckedClosureOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceCheckedClosureContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_comment_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CommentOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceCommentContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_compare_maps_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CompareMapsOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceCompareMapsContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConstantOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceConstantContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_convert_js_primitive_to_object_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToObjectOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceConvertJSPrimitiveToObjectContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_convert_js_primitive_to_untagged_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceConvertJSPrimitiveToUntaggedContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_convert_js_primitive_to_untagged_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_convert_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceConvertContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_convert_untagged_to_js_primitive_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertUntaggedToJSPrimitiveOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceConvertUntaggedToJSPrimitiveContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_convert_word_to_smi_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertWordToSmiOrDeoptOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceConvertWordToSmiOrDeoptContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_dead_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeadOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceDeadContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_debug_break_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugBreakOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceDebugBreakContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_debug_print_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugPrintOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceDebugPrintContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_deoptimize_if_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceDeoptimizeIfContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_deoptimize_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceDeoptimizeContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_double_array_min_max_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DoubleArrayMinMaxOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceDoubleArrayMinMaxContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_ensure_writable_fast_elements_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<EnsureWritableFastElementsOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceEnsureWritableFastElementsContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_extern_convert_any_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ExternConvertAnyOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceExternConvertAnyContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_fast_api_call_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FastApiCallOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceFastApiCallContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_find_ordered_hash_entry_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FindOrderedHashEntryOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceFindOrderedHashEntryContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_float64_same_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Float64SameValueOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceFloat64SameValueContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_float_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatBinopOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceFloatBinopContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_float_is_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatIsOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceFloatIsContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_float_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatUnaryOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceFloatUnaryContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_frame_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameConstantOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceFrameConstantContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_frame_state_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameStateOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceFrameStateContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_generic_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericBinopOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceGenericBinopContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_generic_unop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericUnopOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceGenericUnopContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_get_continuation_preserved_embedder_data_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceGetContinuationPreservedEmbedderDataContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_global_get_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalGetOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceGlobalGetContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_global_set_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalSetOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceGlobalSetContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_is_null_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsNullOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceIsNullContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_is_root_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsRootConstantOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceIsRootConstantContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_js_stack_check_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<JSStackCheckOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceJSStackCheckContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_data_view_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDataViewElementOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadDataViewElementContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_dictionary_field_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDictionaryFieldOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadDictionaryFieldContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_external_pointer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadExternalPointerOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadExternalPointerContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_field_by_index_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadFieldByIndexOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadFieldByIndexContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_message_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadMessageOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceLoadMessageContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_root_register_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadRootRegisterOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadRootRegisterContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_stack_argument_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackArgumentOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadStackArgumentContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_stack_pointer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackPointerOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadStackPointerContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_trusted_pointer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTrustedPointerOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadTrustedPointerContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_typed_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTypedElementOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadTypedElementContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_major_gc_for_compiler_testing_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MajorGCForCompilerTestingOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceMajorGCForCompilerTestingContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_make_tuple_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MakeTupleOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceMakeTupleContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_maybe_grow_fast_elements_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MaybeGrowFastElementsOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceMaybeGrowFastElementsContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_memory_barrier_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryBarrierOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceMemoryBarrierContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_memory_copy_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryCopyOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceMemoryCopyContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_memory_fill_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryFillOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceMemoryFillContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_new_arguments_elements_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArgumentsElementsOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceNewArgumentsElementsContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_new_array_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArrayOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceNewArrayContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_new_cons_string_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewConsStringOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceNewConsStringContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_null_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NullOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceNullContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_object_is_numeric_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsNumericValueOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceObjectIsNumericValueContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_object_is_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceObjectIsContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_osr_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OsrValueOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceOsrValueContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_overflow_checked_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedBinopOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceOverflowCheckedBinopContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_overflow_checked_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedUnaryOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceOverflowCheckedUnaryContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_pause_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PauseOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReducePauseContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_prepare_for_loop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PrepareForLoopOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReducePrepareForLoopContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_process_wasm_argument_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ProcessWasmArgumentOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceProcessWasmArgumentContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_retain_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RetainOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceRetainContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_return_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ReturnOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceReturnContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_root_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RootConstantOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceRootConstantContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_rtt_canon_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RttCanonOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceRttCanonContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_runtime_abort_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RuntimeAbortOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceRuntimeAbortContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_same_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SameValueOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSameValueContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_select_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SelectOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSelectContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_set_continuation_preserved_embedder_data_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSetContinuationPreservedEmbedderDataContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_set_stack_pointer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetStackPointerOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSetStackPointerContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_shift_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ShiftOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceShiftContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128BinopOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd128BinopContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ConstantOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd128ConstantContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_extract_lane_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ExtractLaneOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSimd128ExtractLaneContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_lane_memory_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LaneMemoryOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSimd128LaneMemoryContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_load_pair_deinterleave_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadPairDeinterleaveOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSimd128LoadPairDeinterleaveContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_load_transform_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadTransformOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSimd128LoadTransformContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_move_lane_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128MoveLaneOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd128MoveLaneContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_reduce_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReduceOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd128ReduceContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_replace_lane_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReplaceLaneOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSimd128ReplaceLaneContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_shift_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShiftOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd128ShiftContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_shuffle_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShuffleOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd128ShuffleContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_splat_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128SplatOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd128SplatContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_ternary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TernaryOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd128TernaryContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_test_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TestOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd128TestContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128UnaryOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd128UnaryContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd256_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256BinopOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd256BinopContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd256_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ConstantOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd256ConstantContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd256_extract128_lane_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256Extract128LaneOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSimd256Extract128LaneContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd256_load_transform_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256LoadTransformOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSimd256LoadTransformContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd256_permq_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256PermqOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd256PermqContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd256_shift_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShiftOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd256ShiftContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd256_shufd_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufdOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd256ShufdContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd256_shufps_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufpsOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd256ShufpsContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd256_splat_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256SplatOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd256SplatContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd256_ternary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256TernaryOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd256TernaryContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd256_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnaryOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd256UnaryContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd256_unpack_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnpackOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceSimd256UnpackContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd_pack128_to256_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SimdPack128To256Op>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSimdPack128To256Continuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_stack_pointer_greater_than_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackPointerGreaterThanOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStackPointerGreaterThanContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_stack_slot_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackSlotOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStackSlotContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_static_assert_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StaticAssertOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceStaticAssertContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_store_data_view_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreDataViewElementOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStoreDataViewElementContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_store_message_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreMessageOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceStoreMessageContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_store_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStoreContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_store_typed_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreTypedElementOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStoreTypedElementContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_as_wtf16_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAsWtf16Op>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceStringAsWtf16Continuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_at_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAtOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringAtContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_comparison_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringComparisonOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringComparisonContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_concat_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringConcatOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceStringConcatContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_from_code_point_at_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringFromCodePointAtOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringFromCodePointAtContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_index_of_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringIndexOfOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceStringIndexOfContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLengthOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceStringLengthContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_locale_compare_intl_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLocaleCompareIntlOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringLocaleCompareIntlContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_or_oddball_strict_equal_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringOrOddballStrictEqualOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringOrOddballStrictEqualContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_prepare_for_get_code_unit_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringPrepareForGetCodeUnitOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringPrepareForGetCodeUnitContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_slice_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSliceOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceStringSliceContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_substring_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSubstringOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceStringSubstringContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_to_case_intl_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringToCaseIntlOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringToCaseIntlContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_struct_atomic_rmw_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructAtomicRMWOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceStructAtomicRMWContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_struct_get_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructGetOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStructGetContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_struct_set_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructSetOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStructSetContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_tagged_bitcast_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TaggedBitcastOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceTaggedBitcastContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_tail_call_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TailCallOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceTailCallContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_to_number_or_numeric_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ToNumberOrNumericOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceToNumberOrNumericContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_transition_and_store_array_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionAndStoreArrayElementOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceTransitionAndStoreArrayElementContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_transition_elements_kind_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceTransitionElementsKindContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_transition_elements_kind_or_check_map_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOrCheckMapOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceTransitionElementsKindOrCheckMapContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_trap_if_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TrapIfOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceTrapIfContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_truncate_js_primitive_to_untagged_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceTruncateJSPrimitiveToUntaggedContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_truncate_js_primitive_to_word32_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToWord32OrDeoptOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_try_change_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TryChangeOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceTryChangeContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_typed_array_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TypedArrayLengthOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceTypedArrayLengthContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_unreachable_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<UnreachableOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceUnreachableContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_wasm_allocate_array_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateArrayOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWasmAllocateArrayContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_wasm_allocate_struct_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateStructOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWasmAllocateStructContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_wasm_fx_arg_buffer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmFXArgBufferOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceWasmFXArgBufferContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_wasm_inc_coverage_counter_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmIncCoverageCounterOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWasmIncCoverageCounterContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_wasm_ref_func_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmRefFuncOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceWasmRefFuncContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_wasm_stack_check_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmStackCheckOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceWasmStackCheckContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_wasm_trap_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTrapOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWasmTrapContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_wasm_type_annotation_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeAnnotationOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWasmTypeAnnotationContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_wasm_type_cast_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCastOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceWasmTypeCastContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_wasm_type_check_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCheckOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceWasmTypeCheckContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_weak_collection_get_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WeakCollectionGetOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWeakCollectionGetContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(self.p().cast())).reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_word32_pair_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word32PairBinopOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceWord32PairBinopContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_word64_add3_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64Add3Op>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWord64Add3Continuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_word64_add_sub128_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64AddSub128BinopOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWord64AddSub128BinopContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_word64_mul_wide_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64MulWideOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceWord64MulWideContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_word_binop_deopt_on_overflow_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopDeoptOnOverflowOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWordBinopDeoptOnOverflowContinuation_2::<
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_word_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWordBinopContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_dead_code_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_word_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordUnaryOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWordUnaryContinuation_2::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_dead_code_elimination_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>()
            .reduce_operation_frame_state_dead_code_elimination_reducer_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_abort_csa_dcheck_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AbortCSADcheckOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_abort_csa_dcheck_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_allocate_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AllocateOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_allocate_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_any_convert_extern_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AnyConvertExternOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_any_convert_extern_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_arguments_length_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArgumentsLengthOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_arguments_length_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_atomic_rmw_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayAtomicRMWOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_array_atomic_rmw_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_get_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayGetOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_array_get_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_length_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayLengthOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_array_length_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_set_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArraySetOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_array_set_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_assert_not_null_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssertNotNullOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_assert_not_null_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_assume_map_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssumeMapOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_assume_map_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_atomic_rmw_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicRMWOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_atomic_rmw_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_atomic_word32_pair_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicWord32PairOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_atomic_word32_pair_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_binop_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntBinopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_bigint_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_comparison_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntComparisonOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_bigint_comparison_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_unary_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntUnaryOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_bigint_unary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bitcast_word32_pair_to_float64_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BitcastWord32PairToFloat64Op>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_bitcast_word32_pair_to_float64_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BranchOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_branch_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_call_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CallOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_call_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_catch_block_begin_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CatchBlockBeginOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_catch_block_begin_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_change_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_or_deopt_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOrDeoptOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_change_or_deopt_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_equals_internalized_string_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckEqualsInternalizedStringOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_check_equals_internalized_string_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_homomorphic_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckHomomorphicOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_check_homomorphic_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_maglev_type_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMaglevTypeOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_check_maglev_type_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_maps_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMapsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_check_maps_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_turboshaft_type_of_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckTurboshaftTypeOfOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_check_turboshaft_type_of_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_checked_closure_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckedClosureOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_checked_closure_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_comment_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CommentOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_comment_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_compare_maps_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CompareMapsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_compare_maps_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_constant_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConstantOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_constant_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_convert_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_object_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToObjectOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_convert_js_primitive_to_object_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_convert_js_primitive_to_untagged_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_or_deopt_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_convert_js_primitive_to_untagged_or_deopt_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_untagged_to_js_primitive_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertUntaggedToJSPrimitiveOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_convert_untagged_to_js_primitive_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_word_to_smi_or_deopt_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertWordToSmiOrDeoptOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_convert_word_to_smi_or_deopt_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeadOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_dead_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_debug_break_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugBreakOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_debug_break_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_debug_print_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugPrintOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_debug_print_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_deoptimize_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_deoptimize_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_deoptimize_if_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_deoptimize_if_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_double_array_min_max_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DoubleArrayMinMaxOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_double_array_min_max_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_ensure_writable_fast_elements_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<EnsureWritableFastElementsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_ensure_writable_fast_elements_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_extern_convert_any_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ExternConvertAnyOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_extern_convert_any_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_fast_api_call_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FastApiCallOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_fast_api_call_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_find_ordered_hash_entry_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FindOrderedHashEntryOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_find_ordered_hash_entry_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float64_same_value_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Float64SameValueOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_float64_same_value_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_binop_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatBinopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_float_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_is_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatIsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_float_is_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_unary_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatUnaryOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_float_unary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_constant_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameConstantOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_frame_constant_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_state_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameStateOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_frame_state_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_generic_binop_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericBinopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_generic_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_generic_unop_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericUnopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_generic_unop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_get_continuation_preserved_embedder_data_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_get_continuation_preserved_embedder_data_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_global_get_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalGetOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_global_get_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_global_set_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalSetOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_global_set_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_is_null_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsNullOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_is_null_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_is_root_constant_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsRootConstantOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_is_root_constant_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_js_stack_check_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<JSStackCheckOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_js_stack_check_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_data_view_element_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDataViewElementOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_data_view_element_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_dictionary_field_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDictionaryFieldOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_dictionary_field_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_external_pointer_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadExternalPointerOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_external_pointer_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_field_by_index_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadFieldByIndexOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_field_by_index_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_message_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadMessageOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_message_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_root_register_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadRootRegisterOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_root_register_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_stack_argument_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackArgumentOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_stack_argument_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_stack_pointer_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackPointerOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_stack_pointer_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_trusted_pointer_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTrustedPointerOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_trusted_pointer_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_typed_element_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTypedElementOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_typed_element_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_major_gc_for_compiler_testing_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MajorGCForCompilerTestingOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_major_gc_for_compiler_testing_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_make_tuple_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MakeTupleOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_make_tuple_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_maybe_grow_fast_elements_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MaybeGrowFastElementsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_maybe_grow_fast_elements_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_barrier_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryBarrierOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_memory_barrier_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_copy_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryCopyOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_memory_copy_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_fill_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryFillOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_memory_fill_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_arguments_elements_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArgumentsElementsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_new_arguments_elements_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_array_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArrayOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_new_array_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_cons_string_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewConsStringOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_new_cons_string_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_null_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NullOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_null_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_object_is_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_numeric_value_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsNumericValueOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_object_is_numeric_value_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_osr_value_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OsrValueOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_osr_value_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_overflow_checked_binop_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedBinopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_overflow_checked_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_overflow_checked_unary_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedUnaryOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_overflow_checked_unary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_pause_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PauseOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_pause_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_prepare_for_loop_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PrepareForLoopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_prepare_for_loop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_process_wasm_argument_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ProcessWasmArgumentOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_process_wasm_argument_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_retain_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RetainOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_retain_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_return_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ReturnOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_return_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_root_constant_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RootConstantOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_root_constant_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_rtt_canon_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RttCanonOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_rtt_canon_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_runtime_abort_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RuntimeAbortOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_runtime_abort_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_same_value_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SameValueOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_same_value_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SelectOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_select_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_set_continuation_preserved_embedder_data_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_set_continuation_preserved_embedder_data_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_set_stack_pointer_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetStackPointerOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_set_stack_pointer_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_shift_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ShiftOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_shift_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_binop_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128BinopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_constant_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ConstantOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_constant_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_extract_lane_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ExtractLaneOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_extract_lane_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_lane_memory_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LaneMemoryOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_lane_memory_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_pair_deinterleave_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadPairDeinterleaveOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_load_pair_deinterleave_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_transform_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadTransformOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_load_transform_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_move_lane_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128MoveLaneOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_move_lane_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_reduce_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReduceOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_reduce_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_replace_lane_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReplaceLaneOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_replace_lane_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shift_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShiftOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_shift_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shuffle_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShuffleOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_shuffle_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_splat_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128SplatOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_splat_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_ternary_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TernaryOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_ternary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_test_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TestOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_test_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_unary_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128UnaryOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_unary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_binop_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256BinopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd256_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_constant_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ConstantOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd256_constant_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_extract128_lane_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256Extract128LaneOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd256_extract128_lane_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_load_transform_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256LoadTransformOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd256_load_transform_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_permq_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256PermqOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd256_permq_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shift_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShiftOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd256_shift_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shufd_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufdOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd256_shufd_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shufps_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufpsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd256_shufps_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_splat_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256SplatOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd256_splat_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_ternary_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256TernaryOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd256_ternary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_unary_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnaryOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd256_unary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_unpack_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnpackOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd256_unpack_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd_pack128_to256_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SimdPack128To256Op>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd_pack128_to256_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_stack_pointer_greater_than_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackPointerGreaterThanOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_stack_pointer_greater_than_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_stack_slot_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackSlotOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_stack_slot_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_static_assert_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StaticAssertOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_static_assert_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_store_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_data_view_element_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreDataViewElementOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_store_data_view_element_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_message_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreMessageOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_store_message_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_typed_element_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreTypedElementOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_store_typed_element_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_as_wtf16_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAsWtf16Op>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_as_wtf16_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_at_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAtOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_at_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_comparison_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringComparisonOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_comparison_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_concat_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringConcatOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_concat_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_from_code_point_at_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringFromCodePointAtOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_from_code_point_at_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_index_of_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringIndexOfOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_index_of_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_length_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLengthOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_length_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_locale_compare_intl_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLocaleCompareIntlOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_locale_compare_intl_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_or_oddball_strict_equal_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringOrOddballStrictEqualOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_or_oddball_strict_equal_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_prepare_for_get_code_unit_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringPrepareForGetCodeUnitOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_prepare_for_get_code_unit_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_slice_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSliceOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_slice_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_substring_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSubstringOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_substring_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_to_case_intl_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringToCaseIntlOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_to_case_intl_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_atomic_rmw_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructAtomicRMWOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_struct_atomic_rmw_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_get_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructGetOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_struct_get_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_set_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructSetOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_struct_set_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TaggedBitcastOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_tagged_bitcast_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tail_call_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TailCallOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_tail_call_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_to_number_or_numeric_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ToNumberOrNumericOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_to_number_or_numeric_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_and_store_array_element_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionAndStoreArrayElementOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_transition_and_store_array_element_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_transition_elements_kind_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_or_check_map_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOrCheckMapOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_transition_elements_kind_or_check_map_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_trap_if_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TrapIfOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_trap_if_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_untagged_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_truncate_js_primitive_to_untagged_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_word32_or_deopt_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToWord32OrDeoptOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_truncate_js_primitive_to_word32_or_deopt_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_try_change_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TryChangeOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_try_change_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_typed_array_length_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TypedArrayLengthOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_typed_array_length_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_unreachable_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<UnreachableOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_unreachable_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_allocate_array_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateArrayOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_wasm_allocate_array_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_allocate_struct_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateStructOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_wasm_allocate_struct_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_fx_arg_buffer_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmFXArgBufferOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_wasm_fx_arg_buffer_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_inc_coverage_counter_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmIncCoverageCounterOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_wasm_inc_coverage_counter_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_ref_func_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmRefFuncOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_wasm_ref_func_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_stack_check_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmStackCheckOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_wasm_stack_check_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_trap_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTrapOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_wasm_trap_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_annotation_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeAnnotationOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_wasm_type_annotation_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_cast_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCastOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_wasm_type_cast_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_check_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCheckOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_wasm_type_check_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_weak_collection_get_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WeakCollectionGetOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_weak_collection_get_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word32_pair_binop_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word32PairBinopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_word32_pair_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add3_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64Add3Op>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_word64_add3_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add_sub128_binop_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64AddSub128BinopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_word64_add_sub128_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_mul_wide_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64MulWideOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_word64_mul_wide_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_word_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_deopt_on_overflow_dead_code_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopDeoptOnOverflowOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_word_binop_deopt_on_overflow_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_unary_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordUnaryOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_word_unary_op(ig_index, operation)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_comparison_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ComparisonOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceComparisonContinuation_2::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_simd128_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128BinopOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSimd128BinopContinuation_2::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_instruction_selection_normalization_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_word_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWordBinopContinuation_2::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_instruction_selection_normalization_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_instruction_selection_normalization_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>>()
            .reduce_operation_frame_state_instruction_selection_normalization_reducer_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_comparison_emit_projection_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ComparisonOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_comparison_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_binop_instruction_selection_normalization_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128BinopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_simd128_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_instruction_selection_normalization_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_word_binop_op(ig_index, operation)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_assume_map_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssumeMapOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceAssumeMapContinuation_2::<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_late_load_elimination_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_late_load_elimination_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>()
            .reduce_operation_frame_state_late_load_elimination_reducer_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_assume_map_late_load_elimination_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssumeMapOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_assume_map_op(ig_index, operation)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_atomic_word32_pair_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicWord32PairOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceAtomicWord32PairContinuation_2::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor,
        >::new(self.p().cast()))
        .reduce_input_graph_load_store_simplification_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadContinuation_2::<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_load_store_simplification_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_store_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStoreContinuation_2::<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_load_store_simplification_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_load_store_simplification_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>>()
            .reduce_operation_frame_state_load_store_simplification_reducer_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_atomic_word32_pair_load_store_simplification_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicWord32PairOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_atomic_word32_pair_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_load_store_simplification_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_load_store_simplification_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_store_op(ig_index, operation)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_arguments_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArgumentsLengthOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceArgumentsLengthContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_bigint_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntBinopOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceBigIntBinopContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_bigint_comparison_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntComparisonOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceBigIntComparisonContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_bigint_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntUnaryOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceBigIntUnaryContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_call_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CallOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceCallContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(self.p().cast()))
            .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_change_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOrDeoptOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceChangeOrDeoptContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_check_equals_internalized_string_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckEqualsInternalizedStringOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceCheckEqualsInternalizedStringContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_check_homomorphic_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckHomomorphicOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceCheckHomomorphicContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_check_maps_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMapsOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceCheckMapsContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(self.p().cast()))
            .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_checked_closure_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckedClosureOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceCheckedClosureContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_compare_maps_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CompareMapsOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceCompareMapsContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_convert_js_primitive_to_object_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToObjectOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceConvertJSPrimitiveToObjectContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_convert_js_primitive_to_untagged_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceConvertJSPrimitiveToUntaggedContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_convert_js_primitive_to_untagged_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2::<
            AssemblerOpInterfaceMachineLoweringReducer,
        >::new(self.p().cast()))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_convert_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceConvertContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(self.p().cast()))
            .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_convert_untagged_to_js_primitive_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertUntaggedToJSPrimitiveOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceConvertUntaggedToJSPrimitiveContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_convert_word_to_smi_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertWordToSmiOrDeoptOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceConvertWordToSmiOrDeoptContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_deoptimize_if_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceDeoptimizeIfContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_double_array_min_max_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DoubleArrayMinMaxOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceDoubleArrayMinMaxContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_ensure_writable_fast_elements_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<EnsureWritableFastElementsOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceEnsureWritableFastElementsContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_find_ordered_hash_entry_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FindOrderedHashEntryOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceFindOrderedHashEntryContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_float64_same_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Float64SameValueOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceFloat64SameValueContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_float_is_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatIsOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceFloatIsContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(self.p().cast()))
            .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_float_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatUnaryOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceFloatUnaryContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(self.p().cast()))
            .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_get_continuation_preserved_embedder_data_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceGetContinuationPreservedEmbedderDataContinuation_2::<
            AssemblerOpInterfaceMachineLoweringReducer,
        >::new(self.p().cast()))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_dictionary_field_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDictionaryFieldOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadDictionaryFieldContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_field_by_index_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadFieldByIndexOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadFieldByIndexContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_message_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadMessageOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadMessageContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_stack_argument_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackArgumentOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadStackArgumentContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_load_typed_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTypedElementOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceLoadTypedElementContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_maybe_grow_fast_elements_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MaybeGrowFastElementsOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceMaybeGrowFastElementsContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_new_arguments_elements_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArgumentsElementsOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceNewArgumentsElementsContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_new_array_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArrayOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceNewArrayContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(self.p().cast()))
            .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_new_cons_string_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewConsStringOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceNewConsStringContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_object_is_numeric_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsNumericValueOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceObjectIsNumericValueContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_object_is_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceObjectIsContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(self.p().cast()))
            .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_prepare_for_loop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PrepareForLoopOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReducePrepareForLoopContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_runtime_abort_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RuntimeAbortOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceRuntimeAbortContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_same_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SameValueOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSameValueContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(self.p().cast()))
            .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_set_continuation_preserved_embedder_data_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSetContinuationPreservedEmbedderDataContinuation_2::<
            AssemblerOpInterfaceMachineLoweringReducer,
        >::new(self.p().cast()))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_store_message_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreMessageOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStoreMessageContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_store_typed_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreTypedElementOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStoreTypedElementContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_at_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAtOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringAtContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(self.p().cast()))
            .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_comparison_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringComparisonOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringComparisonContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_concat_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringConcatOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringConcatContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_from_code_point_at_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringFromCodePointAtOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringFromCodePointAtContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_index_of_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringIndexOfOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringIndexOfContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLengthOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringLengthContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_locale_compare_intl_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLocaleCompareIntlOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringLocaleCompareIntlContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_or_oddball_strict_equal_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringOrOddballStrictEqualOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringOrOddballStrictEqualContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_slice_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSliceOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringSliceContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_substring_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSubstringOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringSubstringContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_string_to_case_intl_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringToCaseIntlOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceStringToCaseIntlContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_transition_and_store_array_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionAndStoreArrayElementOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceTransitionAndStoreArrayElementContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_transition_elements_kind_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceTransitionElementsKindContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_transition_elements_kind_or_check_map_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOrCheckMapOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceTransitionElementsKindOrCheckMapContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(self.p().cast())).reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_truncate_js_primitive_to_untagged_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceTruncateJSPrimitiveToUntaggedContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_truncate_js_primitive_to_word32_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToWord32OrDeoptOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(self.p().cast())).reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_typed_array_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TypedArrayLengthOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceTypedArrayLengthContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_weak_collection_get_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WeakCollectionGetOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWeakCollectionGetContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_word_binop_deopt_on_overflow_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopDeoptOnOverflowOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceWordBinopDeoptOnOverflowContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_call_emit_projection_reducer(
        &self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>()
            .reduce_operation_call_machine_lowering_reducer_2(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_machine_lowering_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>()
            .reduce_operation_frame_state_machine_lowering_reducer_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_arguments_length_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArgumentsLengthOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_arguments_length_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_binop_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntBinopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_bigint_binop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_comparison_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntComparisonOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_bigint_comparison_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_unary_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntUnaryOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_bigint_unary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_call_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CallOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_call_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_or_deopt_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOrDeoptOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_change_or_deopt_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_equals_internalized_string_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckEqualsInternalizedStringOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_check_equals_internalized_string_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_homomorphic_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckHomomorphicOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_check_homomorphic_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_maps_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMapsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_check_maps_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_checked_closure_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckedClosureOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_checked_closure_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_compare_maps_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CompareMapsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_compare_maps_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_convert_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_object_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToObjectOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_convert_js_primitive_to_object_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_convert_js_primitive_to_untagged_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_or_deopt_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_convert_js_primitive_to_untagged_or_deopt_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_untagged_to_js_primitive_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertUntaggedToJSPrimitiveOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_convert_untagged_to_js_primitive_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_word_to_smi_or_deopt_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertWordToSmiOrDeoptOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_convert_word_to_smi_or_deopt_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_deoptimize_if_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_deoptimize_if_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_double_array_min_max_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DoubleArrayMinMaxOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_double_array_min_max_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_ensure_writable_fast_elements_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<EnsureWritableFastElementsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_ensure_writable_fast_elements_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_find_ordered_hash_entry_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FindOrderedHashEntryOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_find_ordered_hash_entry_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float64_same_value_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Float64SameValueOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_float64_same_value_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_is_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatIsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_float_is_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_unary_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatUnaryOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_float_unary_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_get_continuation_preserved_embedder_data_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_get_continuation_preserved_embedder_data_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_dictionary_field_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDictionaryFieldOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_dictionary_field_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_field_by_index_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadFieldByIndexOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_field_by_index_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_message_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadMessageOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_message_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_stack_argument_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackArgumentOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_stack_argument_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_typed_element_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTypedElementOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_load_typed_element_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_maybe_grow_fast_elements_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MaybeGrowFastElementsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_maybe_grow_fast_elements_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_arguments_elements_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArgumentsElementsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_new_arguments_elements_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_array_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArrayOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_new_array_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_cons_string_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewConsStringOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_new_cons_string_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_object_is_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_numeric_value_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsNumericValueOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_object_is_numeric_value_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_prepare_for_loop_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PrepareForLoopOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_prepare_for_loop_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_runtime_abort_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RuntimeAbortOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_runtime_abort_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_same_value_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SameValueOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_same_value_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_set_continuation_preserved_embedder_data_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_set_continuation_preserved_embedder_data_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_message_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreMessageOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_store_message_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_typed_element_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreTypedElementOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_store_typed_element_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_at_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAtOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_at_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_comparison_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringComparisonOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_comparison_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_concat_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringConcatOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_concat_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_from_code_point_at_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringFromCodePointAtOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_from_code_point_at_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_index_of_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringIndexOfOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_index_of_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_length_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLengthOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_length_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_locale_compare_intl_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLocaleCompareIntlOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_locale_compare_intl_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_or_oddball_strict_equal_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringOrOddballStrictEqualOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_or_oddball_strict_equal_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_slice_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSliceOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_slice_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_substring_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSubstringOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_substring_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_to_case_intl_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringToCaseIntlOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_string_to_case_intl_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_and_store_array_element_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionAndStoreArrayElementOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_transition_and_store_array_element_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_transition_elements_kind_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_or_check_map_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOrCheckMapOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_transition_elements_kind_or_check_map_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_untagged_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_truncate_js_primitive_to_untagged_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_word32_or_deopt_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToWord32OrDeoptOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_truncate_js_primitive_to_word32_or_deopt_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_typed_array_length_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TypedArrayLengthOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_typed_array_length_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_weak_collection_get_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WeakCollectionGetOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_weak_collection_get_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_deopt_on_overflow_machine_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopDeoptOnOverflowOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_word_binop_deopt_on_overflow_op(ig_index, operation)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_branch_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BranchOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceBranchContinuation_2::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_optimization_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_deoptimize_if_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        Ptr::to(
            &mut ReduceDeoptimizeIfContinuation_2::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::new(
                self.p().cast(),
            ),
        )
        .reduce_input_graph_machine_optimization_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_select_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SelectOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSelectContinuation_2::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::new(
            self.p().cast(),
        ))
        .reduce_input_graph_machine_optimization_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_machine_optimization_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>()
            .reduce_operation_frame_state_machine_optimization_reducer_graph_visitor_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch_machine_optimization_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BranchOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_branch_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_deoptimize_if_machine_optimization_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_deoptimize_if_op(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select_machine_optimization_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SelectOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_select_op(ig_index, operation)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceSelectLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_assembler_select_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SelectOp>,
    ) -> OpIndex {
        Ptr::to(&mut ReduceSelectContinuation_2::<AssemblerOpInterfaceSelectLoweringReducer>::new(self.p().cast()))
            .reduce_input_graph_select_lowering_reducer(ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_select_lowering_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>()
            .reduce_operation_frame_state_select_lowering_reducer_graph_visitor_2(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select_select_lowering_reducer(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SelectOp>,
    ) -> OpIndex {
        self.reduce_input_graph_operation_assembler_select_op(ig_index, operation)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer> {
    #[inline]
    pub unsafe fn reduce_frame_state_branch_elimination_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>()
            .reduce_operation_frame_state_graph_visitor_branch_elimination_reducer_2(args, args_2, args_3)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_frame_state_branch_elimination_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>()
            .reduce_operation_frame_state_branch_elimination_reducer_2(args, args_2, args_3)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceDuplicationOptimizationReducer> {
    #[inline]
    pub unsafe fn reduce_frame_state_duplication_optimization_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>()
            .reduce_operation_frame_state_duplication_optimization_reducer_2(args, args_2, args_3)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceLoopPeelingReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_frame_state_loop_peeling_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceLoopPeelingReducerGraphVisitor>>()
            .reduce_operation_frame_state_loop_peeling_reducer_2(args, args_2, args_3)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceStoreStoreEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_frame_state_store_store_elimination_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>()
            .reduce_operation_frame_state_store_store_elimination_reducer_2(args, args_2, args_3)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_frame_state_wasm_load_elimination_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>()
            .reduce_operation_frame_state_wasm_load_elimination_reducer_2(args, args_2, args_3)
    }
}

impl UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce_frame_state_graph_visitor_emit_projection_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>()
            .reduce_operation_frame_state_graph_visitor_graph_visitor_2(args, args_2, args_3)
    }
}
