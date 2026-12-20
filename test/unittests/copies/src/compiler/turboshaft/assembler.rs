// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assembler.h

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::algorithm::find_if;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional;
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::{List1GraphEmitter, List1ReducerBase, List1_3};
use crate::src::base::vector::{ConstVector, Vector, vector_of_initializer_list};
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
    AssemblerData, AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor, AssemblerOpInterfaceDuplicationOptimizationReducer,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor,
    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor, AssemblerOpInterfaceLoopPeelingReducerGraphVisitor,
    AssemblerOpInterfaceMachineLoweringReducer, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
    AssemblerOpInterfaceSelectLoweringReducer, AssemblerOpInterfaceStoreStoreEliminationReducer,
    AssemblerOpInterfaceValueNumberingReducer, AssemblerOpInterfaceVariableReducer,
    AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor, CatchScopeImpl, ConditionWithHint,
    EmitProjectionReducer, GraphEmitter, ScopedVar, StackBottom, make_shadowy, make_shadowy_v,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::copying_phase::{
    GraphVisitor, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    OutputGraphAssemblerStackBottomEmitProjectionReducer,
    OutputGraphAssemblerStackBottomInstructionSelectionNormalizationReducer,
    OutputGraphAssemblerStackBottomLateLoadEliminationReducer,
    OutputGraphAssemblerStackBottomLoadStoreSimplificationReducer,
    OutputGraphAssemblerStackBottomMachineLoweringReducer, OutputGraphAssemblerStackBottomMachineOptimizationReducer,
};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::{Block, BlockKind, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, AnyFrameState, AnyOrNone, CallTarget, ConstOrV, EagerFrameState, Float, Float64, LazyFrameState, OpIndex,
    OptionalOpIndex, OptionalV, ShadowyOpIndex, Simd128, Simd256, Tuple, Untagged, V, Word, Word32, Word64, Word64Pair,
};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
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
    DeoptimizeIfOp, DeoptimizeOp, DidntThrowOp, DoubleArrayMinMaxOp, DoubleArrayMinMaxOpKind, EffectHandler,
    EnsureWritableFastElementsOp, ExternConvertAnyOp, FastApiCallOp, FastApiCallParameters, FindOrderedHashEntryOp,
    FindOrderedHashEntryOpKind, Float64SameValueOp, FloatBinopOp, FloatBinopOpKind, FloatIsOp, FloatUnaryOp,
    FloatUnaryOpKind, FrameConstantOp, FrameConstantOpKind, FrameStateOp, GenericBinopOp, GenericBinopOpKind,
    GenericUnopOp, GenericUnopOpKind, GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, GotoOp,
    IsNullOp, IsRootConstantOp, JSStackCheckOp, JSStackCheckOpKind, LaneKind, LoadDataViewElementOp,
    LoadDictionaryFieldOp, LoadExternalPointerOp, LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOpKind,
    LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp,
    MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp, MemoryCopyOp, MemoryFillOp,
    NewArgumentsElementsOp, NewArrayOp, NewArrayOpKind, NewConsStringOp, NullOp, NumericKind, ObjectIsNumericValueOp,
    ObjectIsOp, ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, Opcode, Operation, OperationT, OsrValueOp,
    OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, OverflowCheckedUnaryOp, OverflowCheckedUnaryOpKind,
    ParameterOp, PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp, ProjectionOp, RetainOp,
    ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SameValueOpMode, SelectOp,
    SelectOpImplementation, SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, ShiftOpKind,
    Simd128BinopOp, Simd128BinopOpKind, Simd128ConstantOp, Simd128ExtractLaneOp, Simd128ExtractLaneOpKind,
    Simd128LaneMemoryOp, Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOp, Simd128LoadPairDeinterleaveOpKind,
    Simd128LoadTransformOp, Simd128LoadTransformOpTransformKind, Simd128MoveLaneOp, Simd128ReduceOp,
    Simd128ReduceOpKind, Simd128ReplaceLaneOp, Simd128ReplaceLaneOpKind, Simd128ShiftOp, Simd128ShiftOpKind,
    Simd128ShuffleOp, Simd128ShuffleOpKind, Simd128SplatOp, Simd128SplatOpKind, Simd128TernaryOp, Simd128TernaryOpKind,
    Simd128TestOp, Simd128TestOpKind, Simd128UnaryOp, Simd128UnaryOpKind, Simd256BinopOp, Simd256BinopOpKind,
    Simd256ConstantOp, Simd256Extract128LaneOp, Simd256LoadTransformOp, Simd256LoadTransformOpTransformKind,
    Simd256ShiftOp, Simd256ShiftOpKind, Simd256ShufdOp, Simd256ShufpsOp, Simd256SplatOp, Simd256SplatOpKind,
    Simd256TernaryOp, Simd256TernaryOpKind, Simd256UnaryOp, Simd256UnaryOpKind, Simd256UnpackOp, Simd256UnpackOpKind,
    SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp, StoreDataViewElementOp, StoreMessageOp,
    StoreOp, StoreTypedElementOp, StringAsWtf16Op, StringAtOp, StringAtOpKind, StringComparisonOp,
    StringComparisonOpKind, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp,
    StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp, StringSliceOp,
    StringSubstringOp, StringToCaseIntlOp, StringToCaseIntlOpKind, StructAtomicRMWOp, StructGetOp, StructSetOp,
    StructSetOpKind, SupportedOperations, SwitchOp, SwitchOpCase, TSCallDescriptor, TaggedBitcastOp,
    TaggedBitcastOpKind, TailCallOp, ToNumberOrNumericOp, TransitionAndStoreArrayElementOp,
    TransitionAndStoreArrayElementOpKind, TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp,
    TruncateJSPrimitiveToUntaggedOp, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOpKind,
    TypedArrayLengthOp, UnreachableOp, WasmAllocateArrayOp, WasmAllocateStructOp, WasmFXArgBufferOp,
    WasmIncCoverageCounterOp, WasmRefFuncOp, WasmStackCheckOp, WasmTrapOp, WasmTypeAnnotationOp, WasmTypeCastOp,
    WasmTypeCheckOp, WeakCollectionGetOp, Word32PairBinopOp, Word32PairBinopOpKind, Word64Add3Op,
    Word64AddSub128BinopOp, Word64AddSub128BinopOpKind, Word64MulWideOp, Word64MulWideOpKind,
    WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOpKind, WordBinopOp, WordBinopOpKind, WordUnaryOp,
    WordUnaryOpKind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAbortCSADcheckContinuation_2, ReduceAllocateContinuation_2, ReduceAnyConvertExternContinuation_2,
    ReduceArgumentsLengthContinuation_2, ReduceArrayAtomicRMWContinuation_2, ReduceArrayGetContinuation_2,
    ReduceArrayLengthContinuation_2, ReduceArraySetContinuation_2, ReduceAssertNotNullContinuation_2,
    ReduceAssumeMapContinuation_2, ReduceAtomicRMWContinuation_2, ReduceAtomicWord32PairContinuation_2,
    ReduceBigIntBinopContinuation_2, ReduceBigIntComparisonContinuation_2, ReduceBigIntUnaryContinuation_2,
    ReduceBitcastWord32PairToFloat64Continuation_2, ReduceBranchContinuation_2, ReduceCallContinuation_2,
    ReduceChangeContinuation_2, ReduceChangeOrDeoptContinuation_2, ReduceCheckEqualsInternalizedStringContinuation_2,
    ReduceCheckHomomorphicContinuation_2, ReduceCheckMaglevTypeContinuation_2, ReduceCheckMapsContinuation_2,
    ReduceCheckTurboshaftTypeOfContinuation_2, ReduceCheckedClosureContinuation_2, ReduceCommentContinuation_2,
    ReduceCompareMapsContinuation_2, ReduceComparisonContinuation_2, ReduceConstantContinuation_2,
    ReduceConvertContinuation_2, ReduceConvertJSPrimitiveToObjectContinuation_2,
    ReduceConvertJSPrimitiveToUntaggedContinuation_2, ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2,
    ReduceConvertUntaggedToJSPrimitiveContinuation_2, ReduceConvertWordToSmiOrDeoptContinuation_2,
    ReduceDeadContinuation_2, ReduceDebugBreakContinuation_2, ReduceDebugPrintContinuation_2,
    ReduceDeoptimizeContinuation_2, ReduceDeoptimizeIfContinuation_2, ReduceDoubleArrayMinMaxContinuation_2,
    ReduceEnsureWritableFastElementsContinuation_2, ReduceExternConvertAnyContinuation_2,
    ReduceFastApiCallContinuation_2, ReduceFindOrderedHashEntryContinuation_2, ReduceFloat64SameValueContinuation_2,
    ReduceFloatBinopContinuation_2, ReduceFloatIsContinuation_2, ReduceFloatUnaryContinuation_2,
    ReduceFrameConstantContinuation_2, ReduceGenericBinopContinuation_2, ReduceGenericUnopContinuation_2,
    ReduceGetContinuationPreservedEmbedderDataContinuation_2, ReduceGlobalGetContinuation_2,
    ReduceGlobalSetContinuation_2, ReduceGotoContinuation_2, ReduceIsNullContinuation_2,
    ReduceIsRootConstantContinuation_2, ReduceJSStackCheckContinuation_2, ReduceLoadContinuation_2,
    ReduceLoadDataViewElementContinuation_2, ReduceLoadDictionaryFieldContinuation_2,
    ReduceLoadExternalPointerContinuation_2, ReduceLoadFieldByIndexContinuation_2, ReduceLoadMessageContinuation_2,
    ReduceLoadRootRegisterContinuation_2, ReduceLoadStackArgumentContinuation_2, ReduceLoadStackPointerContinuation_2,
    ReduceLoadTrustedPointerContinuation_2, ReduceLoadTypedElementContinuation_2,
    ReduceMajorGCForCompilerTestingContinuation_2, ReduceMaybeGrowFastElementsContinuation_2,
    ReduceMemoryBarrierContinuation_2, ReduceMemoryCopyContinuation_2, ReduceMemoryFillContinuation_2,
    ReduceNewArgumentsElementsContinuation_2, ReduceNewArrayContinuation_2, ReduceNewConsStringContinuation_2,
    ReduceNullContinuation_2, ReduceObjectIsContinuation_2, ReduceObjectIsNumericValueContinuation_2,
    ReduceOsrValueContinuation_2, ReduceOverflowCheckedBinopContinuation_2, ReduceOverflowCheckedUnaryContinuation_2,
    ReduceParameterContinuation_2, ReducePauseContinuation_2, ReducePendingLoopPhiContinuation_2,
    ReducePhiContinuation_2, ReducePrepareForLoopContinuation_2, ReduceProcessWasmArgumentContinuation_2,
    ReduceProjectionContinuation_2, ReduceRetainContinuation_2, ReduceReturnContinuation_2,
    ReduceRootConstantContinuation_2, ReduceRuntimeAbortContinuation_2, ReduceSameValueContinuation_2,
    ReduceSelectContinuation_2, ReduceSetContinuationPreservedEmbedderDataContinuation_2,
    ReduceSetStackPointerContinuation_2, ReduceShiftContinuation_2, ReduceSimd128BinopContinuation_2,
    ReduceSimd128ConstantContinuation_2, ReduceSimd128ExtractLaneContinuation_2, ReduceSimd128LaneMemoryContinuation_2,
    ReduceSimd128LoadPairDeinterleaveContinuation_2, ReduceSimd128LoadTransformContinuation_2,
    ReduceSimd128MoveLaneContinuation_2, ReduceSimd128ReduceContinuation_2, ReduceSimd128ReplaceLaneContinuation_2,
    ReduceSimd128ShiftContinuation_2, ReduceSimd128ShuffleContinuation_2, ReduceSimd128SplatContinuation_2,
    ReduceSimd128TernaryContinuation_2, ReduceSimd128TestContinuation_2, ReduceSimd128UnaryContinuation_2,
    ReduceSimd256BinopContinuation_2, ReduceSimd256ConstantContinuation_2, ReduceSimd256Extract128LaneContinuation_2,
    ReduceSimd256LoadTransformContinuation_2, ReduceSimd256ShiftContinuation_2, ReduceSimd256ShufdContinuation_2,
    ReduceSimd256ShufpsContinuation_2, ReduceSimd256SplatContinuation_2, ReduceSimd256TernaryContinuation_2,
    ReduceSimd256UnaryContinuation_2, ReduceSimd256UnpackContinuation_2, ReduceSimdPack128To256Continuation_2,
    ReduceStackPointerGreaterThanContinuation_2, ReduceStackSlotContinuation_2, ReduceStaticAssertContinuation_2,
    ReduceStoreContinuation_2, ReduceStoreDataViewElementContinuation_2, ReduceStoreMessageContinuation_2,
    ReduceStoreTypedElementContinuation_2, ReduceStringAsWtf16Continuation_2, ReduceStringAtContinuation_2,
    ReduceStringComparisonContinuation_2, ReduceStringConcatContinuation_2, ReduceStringFromCodePointAtContinuation_2,
    ReduceStringIndexOfContinuation_2, ReduceStringLengthContinuation_2, ReduceStringLocaleCompareIntlContinuation_2,
    ReduceStringOrOddballStrictEqualContinuation_2, ReduceStringPrepareForGetCodeUnitContinuation_2,
    ReduceStringSliceContinuation_2, ReduceStringSubstringContinuation_2, ReduceStringToCaseIntlContinuation_2,
    ReduceStructAtomicRMWContinuation_2, ReduceStructGetContinuation_2, ReduceStructSetContinuation_2,
    ReduceSwitchContinuation_2, ReduceTaggedBitcastContinuation_2, ReduceTailCallContinuation_2,
    ReduceToNumberOrNumericContinuation_2, ReduceTransitionAndStoreArrayElementContinuation_2,
    ReduceTransitionElementsKindContinuation_2, ReduceTransitionElementsKindOrCheckMapContinuation_2,
    ReduceTrapIfContinuation_2, ReduceTruncateJSPrimitiveToUntaggedContinuation_2,
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2, ReduceTryChangeContinuation_2,
    ReduceTypedArrayLengthContinuation_2, ReduceUnreachableContinuation_2, ReduceWasmAllocateArrayContinuation_2,
    ReduceWasmAllocateStructContinuation_2, ReduceWasmFXArgBufferContinuation_2,
    ReduceWasmIncCoverageCounterContinuation_2, ReduceWasmRefFuncContinuation_2, ReduceWasmStackCheckContinuation_2,
    ReduceWasmTrapContinuation_2, ReduceWasmTypeAnnotationContinuation_2, ReduceWasmTypeCastContinuation_2,
    ReduceWasmTypeCheckContinuation_2, ReduceWeakCollectionGetContinuation_2, ReduceWord32PairBinopContinuation_2,
    ReduceWord64Add3Continuation_2, ReduceWord64AddSub128BinopContinuation_2, ReduceWord64MulWideContinuation_2,
    ReduceWordBinopContinuation_2, ReduceWordBinopDeoptOnOverflowContinuation_2, ReduceWordUnaryContinuation_2,
    UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::objects::oddball::Boolean;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::{JSPrimitive, MaybeObject, Union3};
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::wasm::wasm_objects::{WasmCustomMap, WasmNull, WasmStruct, WasmTrustedInstanceData};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;

impl rt::Destroy for ScopedVar<HeapObject, AssemblerMachineLoweringReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVar<HeapObject, AssemblerMachineLoweringReducer>) {
        ScopedVar::<HeapObject, AssemblerMachineLoweringReducer>::destroy::<
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(this)
    }
}

impl rt::Destroy for ScopedVar<Map, AssemblerMachineLoweringReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVar<Map, AssemblerMachineLoweringReducer>) {
        ScopedVar::<Map, AssemblerMachineLoweringReducer>::destroy::<
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(this)
    }
}

impl rt::Destroy for ScopedVar<Object, AssemblerMachineLoweringReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVar<Object, AssemblerMachineLoweringReducer>) {
        ScopedVar::<Object, AssemblerMachineLoweringReducer>::destroy::<
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(this)
    }
}

impl rt::Destroy for ScopedVar<String, AssemblerMachineLoweringReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVar<String, AssemblerMachineLoweringReducer>) {
        ScopedVar::<String, AssemblerMachineLoweringReducer>::destroy::<
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(this)
    }
}

impl rt::Destroy for ScopedVar<Float64, AssemblerMachineLoweringReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVar<Float64, AssemblerMachineLoweringReducer>) {
        ScopedVar::<Float64, AssemblerMachineLoweringReducer>::destroy::<
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(this)
    }
}

impl rt::Destroy for ScopedVar<Word32, AssemblerMachineLoweringReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVar<Word32, AssemblerMachineLoweringReducer>) {
        ScopedVar::<Word32, AssemblerMachineLoweringReducer>::destroy::<
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(this)
    }
}

impl rt::Destroy for ScopedVar<Word32, AssemblerVariableReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVar<Word32, AssemblerVariableReducer>) {
        ScopedVar::<Word32, AssemblerVariableReducer>::destroy::<
            EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
        >(this)
    }
}

impl rt::Destroy for ScopedVar<Word64, AssemblerMachineLoweringReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVar<Word64, AssemblerMachineLoweringReducer>) {
        ScopedVar::<Word64, AssemblerMachineLoweringReducer>::destroy::<
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(this)
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBranchEliminationReducerMachineOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerBranchEliminationReducerMachineOptimizationReducer
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBranchEliminationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBranchEliminationReducer
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerDeadCodeEliminationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerDeadCodeEliminationReducer
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerDuplicationOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerDuplicationOptimizationReducer
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerInstructionSelectionNormalizationReducerGraphVisitor {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerInstructionSelectionNormalizationReducerGraphVisitor
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLateLoadEliminationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerLateLoadEliminationReducer
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLoadStoreSimplificationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerLoadStoreSimplificationReducer
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_word32_pair_assembler(
        this: *mut Self,
        args: V<Word64>,
        args_2: OptionalV<Word64>,
        args_3: OptionalV<Word32>,
        args_4: OptionalV<Word32>,
        args_5: OptionalV<Word32>,
        args_6: OptionalV<Word32>,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        let new_idx = ReduceAtomicWord32PairContinuation_2::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor,
        >::new(this as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor)
        .reduce_word64(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        let op = Graph::get_mut(AssemblerLoadStoreSimplificationReducer::output_graph(Self::asm(this)), new_idx)
            as *const Operation;
        Self::wrap_in_tuple_if_needed::<AtomicWord32PairOp, AssemblerLoadStoreSimplificationReducer, List1GraphEmitter>(
            this,
            Operation::cast::<AtomicWord32PairOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceLoopPeelingReducerGraphVisitor> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLoopPeelingReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerLoopPeelingReducer
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerMachineLoweringReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerMachineLoweringReducer
    }

    #[inline]
    pub unsafe fn reduce_operation_assume_map_assembler(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        let new_idx = ReduceAssumeMapContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            this as *mut AssemblerOpInterfaceMachineLoweringReducer,
        )
        .reduce_heap_object(args, args_2);
        let op =
            Graph::get_mut(AssemblerMachineLoweringReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<AssumeMapOp, AssemblerMachineLoweringReducer, List1GraphEmitter>(
            this,
            Operation::cast::<AssumeMapOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_retain_assembler(this: *mut Self, args: V<Object>) -> OpIndex {
        let new_idx = ReduceRetainContinuation_2::<AssemblerOpInterfaceMachineLoweringReducer>::new(
            this as *mut AssemblerOpInterfaceMachineLoweringReducer,
        )
        .reduce_object(args);
        let op =
            Graph::get_mut(AssemblerMachineLoweringReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<RetainOp, AssemblerMachineLoweringReducer, List1GraphEmitter>(
            this,
            Operation::cast::<RetainOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerMachineOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerMachineOptimizationReducer
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerSelectLoweringReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerSelectLoweringReducer
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerStoreStoreEliminationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerStoreStoreEliminationReducer
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoadEliminationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerWasmLoadEliminationReducer
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer> {
    #[inline]
    pub unsafe fn asm(
        this: *mut Self,
    ) -> *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_transform_assembler(
        this: *mut Self,
        args: V<Word64>,
        args_2: V<Word64>,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        let new_idx = ReduceSimd128LoadTransformContinuation_2::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >::new(
            this as *mut AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        )
        .reduce_word64(args, args_2, args_3, args_4, args_5);
        let op = Graph::get_mut(
            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::output_graph(Self::asm(
                this,
            )),
            new_idx,
        ) as *const Operation;
        Self::wrap_in_tuple_if_needed::<
            Simd128LoadTransformOp,
            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            List1GraphEmitter,
        >(this, Operation::cast::<Simd128LoadTransformOp>(op), V::<Any>::from_op_index(new_idx))
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_ternary_assembler(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Simd128>,
        args_3: V<Simd128>,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd128TernaryContinuation_2::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >::new(
            this as *mut AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        )
        .reduce_simd128(args, args_2, args_3, args_4);
        let op = Graph::get_mut(
            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::output_graph(Self::asm(
                this,
            )),
            new_idx,
        ) as *const Operation;
        Self::wrap_in_tuple_if_needed::<
            Simd128TernaryOp,
            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            List1GraphEmitter,
        >(this, Operation::cast::<Simd128TernaryOp>(op), V::<Any>::from_op_index(new_idx))
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_mul_wide_assembler(
        this: *mut Self,
        args: V<Word64>,
        args_2: V<Word64>,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        let new_idx = ReduceWord64MulWideContinuation_2::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >::new(
            this as *mut AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        )
        .reduce_word64(args, args_2, args_3);
        let op = Graph::get_mut(
            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::output_graph(Self::asm(
                this,
            )),
            new_idx,
        ) as *const Operation;
        Self::wrap_in_tuple_if_needed::<
            Word64MulWideOp,
            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            List1GraphEmitter,
        >(this, Operation::cast::<Word64MulWideOp>(op), V::<Any>::from_op_index(new_idx))
        .base
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLoadStoreSimplificationReducer_2 {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerLoadStoreSimplificationReducer_2
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceVariableReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerVariableReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerVariableReducer
    }

    #[inline]
    pub unsafe fn reduce_operation_assert_not_null_assembler(
        this: *mut Self,
        args: V<Object>,
        args_2: OptionalV<EagerFrameState>,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        let new_idx = ReduceAssertNotNullContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_object(args, args_2, args_3, args_4);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<AssertNotNullOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<AssertNotNullOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_comparison_assembler(
        this: *mut Self,
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        let new_idx = ReduceBigIntComparisonContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_bigint(args, args_2, args_3);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<BigIntComparisonOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<BigIntComparisonOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged_assembler(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        let new_idx = ReduceConvertJSPrimitiveToUntaggedContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_js_primitive(args, args_2, args_3);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ConvertJSPrimitiveToUntaggedOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<ConvertJSPrimitiveToUntaggedOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_find_ordered_hash_entry_assembler(
        this: *mut Self,
        args: V<Object>,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        let new_idx = ReduceFindOrderedHashEntryContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_object(args, args_2, args_3);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<FindOrderedHashEntryOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<FindOrderedHashEntryOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_global_set_assembler(
        this: *mut Self,
        args: V<WasmTrustedInstanceData>,
        args_2: V<Any>,
        args_3: *const WasmGlobal,
    ) -> OpIndex {
        let new_idx = ReduceGlobalSetContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_wasm_trusted_instance_data(args, args_2, args_3);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<GlobalSetOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<GlobalSetOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_is_null_assembler(this: *mut Self, args: V<Object>, args_2: ValueType) -> OpIndex {
        let new_idx = ReduceIsNullContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_object(args, args_2);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<IsNullOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<IsNullOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_js_stack_check_assembler(
        this: *mut Self,
        args: V<Context>,
        args_2: OptionalV<LazyFrameState>,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        let new_idx = ReduceJSStackCheckContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_context(args, args_2, args_3);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<JSStackCheckOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<JSStackCheckOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_extract_lane_assembler(
        this: *mut Self,
        args: V<Simd128>,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        let new_idx = ReduceSimd128ExtractLaneContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_simd128(args, args_2, args_3);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128ExtractLaneOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<Simd128ExtractLaneOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_binop_assembler(
        this: *mut Self,
        args: V<Simd256>,
        args_2: V<Simd256>,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd256BinopContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_simd256(args, args_2, args_3);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd256BinopOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<Simd256BinopOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_length_assembler(this: *mut Self, args: V<String>) -> OpIndex {
        let new_idx = ReduceStringLengthContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_string(args);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StringLengthOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<StringLengthOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_get_assembler(
        this: *mut Self,
        args: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        args_2: OptionalV<EagerFrameState>,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional<u8>,
    ) -> OpIndex {
        let new_idx = ReduceStructGetContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_wasm_struct(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StructGetOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<StructGetOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_set_assembler(
        this: *mut Self,
        args: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        args_2: V<Any>,
        args_3: OptionalV<EagerFrameState>,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> OpIndex {
        let new_idx = ReduceStructSetContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_wasm_struct(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StructSetOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<StructSetOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_allocate_struct_assembler(
        this: *mut Self,
        args: V<Map>,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        let new_idx = ReduceWasmAllocateStructContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_map(args, args_2, args_3);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WasmAllocateStructOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<WasmAllocateStructOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_cast_assembler(
        this: *mut Self,
        args: V<Object>,
        args_2: OptionalV<Map>,
        args_3: OptionalV<EagerFrameState>,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        let new_idx = ReduceWasmTypeCastContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_object(args, args_2, args_3, args_4);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WasmTypeCastOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<WasmTypeCastOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_check_assembler(
        this: *mut Self,
        args: V<Object>,
        args_2: OptionalV<Map>,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        let new_idx = ReduceWasmTypeCheckContinuation_2::<AssemblerOpInterfaceVariableReducer>::new(
            this as *mut AssemblerOpInterfaceVariableReducer,
        )
        .reduce_object(args, args_2, args_3);
        let op = Graph::get_mut(AssemblerVariableReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WasmTypeCheckOp, AssemblerVariableReducer, List1_3>(
            this,
            Operation::cast::<WasmTypeCheckOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }
}

impl EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerValueNumberingReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerValueNumberingReducer
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin_assembler_value_numbering_reducer(this: *mut Self) -> V<Object> {
        // catch_block_begin have a single output, so they never have projections,
        // but additionally split-edge can transform CatchBlockBeginOp into PhiOp,
        // which means that there is no guarantee here that Next::catch_block_begin is
        // indeed a catch_block_begin (which means that the .Cast<> of the generic
        // ReduceOperation could fail on catch_block_begin).
        V::from_op_index(
            ValueNumberingReducer::<AssemblerOpInterfaceValueNumberingReducer>::reduce_catch_block_begin_2(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_abort_csa_dcheck_assembler(this: *mut Self, args: OpIndex) -> OpIndex {
        let new_idx = ReduceAbortCSADcheckContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<AbortCSADcheckOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<AbortCSADcheckOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_allocate_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        let new_idx =
            ReduceAllocateContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<AllocateOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<AllocateOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_any_convert_extern_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: SharedFlag,
        args_3: bool,
    ) -> OpIndex {
        let new_idx = ReduceAnyConvertExternContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<AnyConvertExternOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<AnyConvertExternOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_arguments_length_assembler(
        this: *mut Self,
        args: ArgumentsLengthOpKind,
        args_2: i32,
    ) -> OpIndex {
        let new_idx = ReduceArgumentsLengthContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ArgumentsLengthOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ArgumentsLengthOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_array_atomic_rmw_assembler(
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
        let new_idx = ReduceArrayAtomicRMWContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ArrayAtomicRMWOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ArrayAtomicRMWOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_array_get_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional<u8>,
        args_6: SharedFlag,
    ) -> OpIndex {
        let new_idx =
            ReduceArrayGetContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4, args_5, args_6);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ArrayGetOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ArrayGetOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_array_length_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex {
        let new_idx =
            ReduceArrayLengthContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ArrayLengthOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ArrayLengthOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_array_set_assembler(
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
        let new_idx =
            ReduceArraySetContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ArraySetOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ArraySetOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_assert_not_null_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        let new_idx = ReduceAssertNotNullContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<AssertNotNullOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<AssertNotNullOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_assume_map_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        let new_idx =
            ReduceAssumeMapContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<AssumeMapOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<AssumeMapOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_rmw_assembler(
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
        let new_idx =
            ReduceAtomicRMWContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<AtomicRMWOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<AtomicRMWOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_word32_pair_assembler_value_numbering_reducer(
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
        let new_idx = ReduceAtomicWord32PairContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<AtomicWord32PairOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<AtomicWord32PairOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_binop_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        let new_idx =
            ReduceBigIntBinopContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<BigIntBinopOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<BigIntBinopOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_comparison_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        let new_idx = ReduceBigIntComparisonContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<BigIntComparisonOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<BigIntComparisonOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_unary_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: BigIntUnaryOpKind,
    ) -> OpIndex {
        let new_idx =
            ReduceBigIntUnaryContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<BigIntUnaryOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<BigIntUnaryOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_bitcast_word32_pair_to_float64_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceBitcastWord32PairToFloat64Continuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<BitcastWord32PairToFloat64Op, AssemblerValueNumberingReducer, List1GraphEmitter>(this, Operation::cast::<BitcastWord32PairToFloat64Op>(op), V::<Any>::from_op_index(new_idx)).base
    }

    #[inline]
    pub unsafe fn reduce_operation_branch_assembler_value_numbering_reducer(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let new_idx =
            ReduceBranchContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<BranchOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<BranchOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_call_assembler_value_numbering_reducer(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let new_idx =
            ReduceCallContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        // Operations that can throw are lowered to an Op+DidntThrow, and what we
        // get from Next::reduce is the DidntThrow.
        Self::wrap_in_tuple_if_needed::<DidntThrowOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DidntThrowOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_change_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReduceChangeContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ChangeOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ChangeOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_change_or_deopt_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        let new_idx = ReduceChangeOrDeoptContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ChangeOrDeoptOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ChangeOrDeoptOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_check_equals_internalized_string_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceCheckEqualsInternalizedStringContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<
            CheckEqualsInternalizedStringOp,
            AssemblerValueNumberingReducer,
            List1GraphEmitter,
        >(this, Operation::cast::<CheckEqualsInternalizedStringOp>(op), V::<Any>::from_op_index(new_idx))
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_check_homomorphic_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        let new_idx = ReduceCheckHomomorphicContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<CheckHomomorphicOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<CheckHomomorphicOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maglev_type_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: NodeType,
    ) -> OpIndex {
        let new_idx = ReduceCheckMaglevTypeContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<CheckMaglevTypeOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<CheckMaglevTypeOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maps_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        let new_idx =
            ReduceCheckMapsContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4, args_5, args_6);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<CheckMapsOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<CheckMapsOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_check_turboshaft_type_of_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        let new_idx = ReduceCheckTurboshaftTypeOfContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<CheckTurboshaftTypeOfOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<CheckTurboshaftTypeOfOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_checked_closure_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        let new_idx = ReduceCheckedClosureContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<CheckedClosureOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<CheckedClosureOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_comment_assembler_value_numbering_reducer(
        this: *mut Self,
        args: *const i8,
    ) -> OpIndex {
        let new_idx =
            ReduceCommentContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<CommentOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<CommentOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_compare_maps_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        let new_idx =
            ReduceCompareMapsContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<CompareMapsOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<CompareMapsOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_comparison_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReduceComparisonContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ComparisonOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ComparisonOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_constant_assembler_value_numbering_reducer(
        this: *mut Self,
        args: ConstantOpKind,
        args_2: ConstantOpStorage,
    ) -> OpIndex {
        let new_idx =
            ReduceConstantContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ConstantOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ConstantOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        let new_idx =
            ReduceConvertContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ConvertOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ConvertOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_object_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        let new_idx = ReduceConvertJSPrimitiveToObjectContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ConvertJSPrimitiveToObjectOp, AssemblerValueNumberingReducer, List1GraphEmitter>(this, Operation::cast::<ConvertJSPrimitiveToObjectOp>(op), V::<Any>::from_op_index(new_idx)).base
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        let new_idx = ReduceConvertJSPrimitiveToUntaggedContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ConvertJSPrimitiveToUntaggedOp, AssemblerValueNumberingReducer, List1GraphEmitter>(this, Operation::cast::<ConvertJSPrimitiveToUntaggedOp>(op), V::<Any>::from_op_index(new_idx)).base
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged_or_deopt_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        let new_idx = ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<
            ConvertJSPrimitiveToUntaggedOrDeoptOp,
            AssemblerValueNumberingReducer,
            List1GraphEmitter,
        >(this, Operation::cast::<ConvertJSPrimitiveToUntaggedOrDeoptOp>(op), V::<Any>::from_op_index(new_idx))
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        let new_idx = ReduceConvertUntaggedToJSPrimitiveContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ConvertUntaggedToJSPrimitiveOp, AssemblerValueNumberingReducer, List1GraphEmitter>(this, Operation::cast::<ConvertUntaggedToJSPrimitiveOp>(op), V::<Any>::from_op_index(new_idx)).base
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_word_to_smi_or_deopt_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        let new_idx = ReduceConvertWordToSmiOrDeoptContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ConvertWordToSmiOrDeoptOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ConvertWordToSmiOrDeoptOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_dead_assembler(this: *mut Self) -> OpIndex {
        let new_idx =
            ReduceDeadContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce();
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<DeadOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DeadOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_break_assembler(this: *mut Self) -> OpIndex {
        let new_idx =
            ReduceDebugBreakContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce();
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<DebugBreakOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DebugBreakOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_print_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReduceDebugPrintContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<DebugPrintOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DebugPrintOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        let new_idx =
            ReduceDeoptimizeContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<DeoptimizeOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DeoptimizeOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize_if_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        let new_idx = ReduceDeoptimizeIfContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<DeoptimizeIfOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DeoptimizeIfOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_double_array_min_max_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        let new_idx = ReduceDoubleArrayMinMaxContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<DoubleArrayMinMaxOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DoubleArrayMinMaxOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_ensure_writable_fast_elements_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceEnsureWritableFastElementsContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<EnsureWritableFastElementsOp, AssemblerValueNumberingReducer, List1GraphEmitter>(this, Operation::cast::<EnsureWritableFastElementsOp>(op), V::<Any>::from_op_index(new_idx)).base
    }

    #[inline]
    pub unsafe fn reduce_operation_extern_convert_any_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: bool,
    ) -> OpIndex {
        let new_idx = ReduceExternConvertAnyContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ExternConvertAnyOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ExternConvertAnyOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_fast_api_call_assembler(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        let new_idx =
            ReduceFastApiCallContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4, args_5, args_6);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        // Operations that can throw are lowered to an Op+DidntThrow, and what we
        // get from Next::reduce is the DidntThrow.
        Self::wrap_in_tuple_if_needed::<DidntThrowOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DidntThrowOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_find_ordered_hash_entry_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        let new_idx = ReduceFindOrderedHashEntryContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<FindOrderedHashEntryOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<FindOrderedHashEntryOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_float64_same_value_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceFloat64SameValueContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Float64SameValueOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Float64SameValueOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_float_binop_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReduceFloatBinopContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<FloatBinopOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<FloatBinopOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_float_is_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReduceFloatIsContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<FloatIsOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<FloatIsOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_float_unary_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReduceFloatUnaryContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<FloatUnaryOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<FloatUnaryOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_constant_assembler_value_numbering_reducer(
        this: *mut Self,
        args: FrameConstantOpKind,
    ) -> OpIndex {
        let new_idx = ReduceFrameConstantContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<FrameConstantOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<FrameConstantOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_binop_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        let new_idx = ReduceGenericBinopContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        // Operations that can throw are lowered to an Op+DidntThrow, and what we
        // get from Next::reduce is the DidntThrow.
        Self::wrap_in_tuple_if_needed::<DidntThrowOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DidntThrowOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_unop_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let new_idx =
            ReduceGenericUnopContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        // Operations that can throw are lowered to an Op+DidntThrow, and what we
        // get from Next::reduce is the DidntThrow.
        Self::wrap_in_tuple_if_needed::<DidntThrowOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DidntThrowOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_get_continuation_preserved_embedder_data_assembler(this: *mut Self) -> OpIndex {
        let new_idx = ReduceGetContinuationPreservedEmbedderDataContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce();
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<
            GetContinuationPreservedEmbedderDataOp,
            AssemblerValueNumberingReducer,
            List1GraphEmitter,
        >(this, Operation::cast::<GetContinuationPreservedEmbedderDataOp>(op), V::<Any>::from_op_index(new_idx))
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_global_get_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: *const WasmGlobal,
    ) -> OpIndex {
        let new_idx =
            ReduceGlobalGetContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<GlobalGetOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<GlobalGetOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_global_set_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const WasmGlobal,
    ) -> OpIndex {
        let new_idx =
            ReduceGlobalSetContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<GlobalSetOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<GlobalSetOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_goto_assembler_value_numbering_reducer(
        this: *mut Self,
        args: *mut Block,
        args_2: bool,
    ) -> OpIndex {
        let new_idx =
            ReduceGotoContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<GotoOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<GotoOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_is_null_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex {
        let new_idx =
            ReduceIsNullContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<IsNullOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<IsNullOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_is_root_constant_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: RootIndex,
    ) -> OpIndex {
        let new_idx = ReduceIsRootConstantContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<IsRootConstantOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<IsRootConstantOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_js_stack_check_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        let new_idx = ReduceJSStackCheckContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<JSStackCheckOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<JSStackCheckOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        let new_idx =
            ReduceLoadContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<LoadOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<LoadOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_data_view_element_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        let new_idx = ReduceLoadDataViewElementContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<LoadDataViewElementOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<LoadDataViewElementOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_dictionary_field_assembler(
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
        let new_idx = ReduceLoadDictionaryFieldContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        // Operations that can throw are lowered to an Op+DidntThrow, and what we
        // get from Next::reduce is the DidntThrow.
        Self::wrap_in_tuple_if_needed::<DidntThrowOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DidntThrowOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: CppHeapPointerTagRange,
    ) -> OpIndex {
        let new_idx = ReduceLoadExternalPointerContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<LoadExternalPointerOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<LoadExternalPointerOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_field_by_index_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceLoadFieldByIndexContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<LoadFieldByIndexOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<LoadFieldByIndexOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_message_assembler(this: *mut Self, args: OpIndex) -> OpIndex {
        let new_idx =
            ReduceLoadMessageContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<LoadMessageOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<LoadMessageOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_root_register_assembler_value_numbering_reducer(this: *mut Self) -> OpIndex {
        let new_idx = ReduceLoadRootRegisterContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce();
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<LoadRootRegisterOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<LoadRootRegisterOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_argument_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceLoadStackArgumentContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<LoadStackArgumentOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<LoadStackArgumentOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_pointer_assembler(this: *mut Self) -> OpIndex {
        let new_idx = ReduceLoadStackPointerContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce();
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<LoadStackPointerOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<LoadStackPointerOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_trusted_pointer_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        let new_idx = ReduceLoadTrustedPointerContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<LoadTrustedPointerOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<LoadTrustedPointerOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_typed_element_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        let new_idx = ReduceLoadTypedElementContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<LoadTypedElementOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<LoadTypedElementOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing_assembler(this: *mut Self) -> OpIndex {
        let new_idx = ReduceMajorGCForCompilerTestingContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce();
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<MajorGCForCompilerTestingOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<MajorGCForCompilerTestingOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_maybe_grow_fast_elements_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        let new_idx = ReduceMaybeGrowFastElementsContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<MaybeGrowFastElementsOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<MaybeGrowFastElementsOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_barrier_assembler(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex {
        let new_idx = ReduceMemoryBarrierContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<MemoryBarrierOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<MemoryBarrierOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_copy_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let new_idx =
            ReduceMemoryCopyContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<MemoryCopyOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<MemoryCopyOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_fill_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let new_idx =
            ReduceMemoryFillContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<MemoryFillOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<MemoryFillOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_new_arguments_elements_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        let new_idx = ReduceNewArgumentsElementsContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<NewArgumentsElementsOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<NewArgumentsElementsOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_new_array_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        let new_idx =
            ReduceNewArrayContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<NewArrayOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<NewArrayOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_new_cons_string_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceNewConsStringContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<NewConsStringOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<NewConsStringOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_null_assembler(this: *mut Self, args: ValueType) -> OpIndex {
        let new_idx =
            ReduceNullContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<NullOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<NullOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        let new_idx =
            ReduceObjectIsContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ObjectIsOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ObjectIsOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is_numeric_value_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let new_idx = ReduceObjectIsNumericValueContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ObjectIsNumericValueOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ObjectIsNumericValueOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_osr_value_assembler(this: *mut Self, args: i32) -> OpIndex {
        let new_idx =
            ReduceOsrValueContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<OsrValueOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<OsrValueOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_binop_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx = ReduceOverflowCheckedBinopContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<OverflowCheckedBinopOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<OverflowCheckedBinopOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_unary_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        let new_idx = ReduceOverflowCheckedUnaryContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<OverflowCheckedUnaryOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<OverflowCheckedUnaryOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_parameter_assembler_value_numbering_reducer(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        let new_idx =
            ReduceParameterContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce_emit_projection_reducer(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ParameterOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ParameterOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_pause_assembler(this: *mut Self) -> OpIndex {
        let new_idx =
            ReducePauseContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce();
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<PauseOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<PauseOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_pending_loop_phi_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx = ReducePendingLoopPhiContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<PendingLoopPhiOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<PendingLoopPhiOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_phi_assembler_value_numbering_reducer(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx = ReducePhiContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
            this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        )
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<PhiOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<PhiOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_prepare_for_loop_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: FeedbackSource,
    ) -> OpIndex {
        let new_idx = ReducePrepareForLoopContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<PrepareForLoopOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<PrepareForLoopOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_process_wasm_argument_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceProcessWasmArgumentContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ProcessWasmArgumentOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ProcessWasmArgumentOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_projection_assembler_value_numbering_reducer(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReduceProjectionContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce_emit_projection_reducer(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ProjectionOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ProjectionOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_retain_assembler_value_numbering_reducer(this: *mut Self, args: OpIndex) -> OpIndex {
        let new_idx =
            ReduceRetainContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<RetainOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<RetainOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_return_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
    ) -> OpIndex {
        let new_idx =
            ReduceReturnContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ReturnOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ReturnOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_root_constant_assembler(this: *mut Self, args: RootIndex) -> OpIndex {
        let new_idx = ReduceRootConstantContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<RootConstantOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<RootConstantOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_runtime_abort_assembler(this: *mut Self, args: AbortReason) -> OpIndex {
        let new_idx = ReduceRuntimeAbortContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<RuntimeAbortOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<RuntimeAbortOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_same_value_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        let new_idx =
            ReduceSameValueContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<SameValueOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<SameValueOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_select_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        let new_idx =
            ReduceSelectContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4, args_5, args_6);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<SelectOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<SelectOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_set_continuation_preserved_embedder_data_assembler(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceSetContinuationPreservedEmbedderDataContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<
            SetContinuationPreservedEmbedderDataOp,
            AssemblerValueNumberingReducer,
            List1GraphEmitter,
        >(this, Operation::cast::<SetContinuationPreservedEmbedderDataOp>(op), V::<Any>::from_op_index(new_idx))
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_set_stack_pointer_assembler(this: *mut Self, args: OpIndex) -> OpIndex {
        let new_idx = ReduceSetStackPointerContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<SetStackPointerOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<SetStackPointerOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_shift_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReduceShiftContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ShiftOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<ShiftOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_binop_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd128BinopContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128BinopOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128BinopOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_constant_u8(this: *mut Self, args: array<u8, 16>) -> OpIndex {
        let new_idx = ReduceSimd128ConstantContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128ConstantOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128ConstantOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_extract_lane_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        let new_idx = ReduceSimd128ExtractLaneContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128ExtractLaneOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128ExtractLaneOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_lane_memory_assembler(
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
        let new_idx = ReduceSimd128LaneMemoryContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128LaneMemoryOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128LaneMemoryOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_pair_deinterleave_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd128LoadPairDeinterleaveContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128LoadPairDeinterleaveOp, AssemblerValueNumberingReducer, List1GraphEmitter>(this, Operation::cast::<Simd128LoadPairDeinterleaveOp>(op), V::<Any>::from_op_index(new_idx)).base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_transform_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        let new_idx = ReduceSimd128LoadTransformContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128LoadTransformOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128LoadTransformOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_move_lane_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        let new_idx = ReduceSimd128MoveLaneContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128MoveLaneOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128MoveLaneOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_reduce_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ReduceOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd128ReduceContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128ReduceOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128ReduceOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_replace_lane_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        let new_idx = ReduceSimd128ReplaceLaneContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128ReplaceLaneOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128ReplaceLaneOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shift_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd128ShiftContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128ShiftOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128ShiftOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shuffle_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        let new_idx = ReduceSimd128ShuffleContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128ShuffleOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128ShuffleOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_splat_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128SplatOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd128SplatContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128SplatOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128SplatOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_ternary_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd128TernaryContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128TernaryOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128TernaryOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_test_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128TestOpKind,
    ) -> OpIndex {
        let new_idx =
            ReduceSimd128TestContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128TestOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128TestOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_unary_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128UnaryOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd128UnaryContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd128UnaryOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd128UnaryOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_binop_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd256BinopContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd256BinopOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd256BinopOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_constant_assembler(this: *mut Self, args: array<u8, 32>) -> OpIndex {
        let new_idx = ReduceSimd256ConstantContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd256ConstantOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd256ConstantOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_extract128_lane_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex {
        let new_idx = ReduceSimd256Extract128LaneContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd256Extract128LaneOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd256Extract128LaneOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_load_transform_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        let new_idx = ReduceSimd256LoadTransformContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd256LoadTransformOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd256LoadTransformOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shift_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd256ShiftContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd256ShiftOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd256ShiftOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shufd_assembler(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        let new_idx = ReduceSimd256ShufdContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd256ShufdOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd256ShufdOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shufps_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: u8,
    ) -> OpIndex {
        let new_idx = ReduceSimd256ShufpsContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd256ShufpsOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd256ShufpsOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_splat_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256SplatOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd256SplatContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd256SplatOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd256SplatOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_ternary_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd256TernaryContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd256TernaryOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd256TernaryOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_unary_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256UnaryOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd256UnaryContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd256UnaryOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd256UnaryOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_unpack_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex {
        let new_idx = ReduceSimd256UnpackContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Simd256UnpackOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Simd256UnpackOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd_pack128_to256_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceSimdPack128To256Continuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<SimdPack128To256Op, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<SimdPack128To256Op>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_pointer_greater_than_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: StackCheckKind,
    ) -> OpIndex {
        let new_idx = ReduceStackPointerGreaterThanContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StackPointerGreaterThanOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StackPointerGreaterThanOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_slot_assembler(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: bool,
    ) -> OpIndex {
        let new_idx =
            ReduceStackSlotContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StackSlotOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StackSlotOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_static_assert_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: *const i8,
    ) -> OpIndex {
        let new_idx = ReduceStaticAssertContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StaticAssertOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StaticAssertOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_store_assembler_value_numbering_reducer(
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
        let new_idx =
            ReduceStoreContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StoreOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StoreOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_store_data_view_element_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        let new_idx = ReduceStoreDataViewElementContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StoreDataViewElementOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StoreDataViewElementOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_store_message_assembler(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let new_idx = ReduceStoreMessageContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StoreMessageOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StoreMessageOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_store_typed_element_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        let new_idx = ReduceStoreTypedElementContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StoreTypedElementOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StoreTypedElementOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_as_wtf16_assembler(this: *mut Self, args: OpIndex) -> OpIndex {
        let new_idx = ReduceStringAsWtf16Continuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StringAsWtf16Op, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StringAsWtf16Op>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_at_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        let new_idx =
            ReduceStringAtContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StringAtOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StringAtOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_comparison_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        let new_idx = ReduceStringComparisonContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StringComparisonOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StringComparisonOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_concat_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceStringConcatContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StringConcatOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StringConcatOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_from_code_point_at_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceStringFromCodePointAtContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StringFromCodePointAtOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StringFromCodePointAtOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_index_of_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceStringIndexOfContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StringIndexOfOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StringIndexOfOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_length_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceStringLengthContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StringLengthOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StringLengthOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_locale_compare_intl_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        let new_idx = ReduceStringLocaleCompareIntlContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        // Operations that can throw are lowered to an Op+DidntThrow, and what we
        // get from Next::reduce is the DidntThrow.
        Self::wrap_in_tuple_if_needed::<DidntThrowOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DidntThrowOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_or_oddball_strict_equal_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceStringOrOddballStrictEqualContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StringOrOddballStrictEqualOp, AssemblerValueNumberingReducer, List1GraphEmitter>(this, Operation::cast::<StringOrOddballStrictEqualOp>(op), V::<Any>::from_op_index(new_idx)).base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_prepare_for_get_code_unit_assembler(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceStringPrepareForGetCodeUnitContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StringPrepareForGetCodeUnitOp, AssemblerValueNumberingReducer, List1GraphEmitter>(this, Operation::cast::<StringPrepareForGetCodeUnitOp>(op), V::<Any>::from_op_index(new_idx)).base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_slice_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let new_idx =
            ReduceStringSliceContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StringSliceOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StringSliceOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_substring_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceStringSubstringContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StringSubstringOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StringSubstringOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_string_to_case_intl_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let new_idx = ReduceStringToCaseIntlContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        // Operations that can throw are lowered to an Op+DidntThrow, and what we
        // get from Next::reduce is the DidntThrow.
        Self::wrap_in_tuple_if_needed::<DidntThrowOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DidntThrowOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_atomic_rmw_assembler(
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
        let new_idx = ReduceStructAtomicRMWContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StructAtomicRMWOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StructAtomicRMWOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_get_assembler_value_numbering_reducer(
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
        let new_idx =
            ReduceStructGetContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StructGetOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StructGetOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_set_assembler_value_numbering_reducer(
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
        let new_idx =
            ReduceStructSetContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StructSetOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<StructSetOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_switch_assembler(
        this: *mut Self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let new_idx =
            ReduceSwitchContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<SwitchOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<SwitchOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        let new_idx = ReduceTaggedBitcastContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<TaggedBitcastOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<TaggedBitcastOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_tail_call_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        let new_idx =
            ReduceTailCallContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<TailCallOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<TailCallOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_to_number_or_numeric_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let new_idx = ReduceToNumberOrNumericContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        // Operations that can throw are lowered to an Op+DidntThrow, and what we
        // get from Next::reduce is the DidntThrow.
        Self::wrap_in_tuple_if_needed::<DidntThrowOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<DidntThrowOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_and_store_array_element_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        let new_idx = ReduceTransitionAndStoreArrayElementContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<
            TransitionAndStoreArrayElementOp,
            AssemblerValueNumberingReducer,
            List1GraphEmitter,
        >(this, Operation::cast::<TransitionAndStoreArrayElementOp>(op), V::<Any>::from_op_index(new_idx))
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        let new_idx = ReduceTransitionElementsKindContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<TransitionElementsKindOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<TransitionElementsKindOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind_or_check_map_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        let new_idx = ReduceTransitionElementsKindOrCheckMapContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<
            TransitionElementsKindOrCheckMapOp,
            AssemblerValueNumberingReducer,
            List1GraphEmitter,
        >(this, Operation::cast::<TransitionElementsKindOrCheckMapOp>(op), V::<Any>::from_op_index(new_idx))
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_trap_if_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        let new_idx =
            ReduceTrapIfContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<TrapIfOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<TrapIfOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_untagged_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        let new_idx = ReduceTruncateJSPrimitiveToUntaggedContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<
            TruncateJSPrimitiveToUntaggedOp,
            AssemblerValueNumberingReducer,
            List1GraphEmitter,
        >(this, Operation::cast::<TruncateJSPrimitiveToUntaggedOp>(op), V::<Any>::from_op_index(new_idx))
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_word32_or_deopt_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        let new_idx = ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<
            TruncateJSPrimitiveToWord32OrDeoptOp,
            AssemblerValueNumberingReducer,
            List1GraphEmitter,
        >(this, Operation::cast::<TruncateJSPrimitiveToWord32OrDeoptOp>(op), V::<Any>::from_op_index(new_idx))
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_try_change_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReduceTryChangeContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<TryChangeOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<TryChangeOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_typed_array_length_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsKind,
    ) -> OpIndex {
        let new_idx = ReduceTypedArrayLengthContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<TypedArrayLengthOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<TypedArrayLengthOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_unreachable_assembler_value_numbering_reducer(this: *mut Self) -> OpIndex {
        let new_idx =
            ReduceUnreachableContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce();
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<UnreachableOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<UnreachableOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_allocate_array_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
    ) -> OpIndex {
        let new_idx = ReduceWasmAllocateArrayContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WasmAllocateArrayOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WasmAllocateArrayOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_allocate_struct_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        let new_idx = ReduceWasmAllocateStructContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WasmAllocateStructOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WasmAllocateStructOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_fx_arg_buffer_assembler(this: *mut Self) -> OpIndex {
        let new_idx = ReduceWasmFXArgBufferContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce();
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WasmFXArgBufferOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WasmFXArgBufferOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_inc_coverage_counter_assembler(this: *mut Self, args: usize) -> OpIndex {
        let new_idx = ReduceWasmIncCoverageCounterContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WasmIncCoverageCounterOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WasmIncCoverageCounterOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_ref_func_assembler(this: *mut Self, args: OpIndex, args_2: u32) -> OpIndex {
        let new_idx =
            ReduceWasmRefFuncContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WasmRefFuncOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WasmRefFuncOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_stack_check_assembler(this: *mut Self, args: JSStackCheckOpKind) -> OpIndex {
        let new_idx = ReduceWasmStackCheckContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WasmStackCheckOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WasmStackCheckOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_trap_optional_op_index(
        this: *mut Self,
        args: OptionalOpIndex,
        args_2: TrapId,
    ) -> OpIndex {
        let new_idx =
            ReduceWasmTrapContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WasmTrapOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WasmTrapOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_annotation_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex {
        let new_idx = ReduceWasmTypeAnnotationContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WasmTypeAnnotationOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WasmTypeAnnotationOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_cast_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        let new_idx = ReduceWasmTypeCastContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WasmTypeCastOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WasmTypeCastOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_check_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        let new_idx = ReduceWasmTypeCheckContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WasmTypeCheckOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WasmTypeCheckOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_weak_collection_get_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let new_idx = ReduceWeakCollectionGetContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WeakCollectionGetOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WeakCollectionGetOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_word32_pair_binop_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        let new_idx = ReduceWord32PairBinopContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Word32PairBinopOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Word32PairBinopOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add3_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let new_idx =
            ReduceWord64Add3Continuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Word64Add3Op, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Word64Add3Op>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add_sub128_binop_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        let new_idx = ReduceWord64AddSub128BinopContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Word64AddSub128BinopOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Word64AddSub128BinopOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_mul_wide_assembler_value_numbering_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        let new_idx = ReduceWord64MulWideContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<Word64MulWideOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<Word64MulWideOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReduceWordBinopContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WordBinopOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WordBinopOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop_deopt_on_overflow_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        let new_idx = ReduceWordBinopDeoptOnOverflowContinuation_2::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>)
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WordBinopDeoptOnOverflowOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WordBinopDeoptOnOverflowOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_word_unary_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReduceWordUnaryContinuation_2::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            )
            .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerValueNumberingReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<WordUnaryOp, AssemblerValueNumberingReducer, List1GraphEmitter>(
            this,
            Operation::cast::<WordUnaryOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }
}

impl GraphEmitter<StackBottom<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>> {
    #[inline]
    pub unsafe fn reduce_input_graph_goto_4(this: *mut Self, ig_index: OpIndex, op: *const GotoOp) -> OpIndex {
        GraphVisitor::<
            BranchEliminationReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                >,
            >,
        >::assemble_output_graph_goto_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }
}

impl GraphEmitter<StackBottom<AssemblerBranchEliminationReducer, List1GraphEmitter>> {
    #[inline]
    pub unsafe fn reduce_input_graph_goto_assembler(this: *mut Self, ig_index: OpIndex, op: *const GotoOp) -> OpIndex {
        GraphVisitor::<
            BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
        >::assemble_output_graph_goto_assembler(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }
}

impl GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducer, List1GraphEmitter>> {
    #[inline]
    pub unsafe fn reduce_input_graph_abort_csa_dcheck_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AbortCSADcheckOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_abort_csa_dcheck_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_allocate_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AllocateOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_allocate_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_any_convert_extern_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AnyConvertExternOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_any_convert_extern_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_arguments_length_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArgumentsLengthOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_arguments_length_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_atomic_rmw_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayAtomicRMWOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_array_atomic_rmw_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_get_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayGetOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_array_get_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_length_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayLengthOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_array_length_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_set_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArraySetOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_array_set_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_assert_not_null_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AssertNotNullOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_assert_not_null_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_assume_map_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AssumeMapOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_assume_map_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_atomic_rmw_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AtomicRMWOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_atomic_rmw_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_atomic_word32_pair_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AtomicWord32PairOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_atomic_word32_pair_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_binop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntBinopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_bigint_binop_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_comparison_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntComparisonOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_bigint_comparison_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_unary_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntUnaryOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_bigint_unary_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bitcast_word32_pair_to_float64_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_bitcast_word32_pair_to_float64_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BranchOp,
    ) -> OpIndex {
        GraphVisitor::<
            DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >,
        >::assemble_output_graph_branch_assembler(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_call_assembler(this: *mut Self, ig_index: OpIndex, op: *const CallOp) -> OpIndex {
        GraphVisitor::<
            DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >,
        >::assemble_output_graph_call_assembler(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_catch_block_begin_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CatchBlockBeginOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_catch_block_begin_emit_projection_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_change_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_or_deopt_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_change_or_deopt_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_equals_internalized_string_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_check_equals_internalized_string_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_homomorphic_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckHomomorphicOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_check_homomorphic_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_maglev_type_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckMaglevTypeOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_check_maglev_type_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_maps_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckMapsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_check_maps_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_turboshaft_type_of_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckTurboshaftTypeOfOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_check_turboshaft_type_of_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_checked_closure_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckedClosureOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_checked_closure_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_comment_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CommentOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_comment_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_compare_maps_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CompareMapsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_compare_maps_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_comparison_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ComparisonOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_comparison_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_constant_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConstantOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_constant_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_convert_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_object_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_convert_js_primitive_to_object_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_convert_js_primitive_to_untagged_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_or_deopt_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_convert_js_primitive_to_untagged_or_deopt_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_untagged_to_js_primitive_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_convert_untagged_to_js_primitive_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_word_to_smi_or_deopt_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_convert_word_to_smi_or_deopt_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_assembler(this: *mut Self, ig_index: OpIndex, op: *const DeadOp) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_dead_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_debug_break_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DebugBreakOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_debug_break_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_debug_print_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DebugPrintOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_debug_print_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_deoptimize_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeoptimizeOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_deoptimize_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_deoptimize_if_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeoptimizeIfOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_deoptimize_if_stack_bottom_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_double_array_min_max_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_double_array_min_max_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_ensure_writable_fast_elements_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_ensure_writable_fast_elements_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_extern_convert_any_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ExternConvertAnyOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_extern_convert_any_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_fast_api_call_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FastApiCallOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_fast_api_call_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_find_ordered_hash_entry_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_find_ordered_hash_entry_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float64_same_value_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Float64SameValueOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_float64_same_value_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_binop_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatBinopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_float_binop_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_is_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatIsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_float_is_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_unary_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatUnaryOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_float_unary_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_constant_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FrameConstantOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_frame_constant_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_state_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FrameStateOp,
    ) -> OpIndex {
        GraphVisitor::<
            DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >,
        >::assemble_output_graph_frame_state_assembler(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_generic_binop_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GenericBinopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_generic_binop_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_generic_unop_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GenericUnopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_generic_unop_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_get_continuation_preserved_embedder_data_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_get_continuation_preserved_embedder_data_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_global_get_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GlobalGetOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_global_get_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_global_set_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GlobalSetOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_global_set_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_is_null_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const IsNullOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_is_null_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_is_root_constant_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const IsRootConstantOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_is_root_constant_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_js_stack_check_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const JSStackCheckOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_js_stack_check_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_assembler(this: *mut Self, ig_index: OpIndex, op: *const LoadOp) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_load_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_data_view_element_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDataViewElementOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_load_data_view_element_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_dictionary_field_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDictionaryFieldOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_load_dictionary_field_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_external_pointer_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadExternalPointerOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_load_external_pointer_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_field_by_index_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_load_field_by_index_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_message_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadMessageOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_load_message_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_root_register_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadRootRegisterOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_load_root_register_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_stack_argument_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadStackArgumentOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_load_stack_argument_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_stack_pointer_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadStackPointerOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_load_stack_pointer_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_trusted_pointer_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_load_trusted_pointer_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_typed_element_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTypedElementOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_load_typed_element_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_major_gc_for_compiler_testing_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_major_gc_for_compiler_testing_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_make_tuple_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MakeTupleOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_make_tuple_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_maybe_grow_fast_elements_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_maybe_grow_fast_elements_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_barrier_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryBarrierOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_memory_barrier_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_copy_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryCopyOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_memory_copy_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_fill_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryFillOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_memory_fill_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_arguments_elements_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_new_arguments_elements_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_array_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArrayOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_new_array_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_cons_string_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewConsStringOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_new_cons_string_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_null_assembler(this: *mut Self, ig_index: OpIndex, op: *const NullOp) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_null_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ObjectIsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_object_is_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_numeric_value_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ObjectIsNumericValueOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_object_is_numeric_value_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_osr_value_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OsrValueOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_osr_value_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_overflow_checked_binop_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OverflowCheckedBinopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_overflow_checked_binop_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_overflow_checked_unary_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OverflowCheckedUnaryOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_overflow_checked_unary_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_pause_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PauseOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_pause_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_prepare_for_loop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PrepareForLoopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_prepare_for_loop_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_process_wasm_argument_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ProcessWasmArgumentOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_process_wasm_argument_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_retain_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RetainOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_retain_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_return_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ReturnOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_return_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_root_constant_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RootConstantOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_root_constant_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_rtt_canon_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RttCanonOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_rtt_canon_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_runtime_abort_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RuntimeAbortOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_runtime_abort_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_same_value_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SameValueOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_same_value_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SelectOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_select_stack_bottom_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_set_continuation_preserved_embedder_data_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_set_continuation_preserved_embedder_data_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_set_stack_pointer_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SetStackPointerOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_set_stack_pointer_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_shift_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ShiftOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_shift_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_binop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128BinopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_binop_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_constant_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ConstantOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_constant_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_extract_lane_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ExtractLaneOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_extract_lane_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_lane_memory_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LaneMemoryOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_lane_memory_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_pair_deinterleave_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_load_pair_deinterleave_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_transform_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_load_transform_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_move_lane_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_move_lane_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_reduce_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ReduceOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_reduce_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_replace_lane_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_replace_lane_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shift_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ShiftOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_shift_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shuffle_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ShuffleOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_shuffle_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_splat_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128SplatOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_splat_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_ternary_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128TernaryOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_ternary_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_test_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128TestOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_test_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_unary_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128UnaryOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd128_unary_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_binop_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256BinopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd256_binop_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_constant_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ConstantOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd256_constant_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_extract128_lane_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256Extract128LaneOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd256_extract128_lane_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_load_transform_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd256_load_transform_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shift_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShiftOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd256_shift_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shufd_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShufdOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd256_shufd_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shufps_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShufpsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd256_shufps_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_splat_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256SplatOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd256_splat_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_ternary_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256TernaryOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd256_ternary_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_unary_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256UnaryOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd256_unary_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_unpack_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256UnpackOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd256_unpack_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd_pack128_to256_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SimdPack128To256Op,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_simd_pack128_to256_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_stack_pointer_greater_than_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StackPointerGreaterThanOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_stack_pointer_greater_than_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_stack_slot_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StackSlotOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_stack_slot_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_static_assert_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StaticAssertOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_static_assert_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_store_stack_bottom_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_data_view_element_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreDataViewElementOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_store_data_view_element_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_message_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreMessageOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_store_message_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_typed_element_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreTypedElementOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_store_typed_element_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_as_wtf16_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAsWtf16Op,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_string_as_wtf16_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_at_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAtOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_string_at_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_comparison_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringComparisonOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_string_comparison_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_concat_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringConcatOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_string_concat_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_from_code_point_at_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_string_from_code_point_at_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_index_of_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringIndexOfOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_string_index_of_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_length_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLengthOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_string_length_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_locale_compare_intl_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLocaleCompareIntlOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_string_locale_compare_intl_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_or_oddball_strict_equal_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_string_or_oddball_strict_equal_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_prepare_for_get_code_unit_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_string_prepare_for_get_code_unit_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_slice_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSliceOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_string_slice_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_substring_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSubstringOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_string_substring_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_to_case_intl_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringToCaseIntlOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_string_to_case_intl_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_atomic_rmw_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructAtomicRMWOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_struct_atomic_rmw_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_get_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructGetOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_struct_get_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_set_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructSetOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_struct_set_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_switch_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SwitchOp,
    ) -> OpIndex {
        GraphVisitor::<
            DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >,
        >::assemble_output_graph_switch_assembler(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TaggedBitcastOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_tagged_bitcast_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tail_call_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TailCallOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_tail_call_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_to_number_or_numeric_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ToNumberOrNumericOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_to_number_or_numeric_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_and_store_array_element_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_transition_and_store_array_element_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionElementsKindOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_transition_elements_kind_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_or_check_map_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_transition_elements_kind_or_check_map_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_trap_if_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TrapIfOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_trap_if_stack_bottom_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_untagged_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_truncate_js_primitive_to_untagged_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_word32_or_deopt_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_truncate_js_primitive_to_word32_or_deopt_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_try_change_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TryChangeOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_try_change_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_typed_array_length_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TypedArrayLengthOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_typed_array_length_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_unreachable_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const UnreachableOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_unreachable_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_allocate_array_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmAllocateArrayOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_wasm_allocate_array_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_allocate_struct_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmAllocateStructOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_wasm_allocate_struct_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_fx_arg_buffer_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmFXArgBufferOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_wasm_fx_arg_buffer_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_inc_coverage_counter_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmIncCoverageCounterOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_wasm_inc_coverage_counter_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_ref_func_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmRefFuncOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_wasm_ref_func_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_stack_check_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmStackCheckOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_wasm_stack_check_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_trap_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTrapOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_wasm_trap_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_annotation_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeAnnotationOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_wasm_type_annotation_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_cast_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeCastOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_wasm_type_cast_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_check_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeCheckOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_wasm_type_check_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_weak_collection_get_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WeakCollectionGetOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_weak_collection_get_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word32_pair_binop_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word32PairBinopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_word32_pair_binop_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add3_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64Add3Op,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_word64_add3_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add_sub128_binop_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_word64_add_sub128_binop_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_mul_wide_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64MulWideOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_word64_mul_wide_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_word_binop_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_deopt_on_overflow_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_word_binop_deopt_on_overflow_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_unary_assembler(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordUnaryOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::assemble_output_graph_word_unary_stack_bottom(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }
}

impl GraphEmitter<StackBottom<AssemblerInstructionSelectionNormalizationReducerGraphVisitor, List1GraphEmitter>> {
    #[inline]
    pub unsafe fn reduce_input_graph_simd128_binop_instruction_selection_normalization_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128BinopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomInstructionSelectionNormalizationReducer::assemble_output_graph_simd128_binop_instruction_selection_normalization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }
}

impl GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducer, List1GraphEmitter>> {
    #[inline]
    pub unsafe fn reduce_input_graph_assume_map_late_load_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AssumeMapOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomLateLoadEliminationReducer::assemble_output_graph_assume_map_late_load_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }
}

impl GraphEmitter<StackBottom<AssemblerLoadStoreSimplificationReducer, List1GraphEmitter>> {
    #[inline]
    pub unsafe fn reduce_atomic_word32_pair_word64_2(
        this: *mut Self,
        args: V<Word64>,
        args_2: OptionalV<Word64>,
        args_3: OptionalV<Word32>,
        args_4: OptionalV<Word32>,
        args_5: OptionalV<Word32>,
        args_6: OptionalV<Word32>,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        Self::emit_3::<
            OptionalV<Word64>,
            OptionalV<Word32>,
            OptionalV<Word32>,
            OptionalV<Word32>,
            OptionalV<Word32>,
            AtomicWord32PairOpKind,
            i32,
            AtomicWord32PairOp,
            GraphEmitter<StackBottom<AssemblerLoadStoreSimplificationReducer, List1GraphEmitter>>,
            { OperationT::<AtomicWord32PairOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Word64>(args), args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_atomic_word32_pair_load_store_simplification_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AtomicWord32PairOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomLoadStoreSimplificationReducer::assemble_output_graph_atomic_word32_pair_load_store_simplification_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_load_store_simplification_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomLoadStoreSimplificationReducer::assemble_output_graph_store_stack_bottom_load_store_simplification_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }
}

impl GraphEmitter<StackBottom<AssemblerMachineLoweringReducer, List1GraphEmitter>> {
    #[inline]
    pub unsafe fn reduce_assume_map_heap_object_2(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        Self::emit::<
            ShadowyOpIndex,
            ZoneCompactSet<MapRef>,
            AssumeMapOp,
            1,
            GraphEmitter<StackBottom<AssemblerMachineLoweringReducer, List1GraphEmitter>>,
            { OperationT::<AssumeMapOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<HeapObject>(args), args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_arguments_length_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArgumentsLengthOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_arguments_length_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_binop_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntBinopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_bigint_binop_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_comparison_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntComparisonOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_bigint_comparison_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_unary_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntUnaryOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_bigint_unary_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_or_deopt_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_change_or_deopt_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_equals_internalized_string_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_check_equals_internalized_string_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_homomorphic_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckHomomorphicOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_check_homomorphic_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_maps_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckMapsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_check_maps_machine_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_checked_closure_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckedClosureOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_checked_closure_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_compare_maps_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CompareMapsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_compare_maps_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_convert_machine_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_object_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_convert_js_primitive_to_object_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_convert_js_primitive_to_untagged_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_or_deopt_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_convert_js_primitive_to_untagged_or_deopt_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_untagged_to_js_primitive_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_convert_untagged_to_js_primitive_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_word_to_smi_or_deopt_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_convert_word_to_smi_or_deopt_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_double_array_min_max_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_double_array_min_max_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_ensure_writable_fast_elements_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_ensure_writable_fast_elements_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_find_ordered_hash_entry_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_find_ordered_hash_entry_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float64_same_value_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Float64SameValueOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_float64_same_value_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_is_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatIsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_float_is_machine_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_get_continuation_preserved_embedder_data_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_get_continuation_preserved_embedder_data_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_dictionary_field_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDictionaryFieldOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_load_dictionary_field_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_field_by_index_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_load_field_by_index_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_message_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadMessageOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_load_message_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_stack_argument_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadStackArgumentOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_load_stack_argument_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_typed_element_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTypedElementOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_load_typed_element_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_maybe_grow_fast_elements_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_maybe_grow_fast_elements_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_arguments_elements_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_new_arguments_elements_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_array_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArrayOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_new_array_machine_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_cons_string_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewConsStringOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_new_cons_string_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ObjectIsOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_object_is_machine_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_numeric_value_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ObjectIsNumericValueOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_object_is_numeric_value_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_prepare_for_loop_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PrepareForLoopOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_prepare_for_loop_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_runtime_abort_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RuntimeAbortOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_runtime_abort_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_same_value_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SameValueOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_same_value_machine_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_set_continuation_preserved_embedder_data_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_set_continuation_preserved_embedder_data_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_message_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreMessageOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_store_message_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_typed_element_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreTypedElementOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_store_typed_element_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_at_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAtOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_string_at_machine_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_comparison_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringComparisonOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_string_comparison_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_concat_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringConcatOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_string_concat_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_from_code_point_at_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_string_from_code_point_at_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_index_of_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringIndexOfOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_string_index_of_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_length_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLengthOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_string_length_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_locale_compare_intl_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLocaleCompareIntlOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_string_locale_compare_intl_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_or_oddball_strict_equal_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_string_or_oddball_strict_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_slice_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSliceOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_string_slice_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_substring_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSubstringOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_string_substring_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_to_case_intl_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringToCaseIntlOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_string_to_case_intl_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_and_store_array_element_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_transition_and_store_array_element_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionElementsKindOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_transition_elements_kind_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_or_check_map_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_transition_elements_kind_or_check_map_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_untagged_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_truncate_js_primitive_to_untagged_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_word32_or_deopt_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_truncate_js_primitive_to_word32_or_deopt_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_typed_array_length_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TypedArrayLengthOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_typed_array_length_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_weak_collection_get_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WeakCollectionGetOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_weak_collection_get_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_deopt_on_overflow_machine_lowering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineLoweringReducer::assemble_output_graph_word_binop_deopt_on_overflow_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_retain_object_2(this: *mut Self, args: V<Object>) -> OpIndex {
        Self::emit_6::<
            ShadowyOpIndex,
            RetainOp,
            GraphEmitter<StackBottom<AssemblerMachineLoweringReducer, List1GraphEmitter>>,
            { OperationT::<RetainOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Object>(args))
    }
}

impl GraphEmitter<StackBottom<AssemblerMachineOptimizationReducer, List1GraphEmitter>> {
    #[inline]
    pub unsafe fn reduce_input_graph_branch_machine_optimization_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BranchOp,
    ) -> OpIndex {
        GraphVisitor::<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
            >,
        >::assemble_output_graph_branch::<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
            (),
            AssemblerMachineOptimizationReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_deoptimize_if_machine_optimization_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeoptimizeIfOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineOptimizationReducer::assemble_output_graph_deoptimize_if_stack_bottom_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select_machine_optimization_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SelectOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineOptimizationReducer::assemble_output_graph_select_stack_bottom_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_trap_if_machine_optimization_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TrapIfOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomMachineOptimizationReducer::assemble_output_graph_trap_if_stack_bottom_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }
}

impl GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>> {
    #[inline]
    pub unsafe fn reduce_input_graph_catch_block_begin_value_numbering_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CatchBlockBeginOp,
    ) -> OpIndex {
        OutputGraphAssemblerStackBottomEmitProjectionReducer::assemble_output_graph_catch_block_begin_value_numbering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }
}

impl
    GraphEmitter<
        StackBottom<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, List1GraphEmitter>,
    >
{
    #[inline]
    pub unsafe fn reduce_simd128_load_transform_word64(
        this: *mut Self,
        args: V<Word64>,
        args_2: V<Word64>,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        Self::emit_4::<
            ShadowyOpIndex,
            LoadOpKind,
            Simd128LoadTransformOpTransformKind,
            i32,
            Simd128LoadTransformOp,
            2,
            GraphEmitter<
                StackBottom<
                    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                    List1GraphEmitter,
                >,
            >,
            { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Word64>(args), make_shadowy_v::<Word64>(args_2), args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_simd128_ternary_simd128_2(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Simd128>,
        args_3: V<Simd128>,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        Self::emit_shadowy_op_index_2::<
            ShadowyOpIndex,
            ShadowyOpIndex,
            Simd128TernaryOpKind,
            Simd128TernaryOp,
            3,
            GraphEmitter<
                StackBottom<
                    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                    List1GraphEmitter,
                >,
            >,
            { OperationT::<Simd128TernaryOp>::OPCODE as u8 },
        >(
            this,
            make_shadowy_v::<Simd128>(args),
            make_shadowy_v::<Simd128>(args_2),
            make_shadowy_v::<Simd128>(args_3),
            args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_word64_mul_wide_word64(
        this: *mut Self,
        args: V<Word64>,
        args_2: V<Word64>,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndex,
            ShadowyOpIndex,
            Word64MulWideOpKind,
            Word64MulWideOp,
            2,
            GraphEmitter<
                StackBottom<
                    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                    List1GraphEmitter,
                >,
            >,
            { OperationT::<Word64MulWideOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Word64>(args), make_shadowy_v::<Word64>(args_2), args_3)
    }
}

impl GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>> {
    #[inline]
    pub unsafe fn reduce_assert_not_null_object_2(
        this: *mut Self,
        args: V<Object>,
        args_2: OptionalV<EagerFrameState>,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        Self::emit_shadowy_op_index_2::<
            OptionalV<EagerFrameState>,
            ValueType,
            TrapId,
            AssertNotNullOp,
            0,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<AssertNotNullOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Object>(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_bigint_comparison_bigint_2(
        this: *mut Self,
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndex,
            ShadowyOpIndex,
            BigIntComparisonOpKind,
            BigIntComparisonOp,
            2,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<BigIntComparisonOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<BigInt>(args), make_shadowy_v::<BigInt>(args_2), args_3)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_js_primitive_2(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndex,
            ConvertJSPrimitiveToUntaggedOpUntaggedKind,
            ConvertJSPrimitiveToUntaggedOpInputAssumptions,
            ConvertJSPrimitiveToUntaggedOp,
            0,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<ConvertJSPrimitiveToUntaggedOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<JSPrimitive>(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_find_ordered_hash_entry_object_2(
        this: *mut Self,
        args: V<Object>,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndex,
            ShadowyOpIndex,
            FindOrderedHashEntryOpKind,
            FindOrderedHashEntryOp,
            2,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<FindOrderedHashEntryOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Object>(args), make_shadowy(args_2), args_3)
    }

    #[inline]
    pub unsafe fn reduce_global_set_wasm_trusted_instance_data_2(
        this: *mut Self,
        args: V<WasmTrustedInstanceData>,
        args_2: V<Any>,
        args_3: *const WasmGlobal,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndex,
            ShadowyOpIndex,
            *const WasmGlobal,
            GlobalSetOp,
            2,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<GlobalSetOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<WasmTrustedInstanceData>(args), make_shadowy_v::<Any>(args_2), args_3)
    }

    #[inline]
    pub unsafe fn reduce_is_null_object_2(this: *mut Self, args: V<Object>, args_2: ValueType) -> OpIndex {
        Self::emit::<
            ShadowyOpIndex,
            ValueType,
            IsNullOp,
            1,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<IsNullOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Object>(args), args_2)
    }

    #[inline]
    pub unsafe fn reduce_js_stack_check_context_2(
        this: *mut Self,
        args: V<Context>,
        args_2: OptionalV<LazyFrameState>,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndex,
            OptionalV<LazyFrameState>,
            JSStackCheckOpKind,
            JSStackCheckOp,
            0,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<JSStackCheckOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Context>(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd128_extract_lane_simd128_2(
        this: *mut Self,
        args: V<Simd128>,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndex,
            Simd128ExtractLaneOpKind,
            u8,
            Simd128ExtractLaneOp,
            0,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Simd128>(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd256_binop_simd256(
        this: *mut Self,
        args: V<Simd256>,
        args_2: V<Simd256>,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndex,
            ShadowyOpIndex,
            Simd256BinopOpKind,
            Simd256BinopOp,
            2,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<Simd256BinopOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Simd256>(args), make_shadowy_v::<Simd256>(args_2), args_3)
    }

    #[inline]
    pub unsafe fn reduce_string_length_string_2(this: *mut Self, args: V<String>) -> OpIndex {
        Self::emit_6::<
            ShadowyOpIndex,
            StringLengthOp,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<StringLengthOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<String>(args))
    }

    #[inline]
    pub unsafe fn reduce_struct_get_wasm_struct_2(
        this: *mut Self,
        args: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        args_2: OptionalV<EagerFrameState>,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional<u8>,
    ) -> OpIndex {
        Self::emit_3::<
            OptionalV<EagerFrameState>,
            *const StructType,
            ModuleTypeIndex,
            i32,
            bool,
            CheckForNull,
            optional<u8>,
            StructGetOp,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<StructGetOp>::OPCODE as u8 },
        >(
            this,
            make_shadowy_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(args),
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_struct_set_wasm_struct_2(
        this: *mut Self,
        args: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        args_2: V<Any>,
        args_3: OptionalV<EagerFrameState>,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> OpIndex {
        Self::emit_shadowy_op_index_check_for_null::<
            OptionalV<EagerFrameState>,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
        >(
            this,
            make_shadowy_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(args),
            make_shadowy_v::<Any>(args_2),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        )
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_struct_map(
        this: *mut Self,
        args: V<Map>,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndex,
            *const StructType,
            ModuleTypeIndex,
            WasmAllocateStructOp,
            0,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<WasmAllocateStructOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Map>(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_object_2(
        this: *mut Self,
        args: V<Object>,
        args_2: OptionalV<Map>,
        args_3: OptionalV<EagerFrameState>,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        Self::emit_shadowy_op_index_2::<
            OptionalV<Map>,
            OptionalV<EagerFrameState>,
            WasmTypeCheckConfig,
            WasmTypeCastOp,
            0,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<WasmTypeCastOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Object>(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check_object(
        this: *mut Self,
        args: V<Object>,
        args_2: OptionalV<Map>,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndex,
            OptionalV<Map>,
            WasmTypeCheckConfig,
            WasmTypeCheckOp,
            0,
            GraphEmitter<StackBottom<AssemblerVariableReducer, List1_3>>,
            { OperationT::<WasmTypeCheckOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Object>(args), args_2, args_3)
    }
}

impl AssemblerOpInterfaceVariableReducer {
    #[inline]
    pub unsafe fn overflow_checked_binop(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Tuple<Word, Word32>> {
        V::<Tuple<Word, Word32>>::from_op_index(Self::reduce_if_reachable_overflow_checked_binop_args_2::<Word>(
            this, left, right, kind, rep,
        ))
    }

    #[inline]
    pub unsafe fn bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(this: *mut Self, input: V<Object>) -> V<Word64> {
        V::<Word64>::from_op_index(Self::tagged_bitcast_op_index_2(
            this,
            input.base,
            RegisterRepresentation::tagged(),
            RegisterRepresentation::word_ptr(),
            TaggedBitcastOpKind::TagAndSmiBits,
        ))
    }

    #[inline]
    pub unsafe fn convert_js_primitive_to_untagged(
        this: *mut Self,
        primitive: V<JSPrimitive>,
        kind: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        input_assumptions: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> V<Untagged> {
        V::<Untagged>::from_op_index(Self::reduce_if_reachable_convert_js_primitive_to_untagged_2(
            this,
            primitive,
            kind,
            input_assumptions,
        ))
    }

    #[inline]
    pub unsafe fn convert_boolean_to_word32(this: *mut Self, boolean: V<Boolean>) -> V<Word32> {
        V::<Word32>::cast::<Untagged>(Self::convert_js_primitive_to_untagged(
            this,
            V::<JSPrimitive>::from_v::<Boolean>(boolean),
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Bit,
            ConvertJSPrimitiveToUntaggedOpInputAssumptions::Boolean,
        ))
    }

    #[inline]
    pub unsafe fn conditional_object(
        this: *mut Self,
        cond: ConstOrV<Word32, u32>,
        vtrue: V<Object>,
        vfalse: V<Object>,
        hint: BranchHint,
    ) -> V<Object> {
        Self::select_2::<Object>(
            this,
            ConstOrV::<Word32, u32>::from_v(Self::resolve_word32_word32(this, &raw const cond)),
            vtrue,
            vfalse,
            V::<Object>::REP,
            hint,
            SelectOpImplementation::ForceBranch,
        )
    }

    #[inline]
    pub unsafe fn conditional_word32(
        this: *mut Self,
        cond: ConstOrV<Word32, u32>,
        vtrue: V<Word32>,
        vfalse: V<Word32>,
        hint: BranchHint,
    ) -> V<Word32> {
        Self::select_2::<Word32>(
            this,
            ConstOrV::<Word32, u32>::from_v(Self::resolve_word32_word32(this, &raw const cond)),
            vtrue,
            vfalse,
            V::<Word32>::REP.base,
            hint,
            SelectOpImplementation::ForceBranch,
        )
    }

    #[inline]
    pub unsafe fn conditional_word64(
        this: *mut Self,
        cond: ConstOrV<Word32, u32>,
        vtrue: V<Word64>,
        vfalse: V<Word64>,
        hint: BranchHint,
    ) -> V<Word64> {
        Self::select_2::<Word64>(
            this,
            ConstOrV::<Word32, u32>::from_v(Self::resolve_word32_word32(this, &raw const cond)),
            vtrue,
            vfalse,
            V::<Word64>::REP.base,
            hint,
            SelectOpImplementation::ForceBranch,
        )
    }

    #[inline]
    pub unsafe fn switch_assembler(
        this: *mut Self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) {
        Self::reduce_if_reachable_switch_3(this, input, cases, default_case, default_hint);
    }

    /// TODO(chromium:331100916): Remove this overload once everything is properly
    /// V<>ified.
    #[inline]
    pub unsafe fn make_tuple_op_index_assembler(this: *mut Self, left: OpIndex, right: OpIndex) -> V<Tuple<Any, Any>> {
        V::<Tuple<Any, Any>>::cast::<Any>(Self::make_tuple_2::<Self>(
            this,
            vector_of_initializer_list::<V<Any>>(initializer_list::of(&[
                V::<Any>::cast_op_index(left),
                V::<Any>::cast_op_index(right),
            ])),
        ))
    }

    #[inline]
    pub unsafe fn bigint_comparison_assembler(
        this: *mut Self,
        left: V<BigInt>,
        right: V<BigInt>,
        kind: BigIntComparisonOpKind,
    ) -> V<Boolean> {
        V::<Boolean>::from_op_index(Self::reduce_if_reachable_bigint_comparison_2(this, left, right, kind))
    }

    #[inline]
    pub unsafe fn bigint_equal(this: *mut Self, left: V<BigInt>, right: V<BigInt>) -> V<Boolean> {
        Self::bigint_comparison_assembler(this, left, right, BigIntComparisonOpKind::Equal)
    }

    #[inline]
    pub unsafe fn add128(
        this: *mut Self,
        a_low: V<Word64>,
        a_high: V<Word64>,
        b_low: V<Word64>,
        b_high: V<Word64>,
    ) -> V<Word64Pair> {
        Self::word64_add_sub128_binop(this, a_low, a_high, b_low, b_high, Word64AddSub128BinopOpKind::Add)
    }

    #[inline]
    pub unsafe fn string_length_variable_reducer(this: *mut Self, string: V<String>) -> V<Word32> {
        V::<Word32>::from_op_index(Self::reduce_if_reachable_string_length_2(this, string))
    }

    #[inline]
    pub unsafe fn find_ordered_hash_entry_assembler(
        this: *mut Self,
        data_structure: V<Object>,
        key: OpIndex,
        kind: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        Self::reduce_if_reachable_find_ordered_hash_entry_2(this, data_structure, key, kind)
    }

    #[inline]
    pub unsafe fn global_set_assembler(
        this: *mut Self,
        trusted_instance_data: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: *const WasmGlobal,
    ) -> OpIndex {
        Self::reduce_if_reachable_global_set_2(this, trusted_instance_data, value, global)
    }

    #[inline]
    pub unsafe fn is_null(this: *mut Self, input: V<Object>, type_: ValueType) -> V<Word32> {
        V::<Word32>::from_op_index(Self::reduce_if_reachable_is_null_3(this, input, type_))
    }

    #[inline]
    pub unsafe fn assert_not_null(this: *mut Self, object: V<Object>, type_: ValueType, trap_id: TrapId) -> V<Object> {
        V::<Object>::from_op_index(Self::reduce_if_reachable_assert_not_null_2(
            this,
            object,
            OptionalV::<EagerFrameState>::new(),
            type_,
            trap_id,
        ))
    }

    /// wasm_type_cast in Wasm code does not pass a frame state.
    #[inline]
    pub unsafe fn wasm_type_cast(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        Self::wasm_type_cast_eager_frame_state_assembler(this, object, rtt, OptionalV::<EagerFrameState>::new(), config)
    }

    /// wasm_type_cast from Wasm inlined into JS needs a frame state.
    #[inline]
    pub unsafe fn wasm_type_cast_eager_frame_state_assembler(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        V::<Object>::from_op_index(Self::reduce_if_reachable_wasm_type_cast_2(this, object, rtt, frame_state, config))
    }

    #[inline]
    pub unsafe fn struct_get(
        this: *mut Self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
        memory_order: optional<u8>,
    ) -> V<Any> {
        V::from_op_index(Self::reduce_if_reachable_struct_get_2(
            this,
            object,
            OptionalV::<EagerFrameState>::new(),
            type_,
            type_index,
            field_index,
            is_signed,
            null_check,
            memory_order,
        ))
    }

    #[inline]
    pub unsafe fn struct_set(
        this: *mut Self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        value: V<Any>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        memory_order: optional<u8>,
        write_barrier: WriteBarrierKind,
        kind: StructSetOpKind,
    ) {
        Self::reduce_if_reachable_struct_set_2(
            this,
            object,
            value,
            OptionalV::<EagerFrameState>::new(),
            type_,
            type_index,
            field_index,
            null_check,
            memory_order,
            write_barrier,
            kind,
        );
    }

    #[inline]
    pub unsafe fn simd128_binop_variable_reducer(
        this: *mut Self,
        left: V<Simd128>,
        right: V<Simd128>,
        kind: Simd128BinopOpKind,
    ) -> V<Simd128> {
        V::<Simd128>::from_op_index(Self::reduce_if_reachable_simd128_binop_2(this, left, right, kind))
    }

    #[inline]
    pub unsafe fn simd128_extract_lane(
        this: *mut Self,
        input: V<Simd128>,
        kind: Simd128ExtractLaneOpKind,
        lane: u8,
    ) -> V<Any> {
        V::<Any>::from_op_index(Self::reduce_if_reachable_simd128_extract_lane_2(this, input, kind, lane))
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_assert_not_null_2(
        this: *mut Self,
        args: V<Object>,
        args_2: OptionalV<EagerFrameState>,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_assert_not_null_2::<V<Object>, OptionalV<EagerFrameState>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_bigint_comparison_2(
        this: *mut Self,
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_bigint_comparison_2::<V<BigInt>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_convert_js_primitive_to_untagged_2(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_convert_js_primitive_to_untagged_2::<V<JSPrimitive>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_find_ordered_hash_entry_2(
        this: *mut Self,
        args: V<Object>,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_find_ordered_hash_entry_2::<V<Object>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_global_set_2(
        this: *mut Self,
        args: V<WasmTrustedInstanceData>,
        args_2: V<Any>,
        args_3: *const WasmGlobal,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_global_set_2::<V<WasmTrustedInstanceData>, V<Any>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_is_null_3(this: *mut Self, args: V<Object>, args_2: ValueType) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_is_null_2::<V<Object>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_js_stack_check_2(
        this: *mut Self,
        args: V<Context>,
        args_2: OptionalV<LazyFrameState>,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_js_stack_check_2::<V<Context>, OptionalV<LazyFrameState>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_simd128_binop_2(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Simd128>,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_simd128_binop_2::<V<Simd128>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_simd128_extract_lane_2(
        this: *mut Self,
        args: V<Simd128>,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_simd128_extract_lane_2::<V<Simd128>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_simd256_binop_simd256(
        this: *mut Self,
        args: V<Simd256>,
        args_2: V<Simd256>,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_simd256_binop_3::<V<Simd256>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_simd256_constant(this: *mut Self, args: *const u8) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_simd256_constant_3::<*const u8>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_simd256_extract128_lane(
        this: *mut Self,
        args: V<Simd256>,
        args_2: u8,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_simd256_extract128_lane_3::<V<Simd256>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_string_length_2(this: *mut Self, args: V<String>) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_string_length_2::<V<String>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_struct_get_2(
        this: *mut Self,
        args: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        args_2: OptionalV<EagerFrameState>,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional<u8>,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_struct_get_2::<
            V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
            OptionalV<EagerFrameState>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_struct_set_2(
        this: *mut Self,
        args: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        args_2: V<Any>,
        args_3: OptionalV<EagerFrameState>,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_struct_set_2::<
            V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
            V<Any>,
            OptionalV<EagerFrameState>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_switch_3(
        this: *mut Self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_switch_word32_2(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_wasm_allocate_struct(
        this: *mut Self,
        args: V<Map>,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_wasm_allocate_struct_2::<V<Map>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_wasm_stack_check(this: *mut Self, args: JSStackCheckOpKind) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_wasm_stack_check_3(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_wasm_type_cast_2(
        this: *mut Self,
        args: V<Object>,
        args_2: OptionalV<Map>,
        args_3: OptionalV<EagerFrameState>,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_wasm_type_cast_2::<V<Object>, OptionalV<Map>, OptionalV<EagerFrameState>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_wasm_type_check(
        this: *mut Self,
        args: V<Object>,
        args_2: OptionalV<Map>,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        if AssemblerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_wasm_type_check_2::<V<Object>, OptionalV<Map>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }
}

impl AssemblerOpInterfaceMachineLoweringReducer {
    #[inline]
    pub unsafe fn int_add_check_overflow_assembler(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        rep: WordRepresentation,
    ) -> V<Tuple<Word, Word32>> {
        V::<Tuple<Word, Word32>>::from_op_index(Self::reduce_if_reachable_overflow_checked_binop_args_2::<Word>(
            this,
            left,
            right,
            OverflowCheckedBinopOpKind::SignedAdd,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn int_sub_check_overflow_assembler(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        rep: WordRepresentation,
    ) -> V<Tuple<Word, Word32>> {
        V::<Tuple<Word, Word32>>::from_op_index(Self::reduce_if_reachable_overflow_checked_binop_args_2::<Word>(
            this,
            left,
            right,
            OverflowCheckedBinopOpKind::SignedSub,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn bitcast_word_ptr_to_tagged_object_assembler(
        this: *mut Self,
        input: ConstOrV<Word64, usize>,
    ) -> V<Object> {
        V::<Object>::from_op_index(Self::tagged_bitcast_op_index_2(
            this,
            Self::resolve_word64_word64(this, &raw const input).base,
            V::<Word64>::REP.base,
            V::<Object>::REP,
            TaggedBitcastOpKind::Any,
        ))
    }

    #[inline]
    pub unsafe fn object_is(
        this: *mut Self,
        input: V<Object>,
        kind: ObjectIsOpKind,
        input_assumptions: ObjectIsOpInputAssumptions,
    ) -> V<Word32> {
        V::<Word32>::from_op_index(Self::reduce_if_reachable_object_is_2(this, input, kind, input_assumptions))
    }

    #[inline]
    pub unsafe fn object_is_smi_2(this: *mut Self, object: V<Object>) -> V<Word32> {
        Self::object_is(this, object, ObjectIsOpKind::Smi, ObjectIsOpInputAssumptions::None)
    }

    #[inline]
    pub unsafe fn float_is_machine_lowering_reducer(
        this: *mut Self,
        input: V<Float>,
        kind: NumericKind,
        rep: FloatRepresentation,
    ) -> V<Word32> {
        V::<Word32>::from_op_index(Self::reduce_if_reachable_float_is(this, input, kind, rep))
    }

    #[inline]
    pub unsafe fn smi_zero_constant_assembler(this: *mut Self) -> V<Smi> { Self::smi_constant_3(this, Smi::zero()) }

    #[inline]
    pub unsafe fn tagged_index_constant_assembler(this: *mut Self, value: i32) -> OpIndex {
        Self::reduce_if_reachable_constant_4::<usize>(this, ConstantOpKind::TaggedIndex, value as u32 as usize)
    }

    /// TODO(nicohartmann): Maybe we should replace all uses of `HeapConstant` with
    /// `HeapConstant[No|Maybe]?Hole` version.
    #[inline]
    pub unsafe fn heap_constant_assembler(this: *mut Self, value: Handle<HeapObject>) -> V<HeapObject> {
        Self::canonicalize_embedded_builtins_constant_if_needed(this, value);
        V::from_op_index(Self::reduce_if_reachable_constant_4::<ConstantOpStorage>(
            this,
            ConstantOpKind::HeapObject,
            ConstantOpStorage::from_heap_object(value),
        ))
    }

    #[inline]
    pub unsafe fn truncate_float64_to_int32_overflow_undefined(
        this: *mut Self,
        input: ConstOrV<Float64, f64>,
    ) -> V<Word32> {
        V::from_op_index(Self::reduce_if_reachable_change_4::<Float64, FloatRepresentation, WordRepresentation>(
            this,
            Self::resolve_float64_float64(this, &raw const input),
            ChangeOpKind::SignedFloatTruncateOverflowToMin,
            ChangeOpAssumption::NoOverflow,
            V::<Float64>::REP,
            V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn truncate_float64_to_uint64_overflow_to_min(
        this: *mut Self,
        input: ConstOrV<Float64, f64>,
    ) -> V<Word64> {
        V::from_op_index(Self::reduce_if_reachable_change_4::<Float64, FloatRepresentation, WordRepresentation>(
            this,
            Self::resolve_float64_float64(this, &raw const input),
            ChangeOpKind::UnsignedFloatTruncateOverflowToMin,
            ChangeOpAssumption::NoAssumption,
            V::<Float64>::REP,
            V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn truncate_float64_to_uint32_overflow_undefined_2(
        this: *mut Self,
        input: ConstOrV<Float64, f64>,
    ) -> V<Word32> {
        V::from_op_index(Self::reduce_if_reachable_change_4::<Float64, FloatRepresentation, WordRepresentation>(
            this,
            Self::resolve_float64_float64(this, &raw const input),
            ChangeOpKind::UnsignedFloatTruncateOverflowToMin,
            ChangeOpAssumption::NoOverflow,
            V::<Float64>::REP,
            V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn retain_assembler(this: *mut Self, value: V<Object>) {
        Self::reduce_if_reachable_retain_2(this, value);
    }

    #[inline]
    pub unsafe fn frame_pointer_assembler(this: *mut Self) -> V<Word64> {
        V::<Word64>::from_op_index(Self::reduce_if_reachable_frame_constant(this, FrameConstantOpKind::FramePointer))
    }

    #[inline]
    pub unsafe fn deoptimize_deoptimize_reason_assembler(
        this: *mut Self,
        frame_state: V<EagerFrameState>,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
    ) {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return;
        }
        let zone = Graph::graph_zone(AssemblerMachineLoweringReducer::output_graph(Self::asm(this)));
        let params = Zone::make::<DeoptimizeParameters>(zone, DeoptimizeParameters::new(reason, *feedback))
            as *const DeoptimizeParameters;
        Self::deoptimize_2(this, frame_state, params);
    }

    #[inline]
    pub unsafe fn string_at_machine_lowering_reducer(
        this: *mut Self,
        string: V<String>,
        position: V<Word64>,
        kind: StringAtOpKind,
    ) -> V<Word32> {
        V::<Word32>::from_op_index(Self::reduce_if_reachable_string_at_2(this, string, position, kind))
    }

    #[inline]
    pub unsafe fn string_char_code_at_machine_lowering_reducer(
        this: *mut Self,
        string: V<String>,
        position: V<Word64>,
    ) -> V<Word32> {
        Self::string_at_machine_lowering_reducer(this, string, position, StringAtOpKind::CharCode)
    }

    #[inline]
    pub unsafe fn string_length_machine_lowering_reducer(this: *mut Self, string: V<String>) -> V<Word32> {
        V::<Word32>::from_op_index(Self::reduce_if_reachable_string_length_2(this, string))
    }

    #[inline]
    pub unsafe fn assume_map_assembler(this: *mut Self, heap_object: V<HeapObject>, maps: ZoneCompactSet<MapRef>) {
        Self::reduce_if_reachable_assume_map_2(this, heap_object, maps);
    }

    #[inline]
    pub unsafe fn seq_one_byte_string_map_constant(this: *mut Self) -> V<Map> {
        Self::load_root::<Map, { RootIndex::SeqOneByteStringMap as u16 }>(this)
    }

    #[inline]
    pub unsafe fn seq_two_byte_string_map_constant(this: *mut Self) -> V<Map> {
        Self::load_root::<Map, { RootIndex::SeqTwoByteStringMap as u16 }>(this)
    }

    #[inline]
    pub unsafe fn the_hole_constant(this: *mut Self) -> V<TheHole> {
        Self::load_root::<TheHole, { RootIndex::TheHoleValue as u16 }>(this)
    }

    #[inline]
    pub unsafe fn is_the_hole(this: *mut Self, value: V<Object>) -> V<Word32> {
        Self::tagged_equal(
            this,
            V::<MaybeObject>::from_v::<Object>(value),
            V::<MaybeObject>::from_v::<TheHole>(Self::the_hole_constant(this)),
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_assume_map_2(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_assume_map_2::<V<HeapObject>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_change_or_deopt_2(
        this: *mut Self,
        args: V<Untagged>,
        args_2: V<EagerFrameState>,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<EmitProjectionReducer<Self>>::reduce_change_or_deopt(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            &raw const args_5,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_comment(this: *mut Self, args: *const i8) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_comment_3(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), args)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_compare_maps(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: OptionalV<Map>,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<EmitProjectionReducer<Self>>::reduce_compare_maps(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            &raw const args_3,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_convert(
        this: *mut Self,
        args: V<Object>,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<EmitProjectionReducer<Self>>::reduce_convert(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_convert_untagged_to_js_primitive(
        this: *mut Self,
        args: V<Untagged>,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<EmitProjectionReducer<Self>>::reduce_convert_untagged_to_js_primitive(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_deoptimize_if_2(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<EagerFrameState>,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<EmitProjectionReducer<Self>>::reduce_deoptimize_if(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_float_is(
        this: *mut Self,
        args: V<Float>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<EmitProjectionReducer<Self>>::reduce_float_is(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_float_unary_args_float64_2(
        this: *mut Self,
        args: V<Float64>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<EmitProjectionReducer<Self>>::reduce_float_unary(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Float>::from_v::<Float64>(args),
            args_2,
            args_3,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_frame_constant(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_frame_constant_3(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_object_is_2(
        this: *mut Self,
        args: V<Object>,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<EmitProjectionReducer<Self>>::reduce_object_is(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_retain_2(this: *mut Self, args: V<Object>) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_retain_2::<V<Object>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_string_at_2(
        this: *mut Self,
        args: V<String>,
        args_2: V<Word64>,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<EmitProjectionReducer<Self>>::reduce_string_at(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_string_length_2(this: *mut Self, args: V<String>) -> OpIndex {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<EmitProjectionReducer<Self>>::reduce_string_length(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
        )
        .base
    }
}

impl AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer {
    #[inline]
    pub unsafe fn int64_add_check_overflow(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word64, usize>,
    ) -> V<Tuple<Word64, Word32>> {
        V::<Tuple<Word64, Word32>>::from_op_index(Self::reduce_if_reachable_overflow_checked_binop_args_2::<Word64>(
            this,
            Self::resolve_word64_word64(this, &raw const left),
            Self::resolve_word64_word64(this, &raw const right),
            OverflowCheckedBinopOpKind::SignedAdd,
            V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn int64_sub_check_overflow(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word64, usize>,
    ) -> V<Tuple<Word64, Word32>> {
        V::<Tuple<Word64, Word32>>::from_op_index(Self::reduce_if_reachable_overflow_checked_binop_args_2::<Word64>(
            this,
            Self::resolve_word64_word64(this, &raw const left),
            Self::resolve_word64_word64(this, &raw const right),
            OverflowCheckedBinopOpKind::SignedSub,
            V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_c_move(
        this: *mut Self,
        cond: ConstOrV<Word32, u32>,
        vtrue: ConstOrV<Word32, u32>,
        vfalse: ConstOrV<Word32, u32>,
    ) -> V<Word32> {
        Self::select_2::<Word32>(
            this,
            ConstOrV::<Word32, u32>::from_v(Self::resolve_word32_word32(this, &raw const cond)),
            Self::resolve_word32_word32(this, &raw const vtrue),
            Self::resolve_word32_word32(this, &raw const vfalse),
            RegisterRepresentation::word32(),
            BranchHint::None,
            SelectOpImplementation::ForceCMove,
        )
    }

    #[inline]
    pub unsafe fn word64_c_move(
        this: *mut Self,
        cond: ConstOrV<Word32, u32>,
        vtrue: ConstOrV<Word64, usize>,
        vfalse: ConstOrV<Word64, usize>,
    ) -> V<Word64> {
        Self::select_2::<Word64>(
            this,
            ConstOrV::<Word32, u32>::from_v(Self::resolve_word32_word32(this, &raw const cond)),
            Self::resolve_word64_word64(this, &raw const vtrue),
            Self::resolve_word64_word64(this, &raw const vfalse),
            RegisterRepresentation::word64(),
            BranchHint::None,
            SelectOpImplementation::ForceCMove,
        )
    }

    #[inline]
    pub unsafe fn simd128_binop_load_store_simplification_reducer(
        this: *mut Self,
        left: V<Simd128>,
        right: V<Simd128>,
        kind: Simd128BinopOpKind,
    ) -> V<Simd128> {
        V::<Simd128>::from_op_index(Self::reduce_if_reachable_simd128_binop_2(this, left, right, kind))
    }

    #[inline]
    pub unsafe fn simd128_ternary(
        this: *mut Self,
        first: V<Simd128>,
        second: V<Simd128>,
        third: V<Simd128>,
        kind: Simd128TernaryOpKind,
    ) -> V<Simd128> {
        V::<Simd128>::from_op_index(Self::reduce_if_reachable_simd128_ternary_2(this, first, second, third, kind))
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_simd128_binop_2(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Simd128>,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        if AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer<Self>>::reduce_simd128_binop(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_simd128_load_transform(
        this: *mut Self,
        args: V<Word64>,
        args_2: V<Word64>,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        if AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_simd128_load_transform_2::<V<Word64>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_simd128_ternary_2(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Simd128>,
        args_3: V<Simd128>,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        if AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_simd128_ternary_2::<V<Simd128>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_word64_mul_wide(
        this: *mut Self,
        args: V<Word64>,
        args_2: V<Word64>,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        if AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_word64_mul_wide_2::<V<Word64>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_word_unary_word32(
        this: *mut Self,
        args: V<Word32>,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        if AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_word_unary_2::<V<Word32>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }
}

impl AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer {
    #[inline]
    pub unsafe fn store_load_store_simplification_reducer(
        this: *mut Self,
        base: OpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        offset: i32,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) {
        Self::store_optional_op_index_op_index_3::<EmitProjectionReducer<Self>>(
            this,
            base,
            OptionalOpIndex::from_op_index(OpIndex::invalid()),
            value,
            kind,
            stored_rep,
            write_barrier,
            offset,
            0,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        );
    }

    /// TODO(chromium:331100916): remove this overload once Turboshaft has been
    /// entirely V<>ified.
    #[inline]
    pub unsafe fn select_op_index(
        this: *mut Self,
        cond: ConstOrV<Word32, u32>,
        vtrue: OpIndex,
        vfalse: OpIndex,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> OpIndex {
        Self::select_2::<Any>(
            this,
            cond,
            V::<Any>::cast_op_index(vtrue),
            V::<Any>::cast_op_index(vfalse),
            rep,
            hint,
            implem,
        )
        .base
    }
}

impl AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor {
    #[inline]
    pub unsafe fn load_root_register_graph_visitor(this: *mut Self) -> OpIndex {
        Self::reduce_if_reachable_load_root_register_assembler(this)
    }

    #[inline]
    pub unsafe fn frame_state_graph_visitor(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        inlined: bool,
        data: *const FrameStateData,
    ) -> V<AnyFrameState> {
        V::<AnyFrameState>::cast_op_index(Self::reduce_if_reachable_frame_state_assembler(this, inputs, inlined, data))
    }

    #[inline]
    pub unsafe fn make_tuple_graph_visitor(this: *mut Self, indices: ConstVector<V<Any>>) -> V<Any> {
        V::<Any>::from_op_index(Self::reduce_if_reachable_make_tuple_assembler(this, indices))
    }

    /// catch_block_begin should always be the 1st operation of a catch handler, and
    /// returns the value of the exception that was caught. Because of split-edge
    /// form, catch handlers cannot have multiple predecessors (since their
    /// predecessors always end with CheckException, which has 2 successors). As
    /// such, when multiple CheckException go to the same catch handler,
    /// Assembler::AddPredecessor and Assembler::split_edge take care of introducing
    /// additional intermediate catch handlers, which are then wired to the
    /// original catch handler. When calling `__ catch_block_begin` at the begining
    /// of the original catch handler, a Phi of the catch_block_begin of the
    /// predecessors is emitted instead. Here is an example:
    ///
    /// Initial graph:
    ///
    ///                   + B1 ----------------+
    ///                   | ...                |
    ///                   | 1: CallOp(...)     |
    ///                   | 2: CheckException  |
    ///                   +--------------------+
    ///                     /              \
    ///                    /                \
    ///                   /                  \
    ///     + B2 ----------------+        + B3 ----------------+
    ///     | 3: DidntThrow(1)   |        | 4: catch_block_begin |
    ///     |  ...               |        | 5: SomeOp(4)       |
    ///     |  ...               |        | ...                |
    ///     +--------------------+        +--------------------+
    ///                   \                  /
    ///                    \                /
    ///                     \              /
    ///                   + B4 ----------------+
    ///                   | 6: Phi(3, 4)       |
    ///                   |  ...               |
    ///                   +--------------------+
    ///
    ///
    /// Let's say that we lower the CallOp to 2 throwing calls. We'll thus get:
    ///
    ///
    ///                             + B1 ----------------+
    ///                             | ...                |
    ///                             | 1: CallOp(...)     |
    ///                             | 2: CheckException  |
    ///                             +--------------------+
    ///                               /              \
    ///                              /                \
    ///                             /                  \
    ///               + B2 ----------------+        + B4 ----------------+
    ///               | 3: DidntThrow(1)   |        | 7: catch_block_begin |
    ///               | 4: CallOp(...)     |        | 8: Goto(B6)        |
    ///               | 5: CheckException  |        +--------------------+
    ///               +--------------------+                        \
    ///                   /              \                           \
    ///                  /                \                           \
    ///                 /                  \                           \
    ///     + B3 ----------------+        + B5 ----------------+       |
    ///     | 6: DidntThrow(4)   |        | 9: catch_block_begin |       |
    ///     |  ...               |        | 10: Goto(B6)       |       |
    ///     |  ...               |        +--------------------+       |
    ///     +--------------------+                   \                 |
    ///                    \                          \                |
    ///                     \                          \               |
    ///                      \                      + B6 ----------------+
    ///                       \                     | 11: Phi(7, 9)      |
    ///                        \                    | 12: SomeOp(11)     |
    ///                         \                   | ...                |
    ///                          \                  +--------------------+
    ///                           \                     /
    ///                            \                   /
    ///                             \                 /
    ///                           + B7 ----------------+
    ///                           | 6: Phi(6, 11)      |
    ///                           |  ...               |
    ///                           +--------------------+
    ///
    /// Note B6 in the output graph corresponds to B3 in the input graph and that
    /// `11: Phi(7, 9)` was emitted when calling `catch_block_begin` in order to map
    /// `4: catch_block_begin` from the input graph.
    ///
    /// Besides AddPredecessor and split_edge in Assembler, most of the machinery to
    /// make this work is in ReducerBase (in particular,
    /// `REDUCE(catch_block_begin)`, `REDUCE(Call)`, `REDUCE(CheckException)` and
    /// `catch_if_in_catch_scope`).
    #[inline]
    pub unsafe fn catch_block_begin_dead_code_elimination_reducer(this: *mut Self) -> V<Object> {
        V::<Object>::from_op_index(Self::reduce_if_reachable_catch_block_begin_dead_code_elimination_reducer(this))
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_catch_block_begin_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        if AssemblerDeadCodeEliminationReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<EmitProjectionReducer<Self>>::reduce_catch_block_begin_3(rt::base_after::<
            AssemblerData,
            _,
            _,
        >(Self::asm(this)))
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_frame_state_assembler(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        if AssemblerDeadCodeEliminationReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<EmitProjectionReducer<Self>>::reduce_frame_state_4::<ConstVector<OpIndex>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_load_root_register_assembler(this: *mut Self) -> OpIndex {
        if AssemblerDeadCodeEliminationReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<EmitProjectionReducer<Self>>::reduce_load_root_register_dead_code_elimination_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_make_tuple_assembler(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        if AssemblerDeadCodeEliminationReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<EmitProjectionReducer<Self>>::reduce_make_tuple_4::<ConstVector<V<Any>>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
        )
    }
}

impl AssemblerOpInterfaceValueNumberingReducer {
    #[inline]
    pub unsafe fn catch_block_begin_value_numbering_reducer(this: *mut Self) -> V<Object> {
        V::<Object>::from_op_index(Self::reduce_if_reachable_catch_block_begin_value_numbering_reducer(this))
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_catch_block_begin_value_numbering_reducer(this: *mut Self) -> OpIndex {
        if AssemblerValueNumberingReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        EmitProjectionReducer::<ValueNumberingReducer<Self>>::reduce_catch_block_begin_assembler_value_numbering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this))).base
    }
}

impl AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer {
    #[inline]
    pub unsafe fn goto_machine_optimization_reducer(this: *mut Self, destination: *mut Block) {
        let is_backedge = Block::is_bound(destination);
        Self::goto_with_is_backedge_machine_optimization_reducer(this, destination, is_backedge);
    }

    #[inline]
    pub unsafe fn goto_with_is_backedge_machine_optimization_reducer(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) {
        Self::reduce_if_reachable_goto_machine_optimization_reducer(this, destination, is_backedge);
    }

    #[inline]
    pub unsafe fn branch_word32_branch_elimination_reducer(
        this: *mut Self,
        condition: V<Word32>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) {
        Self::reduce_if_reachable_branch_branch_elimination_reducer(this, condition, if_true, if_false, hint);
    }

    #[inline]
    pub unsafe fn branch_branch_elimination_reducer(
        this: *mut Self,
        condition: ConditionWithHint,
        if_true: *mut Block,
        if_false: *mut Block,
    ) {
        Self::branch_word32_branch_elimination_reducer(
            this,
            condition.condition(),
            if_true,
            if_false,
            condition.hint(),
        );
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_branch_branch_elimination_reducer(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        if AssemblerBranchEliminationReducerMachineOptimizationReducer::generating_unreachable_operations(Self::asm(
            this,
        )) {
            return OpIndex::invalid();
        }
        BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducer<Self>>>::reduce_branch(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_goto_machine_optimization_reducer(
        this: *mut Self,
        args: *mut Block,
        args_2: bool,
    ) -> OpIndex {
        if AssemblerBranchEliminationReducerMachineOptimizationReducer::generating_unreachable_operations(Self::asm(
            this,
        )) {
            return OpIndex::invalid();
        }
        VariableReducer::<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<Self>>>>::reduce_goto_stack_bottom(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), args, args_2).base
    }
}

impl AssemblerOpInterfaceBranchEliminationReducerGraphVisitor {
    #[inline]
    pub unsafe fn goto_graph_visitor(this: *mut Self, destination: *mut Block) {
        let is_backedge = Block::is_bound(destination);
        Self::goto_with_is_backedge_graph_visitor(this, destination, is_backedge);
    }

    #[inline]
    pub unsafe fn goto_with_is_backedge_graph_visitor(this: *mut Self, destination: *mut Block, is_backedge: bool) {
        Self::reduce_if_reachable_goto_graph_visitor(this, destination, is_backedge);
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_goto_graph_visitor(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        if AssemblerBranchEliminationReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        VariableReducer::<BranchEliminationReducer<EmitProjectionReducer<Self>>>::reduce_goto_assembler(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
        )
        .base
    }
}

impl AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor {
    #[inline]
    pub unsafe fn branch_word32_machine_optimization_reducer(
        this: *mut Self,
        condition: V<Word32>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) {
        Self::reduce_if_reachable_branch_machine_optimization_reducer(this, condition, if_true, if_false, hint);
    }

    #[inline]
    pub unsafe fn branch_machine_optimization_reducer(
        this: *mut Self,
        condition: ConditionWithHint,
        if_true: *mut Block,
        if_false: *mut Block,
    ) {
        Self::branch_word32_machine_optimization_reducer(
            this,
            condition.condition(),
            if_true,
            if_false,
            condition.hint(),
        );
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_branch_machine_optimization_reducer(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        if AssemblerMachineOptimizationReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineOptimizationReducer::<EmitProjectionReducer<Self>>::reduce_branch_3(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args.base,
            args_2,
            args_3,
            args_4,
        )
        .base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBranchEliminationReducerMachineOptimizationReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: GraphVisitor<
        BranchEliminationReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerBranchEliminationReducerMachineOptimizationReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<
            BranchEliminationReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                >,
            >,
        >::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<
            BranchEliminationReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                >,
            >,
        >::construct::<Self, Self, (), Self, Self, List1ReducerBase, List1ReducerBase, Self, (), ()>(
            rt::base_after::<AssemblerData, _, _>(this),
        );
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    /// When analyzers detect that an operation is dead, they replace its opcode by
    /// Dead in-place, and thus need to have a non-const input graph.
    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    // This condition is true for any compiler except GCC.

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1ReducerBase>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            BranchEliminationReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                >,
            >,
        >::bind_3::<Self, List1ReducerBase>(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    /// TODO(nicohartmann@): Remove this.
    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    /// Every loop should be finalized once, after it is certain that no backedge
    /// can be added anymore.
    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    /// ReduceProjection eliminates projections to tuples and returns the
    /// corresponding tuple input instead. We do this at the top of the stack to
    /// avoid passing this Projection around needlessly. This is in particular
    /// important to ValueNumberingReducer, which assumes that it's at the bottom
    /// of the stack, and that the BaseReducer will actually emit an Operation. If
    /// we put this projection-to-tuple-simplification in the BaseReducer, then
    /// this assumption of the ValueNumberingReducer will break.
    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::matcher(
            (GraphVisitor::<
                BranchEliminationReducer<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                >,
            >::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_projection_any_2(rt::base_after::<AssemblerData, _, GraphVisitor<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>>>(this) as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, tuple, index, rep))
    }

    /// Adds {source} to the predecessors of {destination}.
    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    /// Insert a new Block between {source} and {destination}, in order to maintain
    /// the split-edge form.
    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::catch_block_begin_2(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::goto_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::catch_block_begin_2(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::goto_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::goto_machine_optimization_reducer(
            rt::base_after::<AssemblerData, _, _>(this),
            destination,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBranchEliminationReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: GraphVisitor<
        BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
    >,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerBranchEliminationReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<
            BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
        >::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<
            BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
        >::construct::<Self, Self, (), Self, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(
            this,
        ));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
        >::bind_3::<Self, List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::matcher(
            (GraphVisitor::<
                BranchEliminationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                >,
            >::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::reduce_projection_any_2(
                rt::base_after::<
                    AssemblerData,
                    _,
                    GraphVisitor<
                        BranchEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                        >,
                    >,
                >(this)
                    as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                tuple,
                index,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::goto_graph_visitor(
                        rt::base_after::<AssemblerData, _, _>(this),
                        destination,
                    );
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::goto_graph_visitor(
                        rt::base_after::<AssemblerData, _, _>(this),
                        destination,
                    );
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::goto_graph_visitor(
            rt::base_after::<AssemblerData, _, _>(this),
            destination,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerDeadCodeEliminationReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: GraphVisitor<
        DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>,
    >,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerDeadCodeEliminationReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<
            DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >,
        >::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<
            DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >,
        >::construct::<Self, Self, (), Self, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(
            this,
        ));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >,
        >::bind_2::<Self, List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor::matcher(
            (GraphVisitor::<
                DeadCodeEliminationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
                >,
            >::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::reduce_projection_any_dead_code_elimination_reducer(
            rt::base_after::<
                AssemblerData,
                _,
                GraphVisitor<
                    DeadCodeEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
                    >,
                >,
            >(this)
                as *mut UniformReducerAdapter<
                    EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
                >,
            tuple,
            index,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor::catch_block_begin_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor::goto_2::<
                        DeadCodeEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
                        >,
                        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor::catch_block_begin_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor::goto_2::<
                        DeadCodeEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
                        >,
                        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor::goto_2::<
            DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >,
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerDuplicationOptimizationReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: GraphVisitor<
        DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
    >,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerDuplicationOptimizationReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<
            DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
        >::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<
            DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
        >::construct::<Self, (), (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(this));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
        >::bind_2::<Self, List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceDuplicationOptimizationReducer::matcher(
            (GraphVisitor::<
                DuplicationOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                >,
            >::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceDuplicationOptimizationReducer,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceDuplicationOptimizationReducer>::reduce_projection_any_2(
                rt::base_after::<
                    AssemblerData,
                    _,
                    GraphVisitor<
                        DuplicationOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                        >,
                    >,
                >(this)
                    as *mut UniformReducerAdapter<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                tuple,
                index,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceDuplicationOptimizationReducer::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(this));
                    AssemblerOpInterfaceDuplicationOptimizationReducer::goto_2::<
                        DuplicationOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                        >,
                        AssemblerOpInterfaceDuplicationOptimizationReducer,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceDuplicationOptimizationReducer::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(this));
                    AssemblerOpInterfaceDuplicationOptimizationReducer::goto_2::<
                        DuplicationOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                        >,
                        AssemblerOpInterfaceDuplicationOptimizationReducer,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceDuplicationOptimizationReducer::goto_2::<
            DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
            AssemblerOpInterfaceDuplicationOptimizationReducer,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerInstructionSelectionNormalizationReducerGraphVisitor {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: GraphVisitor<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
        >,
    >,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerInstructionSelectionNormalizationReducerGraphVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
            >,
        >::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
            >,
        >::construct::<Self, (), (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(this));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
            >,
        >::bind_2::<Self, List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor::matcher(
            (GraphVisitor::<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
                >,
            >::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
        >::reduce_projection_any_2(
            rt::base_after::<
                AssemblerData,
                _,
                GraphVisitor<
                    InstructionSelectionNormalizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
                    >,
                >,
            >(this)
                as *mut UniformReducerAdapter<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
            tuple,
            index,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor::catch_block_begin_2(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor::goto_2::<
                        InstructionSelectionNormalizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
                            >,
                        >,
                        AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor::catch_block_begin_2(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor::goto_2::<
                        InstructionSelectionNormalizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
                            >,
                        >,
                        AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor::goto_2::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
            >,
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerLateLoadEliminationReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: GraphVisitor<
        LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>,
    >,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerLateLoadEliminationReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
        >::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
        >::construct::<Self, Self, (), Self, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(
            this,
        ));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
        >::bind_2::<Self, List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor::matcher(
            (GraphVisitor::<
                LateLoadEliminationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
                >,
            >::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>::reduce_projection_any_2(rt::base_after::<AssemblerData, _, GraphVisitor<LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>>>(this) as *mut UniformReducerAdapter<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>, tuple, index, rep))
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor::goto_2::<
                        LateLoadEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
                        >,
                        AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor::goto_2::<
                        LateLoadEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
                        >,
                        AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor::goto_2::<
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
            AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerLoadStoreSimplificationReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: GraphVisitor<
        LoadStoreSimplificationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
        >,
    >,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerLoadStoreSimplificationReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
            >,
        >::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
            >,
        >::construct::<Self, Self, (), Self, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(
            this,
        ));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
            >,
        >::bind_2::<Self, List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor::matcher(
            (GraphVisitor::<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
                >,
            >::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>::reduce_projection_any_2(rt::base_after::<AssemblerData, _, GraphVisitor<LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>>>>(this) as *mut UniformReducerAdapter<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>, tuple, index, rep))
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor::catch_block_begin_2(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor::goto_2::<
                        LoadStoreSimplificationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
                        >,
                        AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor::catch_block_begin_2(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor::goto_2::<
                        LoadStoreSimplificationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
                        >,
                        AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor::goto_2::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
            >,
            AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerLoopPeelingReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: GraphVisitor<LoopPeelingReducerAssembler>,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerLoopPeelingReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<LoopPeelingReducerAssembler>::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<LoopPeelingReducerAssembler>::construct::<Self, (), (), (), (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(this),
        );
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<LoopPeelingReducerAssembler>::bind_2::<Self, List1GraphEmitter>(
            rt::base_after::<AssemblerData, _, _>(this),
            block,
        );
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceLoopPeelingReducerGraphVisitor::matcher(
            (GraphVisitor::<LoopPeelingReducerAssembler>::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this))
                as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceLoopPeelingReducerGraphVisitor,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceLoopPeelingReducerGraphVisitor>::reduce_projection_any_2(
                rt::base_after::<AssemblerData, _, GraphVisitor<LoopPeelingReducerAssembler>>(this)
                    as *mut UniformReducerAdapter<AssemblerOpInterfaceLoopPeelingReducerGraphVisitor>,
                tuple,
                index,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceLoopPeelingReducerGraphVisitor::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(this));
                    AssemblerOpInterfaceLoopPeelingReducerGraphVisitor::goto_2::<
                        LoopPeelingReducerAssembler,
                        AssemblerOpInterfaceLoopPeelingReducerGraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceLoopPeelingReducerGraphVisitor::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(this));
                    AssemblerOpInterfaceLoopPeelingReducerGraphVisitor::goto_2::<
                        LoopPeelingReducerAssembler,
                        AssemblerOpInterfaceLoopPeelingReducerGraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceLoopPeelingReducerGraphVisitor::goto_2::<
            LoopPeelingReducerAssembler,
            AssemblerOpInterfaceLoopPeelingReducerGraphVisitor,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerMachineLoweringReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack:
        GraphVisitor<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerMachineLoweringReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>::construct::<Self, Self, (), Self, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(this));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_loop_header(this: *mut Self) -> *mut Block {
        Graph::new_loop_header(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>::bind_2::<Self, List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceMachineLoweringReducer::matcher((GraphVisitor::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8).add(size_of::<AssemblerData>()) as *const AssemblerOpInterfaceMachineLoweringReducer)).try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineLoweringReducer>::reduce_projection_any_2(
            rt::base_after::<
                AssemblerData,
                _,
                GraphVisitor<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>,
            >(this) as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineLoweringReducer>,
            tuple,
            index,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceMachineLoweringReducer::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(this));
                    AssemblerOpInterfaceMachineLoweringReducer::goto_2::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerOpInterfaceMachineLoweringReducer,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceMachineLoweringReducer::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(this));
                    AssemblerOpInterfaceMachineLoweringReducer::goto_2::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerOpInterfaceMachineLoweringReducer,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceMachineLoweringReducer::goto_2::<
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
            AssemblerOpInterfaceMachineLoweringReducer,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerMachineOptimizationReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: GraphVisitor<
        MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>,
    >,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerMachineOptimizationReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
            >,
        >::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
            >,
        >::construct::<Self, Self, List1GraphEmitter, Self, List1GraphEmitter, (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(this),
        );
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
            >,
        >::bind_2::<Self, List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::matcher(
            (GraphVisitor::<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                >,
            >::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_projection_any_2(rt::base_after::<AssemblerData, _, GraphVisitor<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>>>(this) as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, tuple, index, rep))
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::goto_2::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                        >,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::goto_2::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                        >,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::goto_2::<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
            >,
            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerSelectLoweringReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack:
        GraphVisitor<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>>,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerSelectLoweringReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>>::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>>::construct::<Self, (), (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(this));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>>::bind_2::<
            Self,
            List1GraphEmitter,
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceSelectLoweringReducer::matcher((GraphVisitor::<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>>::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8).add(size_of::<AssemblerData>()) as *const AssemblerOpInterfaceSelectLoweringReducer)).try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceSelectLoweringReducer>::reduce_projection_any_2(
            rt::base_after::<
                AssemblerData,
                _,
                GraphVisitor<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>>,
            >(this) as *mut UniformReducerAdapter<AssemblerOpInterfaceSelectLoweringReducer>,
            tuple,
            index,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceSelectLoweringReducer::catch_block_begin_2(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceSelectLoweringReducer::goto_2::<
                        SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>,
                        AssemblerOpInterfaceSelectLoweringReducer,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceSelectLoweringReducer::catch_block_begin_2(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceSelectLoweringReducer::goto_2::<
                        SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>,
                        AssemblerOpInterfaceSelectLoweringReducer,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceSelectLoweringReducer::goto_2::<
            SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>,
            AssemblerOpInterfaceSelectLoweringReducer,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerStoreStoreEliminationReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: GraphVisitor<
        StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
    >,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerStoreStoreEliminationReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<
            StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
        >::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<
            StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
        >::construct::<Self, Self, (), Self, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(
            this,
        ));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
        >::bind_2::<Self, List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceStoreStoreEliminationReducer::matcher(
            (GraphVisitor::<
                StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
            >::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8)
                .add(size_of::<AssemblerData>()) as *const AssemblerOpInterfaceStoreStoreEliminationReducer,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceStoreStoreEliminationReducer>::reduce_projection_any_2(
                rt::base_after::<
                    AssemblerData,
                    _,
                    GraphVisitor<
                        StoreStoreEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>,
                        >,
                    >,
                >(this) as *mut UniformReducerAdapter<AssemblerOpInterfaceStoreStoreEliminationReducer>,
                tuple,
                index,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceStoreStoreEliminationReducer::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(this));
                    AssemblerOpInterfaceStoreStoreEliminationReducer::goto_2::<
                        StoreStoreEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>,
                        >,
                        AssemblerOpInterfaceStoreStoreEliminationReducer,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceStoreStoreEliminationReducer::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(this));
                    AssemblerOpInterfaceStoreStoreEliminationReducer::goto_2::<
                        StoreStoreEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>,
                        >,
                        AssemblerOpInterfaceStoreStoreEliminationReducer,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceStoreStoreEliminationReducer::goto_2::<
            StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
            AssemblerOpInterfaceStoreStoreEliminationReducer,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerValueNumberingReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack:
        GraphVisitor<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerValueNumberingReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>::construct::<Self, (), (), Self, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(this));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>::bind::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
            Self,
            List1GraphEmitter,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceValueNumberingReducer::matcher((GraphVisitor::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8).add(size_of::<AssemblerData>()) as *const AssemblerOpInterfaceValueNumberingReducer)).try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::reduce_projection_any_2(rt::base_after::<AssemblerData, _, GraphVisitor<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>>(this) as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>, tuple, index, rep))
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceValueNumberingReducer::catch_block_begin_value_numbering_reducer(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceValueNumberingReducer::goto_2::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>,
                        ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceValueNumberingReducer::catch_block_begin_value_numbering_reducer(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceValueNumberingReducer::goto_2::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>,
                        ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceValueNumberingReducer::goto_2::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>,
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerWasmLoadEliminationReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: GraphVisitor<
        WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>,
    >,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerWasmLoadEliminationReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GraphVisitor::<
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
        >::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        GraphVisitor::<
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
        >::construct::<Self, Self, (), Self, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(
            this,
        ));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { Graph::graph_zone(Self::output_graph(this)) }

    #[inline]
    pub unsafe fn modifiable_input_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
        >::bind_2::<Self, List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn set_current_origin(this: *mut Self, operation_origin: OpIndex) {
        (*this).current_operation_origin = V::<AnyOrNone>::from_op_index(operation_origin);
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn set_effect_handlers_for_next_call(this: *mut Self, handlers: Vector<EffectHandler>) {
        (*this).effect_handlers_for_next_call = handlers;
    }

    #[inline]
    pub unsafe fn clear_effect_handlers(this: *mut Self) {
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor::matcher(
            (GraphVisitor::<
                WasmLoadEliminationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
                >,
            >::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>::reduce_projection_any_2(rt::base_after::<AssemblerData, _, GraphVisitor<WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>>>(this) as *mut UniformReducerAdapter<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>, tuple, index, rep))
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor::goto_2::<
                        WasmLoadEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
                        >,
                        AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor::catch_block_begin_2(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor::goto_2::<
                        WasmLoadEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
                        >,
                        AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor::goto_2::<
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
            AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: LoadStoreSimplificationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >,
        >,
    >,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LoadStoreSimplificationReducer::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                >,
            >,
        >::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        *rt::base_after::<
            AssemblerData,
            _,
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                    >,
                >,
            >,
        >(this) = rt::zeroed!(
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                    >,
                >,
            >
        );
        LoadStoreSimplificationReducer::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                >,
            >,
        >::construct::<Self, (), ()>(rt::base_after::<AssemblerData, _, _>(this));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn new_loop_header(this: *mut Self) -> *mut Block {
        Graph::new_loop_header(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::matcher((LoadStoreSimplificationReducer::<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>>>::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8).add(size_of::<AssemblerData>()) as *const AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer)).try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >::reduce_projection_any_2(
            rt::base_after::<
                AssemblerData,
                _,
                LoadStoreSimplificationReducer<
                    InstructionSelectionNormalizationReducer<
                        EmitProjectionReducer<
                            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                        >,
                    >,
                >,
            >(this)
                as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                >,
            tuple,
            index,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::catch_block_begin_2(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::goto_5(
                        rt::base_after::<AssemblerData, _, _>(this),
                        destination,
                    );
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::catch_block_begin_2(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::goto_5(
                        rt::base_after::<AssemblerData, _, _>(this),
                        destination,
                    );
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::goto_5(
            rt::base_after::<AssemblerData, _, _>(this),
            destination,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerLoadStoreSimplificationReducer_2 {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: LoadStoreSimplificationReducer<
        EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>,
    >,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerLoadStoreSimplificationReducer_2 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LoadStoreSimplificationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>,
        >::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        *rt::base_after::<
            AssemblerData,
            _,
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>,
            >,
        >(this) = rt::zeroed!(
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>,
            >
        );
        LoadStoreSimplificationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>,
        >::construct::<Self, (), ()>(rt::base_after::<AssemblerData, _, _>(this));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1_3>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1_3>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::matcher(
            (LoadStoreSimplificationReducer::<
                EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::asm::<Self>(rt::base_after::<AssemblerData, _, _>(this)) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>::reduce_projection_any_2(rt::base_after::<AssemblerData, _, LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>>>(this) as *mut UniformReducerAdapter<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>, tuple, index, rep))
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::catch_block_begin_2(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::goto_5(
                        rt::base_after::<AssemblerData, _, _>(this),
                        destination,
                    );
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::catch_block_begin_2(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::goto_5(
                        rt::base_after::<AssemblerData, _, _>(this),
                        destination,
                    );
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::goto_5(
            rt::base_after::<AssemblerData, _, _>(this),
            destination,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerVariableReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerVariableReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>::destroy(rt::base_after::<
            AssemblerData,
            _,
            _,
        >(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        *rt::base_after::<
            AssemblerData,
            _,
            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>,
        >(this) = rt::zeroed!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>);
        VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>::construct::<
            Self,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn new_loop_header(this: *mut Self) -> *mut Block {
        Graph::new_loop_header(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1_3>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1_3>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>::bind::<Self, List1_3>(
            rt::base_after::<AssemblerData, _, _>(this),
            block,
        );
        true
    }

    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterfaceVariableReducer::matcher(
            (VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>::asm::<Self>(
                rt::base_after::<AssemblerData, _, _>(this),
            ) as *const u8)
                .add(size_of::<AssemblerData>()) as *const AssemblerOpInterfaceVariableReducer,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceVariableReducer>::reduce_projection_any_2(
            rt::base_after::<
                AssemblerData,
                _,
                VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>,
            >(this) as *mut UniformReducerAdapter<AssemblerOpInterfaceVariableReducer>,
            tuple,
            index,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceVariableReducer::catch_block_begin_2(rt::base_after::<AssemblerData, _, _>(
                        this,
                    ));
                    AssemblerOpInterfaceVariableReducer::goto_2::<
                        EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                        AssemblerOpInterfaceVariableReducer,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceVariableReducer::catch_block_begin_2(rt::base_after::<AssemblerData, _, _>(
                        this,
                    ));
                    AssemblerOpInterfaceVariableReducer::goto_2::<
                        EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                        AssemblerOpInterfaceVariableReducer,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceVariableReducer::goto_2::<
            EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
            AssemblerOpInterfaceVariableReducer,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl rt::Destroy for AssemblerBranchEliminationReducerMachineOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerBranchEliminationReducerMachineOptimizationReducer) {
        AssemblerBranchEliminationReducerMachineOptimizationReducer::destroy(this)
    }
}

impl rt::Destroy for AssemblerBranchEliminationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerBranchEliminationReducer) { AssemblerBranchEliminationReducer::destroy(this) }
}

impl rt::Destroy for AssemblerDeadCodeEliminationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerDeadCodeEliminationReducer) {
        AssemblerDeadCodeEliminationReducer::destroy(this)
    }
}

impl rt::Destroy for AssemblerDuplicationOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerDuplicationOptimizationReducer) {
        AssemblerDuplicationOptimizationReducer::destroy(this)
    }
}

impl rt::Destroy for AssemblerInstructionSelectionNormalizationReducerGraphVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerInstructionSelectionNormalizationReducerGraphVisitor) {
        AssemblerInstructionSelectionNormalizationReducerGraphVisitor::destroy(this)
    }
}

impl rt::Destroy for AssemblerLateLoadEliminationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerLateLoadEliminationReducer) {
        AssemblerLateLoadEliminationReducer::destroy(this)
    }
}

impl rt::Destroy for AssemblerLoadStoreSimplificationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerLoadStoreSimplificationReducer) {
        AssemblerLoadStoreSimplificationReducer::destroy(this)
    }
}

impl rt::Destroy for AssemblerLoopPeelingReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerLoopPeelingReducer) { AssemblerLoopPeelingReducer::destroy(this) }
}

impl rt::Destroy for AssemblerMachineLoweringReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerMachineLoweringReducer) { AssemblerMachineLoweringReducer::destroy(this) }
}

impl rt::Destroy for AssemblerMachineOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerMachineOptimizationReducer) {
        AssemblerMachineOptimizationReducer::destroy(this)
    }
}

impl rt::Destroy for AssemblerSelectLoweringReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerSelectLoweringReducer) { AssemblerSelectLoweringReducer::destroy(this) }
}

impl rt::Destroy for AssemblerStoreStoreEliminationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerStoreStoreEliminationReducer) {
        AssemblerStoreStoreEliminationReducer::destroy(this)
    }
}

impl rt::Destroy for AssemblerValueNumberingReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerValueNumberingReducer) { AssemblerValueNumberingReducer::destroy(this) }
}

impl rt::Destroy for AssemblerWasmLoadEliminationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerWasmLoadEliminationReducer) {
        AssemblerWasmLoadEliminationReducer::destroy(this)
    }
}

impl CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer> {
    #[inline]
    pub unsafe fn new(
        assembler: *mut AssemblerBranchEliminationReducerMachineOptimizationReducer,
        catch_block: *mut Block,
    ) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl CatchScopeImpl<AssemblerBranchEliminationReducer> {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerBranchEliminationReducer, catch_block: *mut Block) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl CatchScopeImpl<AssemblerDeadCodeEliminationReducer> {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerDeadCodeEliminationReducer, catch_block: *mut Block) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl CatchScopeImpl<AssemblerDuplicationOptimizationReducer> {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerDuplicationOptimizationReducer, catch_block: *mut Block) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor> {
    #[inline]
    pub unsafe fn new(
        assembler: *mut AssemblerInstructionSelectionNormalizationReducerGraphVisitor,
        catch_block: *mut Block,
    ) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl CatchScopeImpl<AssemblerLateLoadEliminationReducer> {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerLateLoadEliminationReducer, catch_block: *mut Block) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl CatchScopeImpl<AssemblerLoadStoreSimplificationReducer> {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerLoadStoreSimplificationReducer, catch_block: *mut Block) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl CatchScopeImpl<AssemblerLoopPeelingReducer> {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerLoopPeelingReducer, catch_block: *mut Block) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl CatchScopeImpl<AssemblerMachineLoweringReducer> {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerMachineLoweringReducer, catch_block: *mut Block) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl CatchScopeImpl<AssemblerMachineOptimizationReducer> {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerMachineOptimizationReducer, catch_block: *mut Block) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl CatchScopeImpl<AssemblerSelectLoweringReducer> {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerSelectLoweringReducer, catch_block: *mut Block) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl CatchScopeImpl<AssemblerStoreStoreEliminationReducer> {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerStoreStoreEliminationReducer, catch_block: *mut Block) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl CatchScopeImpl<AssemblerValueNumberingReducer> {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerValueNumberingReducer, catch_block: *mut Block) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl CatchScopeImpl<AssemblerWasmLoadEliminationReducer> {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerWasmLoadEliminationReducer, catch_block: *mut Block) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}
