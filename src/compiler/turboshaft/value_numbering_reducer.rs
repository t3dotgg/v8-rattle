// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/value-numbering-reducer.h

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::memory;
use crate::lib::array::array;
use crate::lib::bit::bit_ceil;
use crate::lib::optional::optional;
use crate::lib::tuple::{
    TupleArray, TupleArrayType, TupleHandle, TupleLoadOpKindRegisterRepresentation, TupleLoadOpKindWriteBarrierKind,
    TupleNameRefWeakHomomorphicFixedArrayRef, TupleSimd128LaneMemoryOpMode, TupleStructTypeCheckForNull,
    TupleTransitionAndStoreArrayElementOpKind, tuple, tuple_1, tuple_1_3, tuple_1_4, tuple_1_5, tuple_1_6, tuple_4,
    tuple_6,
};
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::hashing::HashValueWithTransition;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1;
use crate::src::base::template_utils::GetOperation;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType,
};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::pipeline::{HashValue, HashValue_2};
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::{fast_hash, index, operations, uniform_reducer_adapter};
use crate::src::compiler::turboshaft::assembler::{
    AddPredecessor, AssemblerAssertTypesReducer, AssemblerBlockInstrumentationReducer, AssemblerData,
    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerIfElseCascadeToSwitchReducer,
    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerLateLoadEliminationReducerMachineOptimizationReducer, AssemblerLoopOptimizationReducer,
    AssemblerLoopPeelingReducerMachineOptimizationReducer,
    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
    AssemblerMachineOptimizationReducerBranchEliminationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerValueNumberingReducer, AssemblerMaglevAssertTypesReducer, AssemblerOpInterface,
    AssemblerOpInterfaceAssertTypesReducer, AssemblerOpInterfaceBlockInstrumentationReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerOpInterfaceIfElseCascadeToSwitchReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoopOptimizationReducer, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer, AssemblerOpInterfaceMaglevAssertTypesReducer,
    AssemblerOpInterfaceSimplifiedOptimizationReducer, AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
    AssemblerOpInterfaceWasmInJSInliningReducer, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerSimplifiedOptimizationReducer, AssemblerTurbolevEarlyLoweringReducer, AssemblerWasmInJSInliningReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, BindReachable, CurrentBlock, CurrentCatchBlock,
    CurrentOperationOrigin, EffectHandlersForNextCall, EmitProjectionReducer, FinalizeBlock, GetSourcePositionFor,
    GraphEmitter, InputGraph, NewBlock, OutputGraph, PhiOpIndex, ReduceCatchBlockBegin_2, ReduceGenericBinop,
    ReduceGenericUnop, ReduceLoadDictionaryField, ReducePhi, ReduceStringLocaleCompareIntl, ReduceStringToCaseIntl,
    ReduceToNumberOrNumeric, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy, PhaseZone};
use crate::src::compiler::turboshaft::copying_phase::{
    ReduceGetContinuationPreservedEmbedderData, ReduceMajorGcForCompilerTesting,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::{DuplicationOptimizationReducer, Get, New};
use crate::src::compiler::turboshaft::fast_hash::{
    FastHashCombine, FastHashCombineGrowFastElementsMode, FastHashCombineOpIndex, Get_2,
    fast_hash_combine_with_v_block_index_usize, fast_hash_combine_with_v_i32_usize,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, RandomAccessStackDominatorNode};
use crate::src::compiler::turboshaft::index::{
    Any, BlockIndex, CallTarget, Float, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, ShadowyOpIndex, Simd128,
    V, Word, Word32,
};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::Bind;
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArgumentsLengthOpKind, ArrayAtomicRMWOp,
    ArrayGetOp, ArrayLengthOp, ArraySetOp, ArraySetOpKind, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicRMWOpBinOp,
    AtomicWord32PairOp, AtomicWord32PairOpKind, BigIntBinopOp, BigIntBinopOpKind, BigIntComparisonOp,
    BigIntComparisonOpKind, BigIntUnaryOp, BigIntUnaryOpKind, BitcastWord32PairToFloat64Op, BranchOp, CallOp,
    CatchBlockBeginOp, ChangeOp, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOp, ChangeOrDeoptOpKind,
    CheckEqualsInternalizedStringOp, CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp, CheckTurboshaftTypeOfOp,
    CheckedClosureOp, CommentOp, CompareMapsOp, ComparisonOp, ComparisonOpKind, ConstantOp, ConstantOpKind,
    ConstantOpStorage, ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOp, ConvertOpKind, ConvertUntaggedToJSPrimitiveOp,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp, ConvertWordToSmiOrDeoptOpInputInterpretation, DeadOp, DebugBreakOp, DebugPrintOp,
    DeoptimizeIfOp, DeoptimizeOp, DoubleArrayMinMaxOp, DoubleArrayMinMaxOpKind, EnsureWritableFastElementsOp,
    ExternConvertAnyOp, FastApiCallOp, FastApiCallParameters, FindOrderedHashEntryOp, FindOrderedHashEntryOpKind,
    FixedArityOperationT, Float64SameValueOp, FloatBinopOp, FloatBinopOpKind, FloatIsOp, FloatUnaryOp,
    FloatUnaryOpKind, FrameConstantOp, FrameConstantOpKind, FrameStateOp, GenericBinopOp, GenericBinopOpKind,
    GenericUnopOp, GenericUnopOpKind, GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, GotoOp,
    HashingStrategy, InputCount, IsNullOp, IsRootConstantOp, JSStackCheckOp, JSStackCheckOpKind, LaneKind,
    LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp, LoadFieldByIndexOp, LoadMessageOp, LoadOp,
    LoadOpKind, LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp,
    MajorGCForCompilerTestingOp, Make, MakeShadowyOpIndex, MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp,
    MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp, NewArrayOp, NewArrayOpKind, NewConsStringOp, NullOp,
    NumericKind, OPERATION_T_OPCODE, ObjectIsNumericValueOp, ObjectIsOp, ObjectIsOpInputAssumptions, ObjectIsOpKind,
    OpEffects, Opcode_10, Opcode_12, Opcode_2, Opcode_3, Opcode_4, Opcode_5, Opcode_8, Opcode_9, Operation, OperationT,
    Options, OptionsTupleEquals, OptionsTupleEqualsBool, OptionsTupleEqualsStructType_2, Options_2, OsrValueOp,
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
    StructSetOpKind, SwitchOp, SwitchOpCase, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOpKind, TailCallOp,
    ToNumberOrNumericOp, TransitionAndStoreArrayElementOp, TransitionAndStoreArrayElementOpKind,
    TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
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
use crate::src::compiler::turboshaft::sidetable::{GrowingBlockSidetable, GrowingSidetable};
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducer;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAbortCsaDcheck, ReduceAllocate, ReduceAnyConvertExtern, ReduceArgumentsLength, ReduceArrayAtomicRmw,
    ReduceArrayGet, ReduceArrayLength, ReduceArraySet, ReduceAssertNotNull, ReduceAssumeMap, ReduceAtomicRmw,
    ReduceAtomicWord32PairWithArgs, ReduceBigintBinop, ReduceBigintComparison, ReduceBigintUnary,
    ReduceBitcastWord32PairToFloat64, ReduceBranch, ReduceCall, ReduceCallContinuation, ReduceChange,
    ReduceChangeOrDeopt, ReduceCheckEqualsInternalizedString, ReduceCheckHomomorphic, ReduceCheckMaglevType,
    ReduceCheckMaps, ReduceCheckTurboshaftTypeOf, ReduceCheckedClosure, ReduceComment, ReduceCompareMaps,
    ReduceComparison, ReduceConstant, ReduceConvert, ReduceConvertJsPrimitiveToObject,
    ReduceConvertJsPrimitiveToUntagged, ReduceConvertJsPrimitiveToUntaggedOrDeopt, ReduceConvertUntaggedToJsPrimitive,
    ReduceConvertWordToSmiOrDeopt, ReduceDead, ReduceDebugBreak, ReduceDebugPrint, ReduceDeoptimize,
    ReduceDeoptimizeIf, ReduceDoubleArrayMinMax, ReduceEnsureWritableFastElements, ReduceExternConvertAny,
    ReduceFastApiCall, ReduceFindOrderedHashEntry, ReduceFloat64SameValue, ReduceFloatBinop, ReduceFloatIs,
    ReduceFloatUnary, ReduceFrameConstant, ReduceFrameState, ReduceGlobalGet, ReduceGlobalSet, ReduceGotoWithArgs,
    ReduceIsNull, ReduceIsRootConstant, ReduceJsStackCheckWithArgs, ReduceLoadDataViewElement,
    ReduceLoadExternalPointer, ReduceLoadFieldByIndex, ReduceLoadMessage, ReduceLoadRootRegister,
    ReduceLoadStackArgument, ReduceLoadStackPointer, ReduceLoadTrustedPointer, ReduceLoadTypedElement,
    ReduceLoadWithArgs, ReduceMakeTuple, ReduceMaybeGrowFastElements, ReduceMemoryBarrier, ReduceMemoryCopy,
    ReduceMemoryFill, ReduceNewArgumentsElements, ReduceNewArray, ReduceNewConsString, ReduceNull, ReduceObjectIs,
    ReduceObjectIsNumericValue, ReduceOperationWith5ArgsCallTarget, ReduceOsrValue, ReduceOverflowCheckedBinop,
    ReduceOverflowCheckedUnary, ReduceParameter, ReducePause, ReducePrepareForLoop, ReduceProcessWasmArgument,
    ReduceProjection, ReduceProjection_2, ReduceRetain, ReduceReturn, ReduceRootConstant, ReduceRttCanon,
    ReduceRuntimeAbort, ReduceSameValue, ReduceSelect, ReduceSetContinuationPreservedEmbedderData,
    ReduceSetStackPointer, ReduceShift, ReduceSimd128Binop, ReduceSimd128Constant, ReduceSimd128ExtractLane,
    ReduceSimd128LaneMemory, ReduceSimd128LoadPairDeinterleave, ReduceSimd128LoadTransform, ReduceSimd128MoveLane,
    ReduceSimd128Reduce, ReduceSimd128ReplaceLane, ReduceSimd128Shift, ReduceSimd128Shift_2, ReduceSimd128Shuffle,
    ReduceSimd128Splat, ReduceSimd128Splat_2, ReduceSimd128Ternary, ReduceSimd128Test, ReduceSimd128Unary,
    ReduceSimd256Binop, ReduceSimd256Constant, ReduceSimd256Extract128Lane, ReduceSimd256LoadTransform,
    ReduceSimd256Shift, ReduceSimd256Shufd, ReduceSimd256Shufps, ReduceSimd256Splat, ReduceSimd256Ternary,
    ReduceSimd256Unary, ReduceSimd256Unpack, ReduceSimdPack128To256, ReduceStackPointerGreaterThan, ReduceStackSlot,
    ReduceStaticAssert, ReduceStoreDataViewElement, ReduceStoreMessage, ReduceStoreTypedElement, ReduceStoreWithArgs,
    ReduceStringAsWtf16, ReduceStringAt, ReduceStringComparison, ReduceStringConcat, ReduceStringFromCodePointAt,
    ReduceStringIndexOf, ReduceStringLength, ReduceStringOrOddballStrictEqual, ReduceStringPrepareForGetCodeUnit,
    ReduceStringSlice, ReduceStringSubstring, ReduceStructAtomicRmw, ReduceStructGet, ReduceStructSet, ReduceSwitch,
    ReduceTaggedBitcast, ReduceTailCall, ReduceTransitionAndStoreArrayElement, ReduceTransitionElementsKind,
    ReduceTransitionElementsKindOrCheckMap, ReduceTrapIf, ReduceTruncateJsPrimitiveToUntagged,
    ReduceTruncateJsPrimitiveToWord32OrDeopt, ReduceTryChange, ReduceTypedArrayLength, ReduceUnreachable,
    ReduceWasmAllocateArray, ReduceWasmAllocateStruct, ReduceWasmFxArgBuffer, ReduceWasmIncCoverageCounter,
    ReduceWasmRefFunc, ReduceWasmStackCheckWithArgs, ReduceWasmTrap, ReduceWasmTypeAnnotation, ReduceWasmTypeCast,
    ReduceWasmTypeCheck, ReduceWeakCollectionGet, ReduceWord32PairBinop, ReduceWord64Add3, ReduceWord64AddSub128Binop,
    ReduceWord64MulWide, ReduceWordBinopDeoptOnOverflow, ReduceWordBinopWithArgs, ReduceWordUnary,
    UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::tuple::{
    TupleAbortReason, TupleAllocationType, TupleArgumentsLengthOpKind, TupleAtomicWord32PairOpKind,
    TupleBigIntBinopOpKind, TupleBigIntComparisonOpKind, TupleBigIntUnaryOpKind, TupleBool, TupleBoolTrapId,
    TupleCheckForNull, TupleComparisonOpKind, TupleConvertOpKind, TupleConvertReceiverMode, TupleCreateArgumentsType,
    TupleDoubleArrayMinMaxOpKind, TupleElementsKind, TupleElementsTransition,
    TupleElementsTransitionWithMultipleSources, TupleExternalPointerTagRange, TupleFeedbackSource,
    TupleFindOrderedHashEntryOpKind, TupleFloatBinopOpKind, TupleFloatUnaryOpKind, TupleFrameConstantOpKind,
    TupleGrowFastElementsMode, TupleJSPrimitiveKind, TupleJSStackCheckOpKind, TupleLoadOpKind, TupleMapRef,
    TupleModuleTypeIndex, TupleNewArrayOpKind, TupleNumericKind, TupleObjectIsOpKind, TupleOverflowCheckedBinopOpKind,
    TupleOverflowCheckedUnaryOpKind, TupleRegisterRepresentation, TupleRootIndex, TupleSameValueOpMode,
    TupleSharedFlag, TupleShiftOpKind, TupleSimd128BinopOpKind, TupleSimd128ExtractLaneOpKind,
    TupleSimd128ReduceOpKind, TupleSimd128ReplaceLaneOpKind, TupleSimd128ShiftOpKind, TupleSimd128ShuffleOpKind,
    TupleSimd128SplatOpKind, TupleSimd128TernaryOpKind, TupleSimd128TestOpKind, TupleSimd128UnaryOpKind,
    TupleSimd256BinopOpKind, TupleSimd256ShiftOpKind, TupleSimd256SplatOpKind, TupleSimd256TernaryOpKind,
    TupleSimd256UnaryOpKind, TupleSimd256UnpackOpKind, TupleStackCheckKind, TupleStringAtOpKind,
    TupleStringComparisonOpKind, TupleStructType, TupleU16RegisterRepresentation, TupleUntaggedKind,
    TupleUntaggedKind_2, TupleValueType, TupleValueTypeTrapId, TupleWasmTypeCheckConfig, TupleWord32PairBinopOpKind,
    TupleWord64AddSub128BinopOpKind, TupleWord64MulWideOpKind, TupleWordBinopOpKind, TupleWordUnaryOpKind,
};
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceDuplicationOptimizationReducer, AssemblerOpInterfaceValueNumberingReducer,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{ReduceFrameState_2, ReduceMakeTuple_2, ReduceRttCanon_2};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerValueNumberingReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array::FixedArray;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeCounter {
    pub scopes: i32,
}

impl ScopeCounter {
    #[inline]
    pub unsafe fn new() -> Self { Self { scopes: 0 } }

    #[inline]
    pub unsafe fn enter(this: *mut Self) { (*this).scopes = (*this).scopes.wrapping_add(1); }

    #[inline]
    pub unsafe fn leave(this: *mut Self) { (*this).scopes = (*this).scopes.wrapping_sub(1); }

    #[inline]
    pub unsafe fn is_active(this: *mut Self) -> bool { (*this).scopes > 0 }
}

/// In rare cases of intentional duplication of instructions, we need to disable
/// value numbering. This scope manages that.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableValueNumbering {
    pub scopes: *mut ScopeCounter,
}

impl DisableValueNumbering {
    #[inline]
    pub unsafe fn new<T: Copy, U: Copy>(
        reducer: *mut DuplicationOptimizationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >,
    ) -> Self {
        let mut this = Self { scopes: std::ptr::null_mut::<ScopeCounter>() };
        this.scopes = ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::gvn_disabled_scope(reducer as *mut ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>);
        ScopeCounter::enter(this.scopes);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).scopes.is_null() {
            ScopeCounter::leave((*this).scopes);
        }
    }
}

impl rt::Destroy for DisableValueNumbering {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableValueNumbering) { DisableValueNumbering::destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(DisableValueNumbering as New<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>, DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>>: new(reducer: *mut DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>) -> Self = Self::from_assembler);

impl<T: Copy, U: Copy>
    New<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
        DuplicationOptimizationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >,
    > for DisableValueNumbering
{
    #[inline(always)]
    unsafe fn new(
        reducer: *mut DuplicationOptimizationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >,
    ) -> Self {
        DisableValueNumbering::new::<T, U>(reducer)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducer<Next> {
    pub base: Next,
    pub dominator_path: ZoneVector<*mut Block>,
    pub table: Vector<ValueNumberingReducerEntry<Next>>,
    pub mask: usize,
    pub entry_count: usize,
    pub depths_heads: ZoneVector<*mut ValueNumberingReducerEntry<Next>>,
    pub disabled_scope: ScopeCounter,
    pub current_epoch: i32,
    pub current_block: *mut Block,
    pub block_end_epochs: GrowingBlockSidetable<i32>,
}

impl<Next: Copy> ValueNumberingReducer<Next> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy>(this: *mut Self)
    where
        Next: Construct<U, (), (), (), (), (), (), (), (), ()>,
        T: PhaseZone + InputGraph,
        Self: Asm<T>,
    {
        <Next as Construct<U, (), (), (), (), (), (), (), (), ()>>::construct(this as *mut Next);
        (*this).dominator_path =
            ZoneVector::<*mut Block>::new(<T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)));
        (*this).table = Zone::new_vector::<ValueNumberingReducerEntry<Next>>(
            <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)),
            bit_ceil::<usize>(
                ((Graph::op_id_capacity(<T as InputGraph>::input_graph(<Self as Asm<T>>::asm(this))) / 2) as usize)
                    .max(128),
            ),
        );
        (*this).mask = (*this).table.size().wrapping_sub(1);
        (*this).entry_count = 0;
        (*this).depths_heads = ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::new(<T as PhaseZone>::phase_zone(
            <Self as Asm<T>>::asm(this),
        ));
        (*this).disabled_scope = ScopeCounter::new();
        (*this).current_epoch = 0;
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).block_end_epochs =
            GrowingBlockSidetable::<i32>::new(<T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)));
    }

    #[inline]
    pub unsafe fn reduce_allocate<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceAllocate<Args0, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceAllocate<Args0, W, X, Y, (), X, (), (), ()>>::reduce_allocate(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<AllocateOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<AllocateOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_arguments_length<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: ArgumentsLengthOpKind,
        args_2: i32,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceArgumentsLength<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceArgumentsLength<W, X, (), (), (), (), Y, Y, ()>>::reduce_arguments_length(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<ArgumentsLengthOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ArgumentsLengthOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_assume_map<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceAssumeMap<Args0, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceAssumeMap<Args0, W, X, Y, (), X, (), (), ()>>::reduce_assume_map(this as *mut U, args, args_2);
        Self::update_epoch::<AssumeMapOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<AssumeMapOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_bigint_binop<Args0: Copy, Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args2,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceBigintBinop<Args0, Args2, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceBigintBinop<Args0, Args2, W, X, (), (), (), (), Y, Y, ()>>::reduce_bigint_binop(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<BigIntBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<BigIntBinopOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_bigint_comparison<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceBigintComparison<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceBigintComparison<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_bigint_comparison(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<BigIntComparisonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<BigIntComparisonOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_bigint_unary<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: BigIntUnaryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceBigintUnary<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceBigintUnary<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_bigint_unary(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<BigIntUnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<BigIntUnaryOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_change<
        Args0: Copy,
        Args3: Copy,
        Args4: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: Args3,
        args_5: Args4,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceChange<Args0, Args3, Args4, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceChange<Args0, Args3, Args4, W, X, Y, (), X, (), (), ()>>::reduce_change(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<ChangeOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ChangeOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceChangeOrDeopt<Args0, Args1, W, X, Y, (), (), (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceChangeOrDeopt<Args0, Args1, W, X, Y, (), (), (), (), ()>>::reduce_change_or_deopt(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<ChangeOrDeoptOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ChangeOrDeoptOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_check_homomorphic<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceCheckHomomorphic<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceCheckHomomorphic<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_check_homomorphic(
                this as *mut U,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
            );
        Self::update_epoch::<CheckHomomorphicOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<CheckHomomorphicOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_check_maglev_type<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: NodeType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceCheckMaglevType<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceCheckMaglevType<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_check_maglev_type(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<CheckMaglevTypeOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<CheckMaglevTypeOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_check_maps<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceCheckMaps<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceCheckMaps<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>>::reduce_check_maps(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::update_epoch::<CheckMapsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<CheckMapsOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceConvertJsPrimitiveToUntagged<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceConvertJsPrimitiveToUntagged<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_convert_js_primitive_to_untagged(this as *mut U, args, args_2, args_3);
        Self::update_epoch::<ConvertJSPrimitiveToUntaggedOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ConvertJSPrimitiveToUntaggedOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_or_deopt<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceConvertJsPrimitiveToUntaggedOrDeopt<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceConvertJsPrimitiveToUntaggedOrDeopt<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_convert_js_primitive_to_untagged_or_deopt(this as *mut U, args, args_2, args_3, args_4, args_5, args_6);
        Self::update_epoch::<ConvertJSPrimitiveToUntaggedOrDeoptOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ConvertJSPrimitiveToUntaggedOrDeoptOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert_untagged_to_js_primitive<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceConvertUntaggedToJsPrimitive<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceConvertUntaggedToJsPrimitive<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_convert_untagged_to_js_primitive(this as *mut U, args, args_2, args_3, args_4, args_5);
        Self::update_epoch::<ConvertUntaggedToJSPrimitiveOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ConvertUntaggedToJSPrimitiveOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert_word_to_smi_or_deopt<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceConvertWordToSmiOrDeopt<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceConvertWordToSmiOrDeopt<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_convert_word_to_smi_or_deopt(this as *mut U, args, args_2, args_3, args_4, args_5);
        Self::update_epoch::<ConvertWordToSmiOrDeoptOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ConvertWordToSmiOrDeoptOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_debug_break<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceDebugBreak<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceDebugBreak<W, X, (), (), (), (), Y, Y, ()>>::reduce_debug_break(this as *mut U);
        Self::update_epoch::<DebugBreakOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<DebugBreakOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_deoptimize<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReduceDeoptimize<Args0, V, W, X, W, (), ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceDeoptimize<Args0, V, W, X, W, (), ()>>::reduce_deoptimize(this as *mut U, args, args_2);
        Self::update_epoch::<DeoptimizeOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceDeoptimizeIf<Args0, Args1, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceDeoptimizeIf<Args0, Args1, W, X, Y, (), X, (), (), ()>>::reduce_deoptimize_if(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<DeoptimizeIfOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_deoptimize_if_op::<T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_ensure_writable_fast_elements<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceEnsureWritableFastElements<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceEnsureWritableFastElements<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_ensure_writable_fast_elements(this as *mut U, args, args_2);
        Self::update_epoch::<EnsureWritableFastElementsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<EnsureWritableFastElementsOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_find_ordered_hash_entry<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceFindOrderedHashEntry<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceFindOrderedHashEntry<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_find_ordered_hash_entry(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch_2::<FindOrderedHashEntryOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<FindOrderedHashEntryOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_float64_same_value<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceFloat64SameValue<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceFloat64SameValue<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_float64_same_value(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Float64SameValueOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Float64SameValueOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_float_is<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceFloatIs<Args0, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceFloatIs<Args0, W, X, Y, (), X, (), (), ()>>::reduce_float_is(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<FloatIsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<FloatIsOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_float_unary<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceFloatUnary<Args0, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceFloatUnary<Args0, W, X, Y, (), X, (), (), ()>>::reduce_float_unary(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<FloatUnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<FloatUnaryOp, T, V>(this, result)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_frame_state<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceFrameState<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceFrameState<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_frame_state(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<FrameStateOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<FrameStateOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_get_continuation_preserved_embedder_data<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceGetContinuationPreservedEmbedderData<OpIndex, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceGetContinuationPreservedEmbedderData<OpIndex, W, X, (), (), (), (), Y, Y, ()>>::reduce_get_continuation_preserved_embedder_data(this as *mut U);
        Self::update_epoch::<GetContinuationPreservedEmbedderDataOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<GetContinuationPreservedEmbedderDataOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_js_stack_check<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceJsStackCheckWithArgs<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceJsStackCheckWithArgs<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_js_stack_check(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch_2::<JSStackCheckOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<JSStackCheckOp, T, V>(this, result)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_load<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadWithArgs<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceLoadWithArgs<W, X, (), (), (), (), Y, Y, ()>>::reduce_load(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        Self::update_epoch_2::<LoadOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_load_op::<T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_data_view_element<
        Args0: Copy,
        Args1: Copy,
        Args3: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args1,
        args_4: Args3,
        args_5: ExternalArrayType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadDataViewElement<Args0, Args1, Args3, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceLoadDataViewElement<Args0, Args1, Args3, W, X, (), (), (), (), Y, Y, ()>>::reduce_load_data_view_element(this as *mut U, args, args_2, args_3, args_4, args_5);
        Self::update_epoch::<LoadDataViewElementOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<LoadDataViewElementOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadExternalPointer<Args0, Args1, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadExternalPointer<Args0, Args1, W, X, Y, (), X, (), (), ()>>::reduce_load_external_pointer(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<LoadExternalPointerOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<LoadExternalPointerOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_field_by_index<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadFieldByIndex<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadFieldByIndex<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_load_field_by_index(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<LoadFieldByIndexOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<LoadFieldByIndexOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_message<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadMessage<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadMessage<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_load_message(this as *mut U, args);
        Self::update_epoch::<LoadMessageOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<LoadMessageOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_root_register<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadRootRegister<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadRootRegister<W, X, (), (), (), (), Y, Y, ()>>::reduce_load_root_register(this as *mut U);
        Self::update_epoch::<LoadRootRegisterOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<LoadRootRegisterOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_typed_element<
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args2,
        args_5: ExternalArrayType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadTypedElement<Args1, Args2, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadTypedElement<Args1, Args2, W, X, (), (), (), (), Y, Y, ()>>::reduce_load_typed_element(
                this as *mut U,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            );
        Self::update_epoch::<LoadTypedElementOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<LoadTypedElementOp, T, V>(this, result)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceMajorGcForCompilerTesting<OpIndex, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceMajorGcForCompilerTesting<OpIndex, W, X, Y, (), X, (), (), ()>>::reduce_major_gc_for_compiler_testing(this as *mut U);
        Self::update_epoch::<MajorGCForCompilerTestingOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<MajorGCForCompilerTestingOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_make_tuple<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceMakeTuple<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceMakeTuple<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_make_tuple(this as *mut U, args);
        Self::update_epoch::<MakeTupleOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<MakeTupleOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_maybe_grow_fast_elements<
        Args0: Copy,
        Args2: Copy,
        Args4: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args2,
        args_4: Args2,
        args_5: Args4,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceMaybeGrowFastElements<Args0, Args2, Args4, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceMaybeGrowFastElements<Args0, Args2, Args4, W, X, (), (), (), (), Y, Y, ()>>::reduce_maybe_grow_fast_elements(this as *mut U, args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::update_epoch::<MaybeGrowFastElementsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<MaybeGrowFastElementsOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_new_arguments_elements<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceNewArgumentsElements<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceNewArgumentsElements<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_new_arguments_elements(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch::<NewArgumentsElementsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<NewArgumentsElementsOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_new_array<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceNewArray<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceNewArray<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_new_array(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<NewArrayOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<NewArrayOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_new_cons_string<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceNewConsString<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceNewConsString<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_new_cons_string(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<NewConsStringOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<NewConsStringOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_object_is<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceObjectIs<Args0, W, X, Y, (), X, (), (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceObjectIs<Args0, W, X, Y, (), X, (), (), (), ()>>::reduce_object_is(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ObjectIsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ObjectIsOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_osr_value<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: i32,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceOsrValue<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceOsrValue<W, X, (), (), (), (), Y, Y, ()>>::reduce_osr_value(this as *mut U, args);
        Self::update_epoch::<OsrValueOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<OsrValueOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_parameter<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceParameter<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceParameter<W, X, (), (), (), (), Y, Y, ()>>::reduce_parameter(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ParameterOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ParameterOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReducePendingLoopPhi<V>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReducePendingLoopPhi<V>>::reduce_pending_loop_phi(this as *mut U, args, args_2);
        Self::update_epoch::<PendingLoopPhiOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_phi<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReducePhi<V, ()> + RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReducePhi<V, ()>>::reduce_phi(this as *mut U, args, args_2);
        Self::update_epoch::<PhiOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<PhiOp, T, U>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_process_wasm_argument<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceProcessWasmArgument<Args0, Args1, W, X, (), (), (), (), Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceProcessWasmArgument<Args0, Args1, W, X, (), (), (), (), Y, (), ()>>::reduce_process_wasm_argument(this as *mut U, args, args_2);
        Self::update_epoch::<ProcessWasmArgumentOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ProcessWasmArgumentOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_retain<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceRetain<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceRetain<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_retain(this as *mut U, args);
        Self::update_epoch_retain_op(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<RetainOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_return<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReduceReturn<Args0, Args1, V, W, (), (), (), X, X, ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceReturn<Args0, Args1, V, W, (), (), (), X, X, ()>>::reduce_return(this as *mut U, args, args_2);
        Self::update_epoch::<ReturnOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ModuleTypeIndex,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceRttCanon<Args0, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceRttCanon<Args0, W, X, Y, (), X, (), (), ()>>::reduce_rtt_canon(this as *mut U, args, args_2);
        Self::update_epoch::<RttCanonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<RttCanonOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_runtime_abort<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: AbortReason,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceRuntimeAbort<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceRuntimeAbort<W, X, (), (), (), (), Y, Y, ()>>::reduce_runtime_abort(this as *mut U, args);
        Self::update_epoch::<RuntimeAbortOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<RuntimeAbortOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_select<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSelect<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSelect<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>>::reduce_select(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::update_epoch::<SelectOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<SelectOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_set_continuation_preserved_embedder_data<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSetContinuationPreservedEmbedderData<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSetContinuationPreservedEmbedderData<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_set_continuation_preserved_embedder_data(this as *mut U, args);
        Self::update_epoch::<SetContinuationPreservedEmbedderDataOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<SetContinuationPreservedEmbedderDataOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_shift<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceShift<Args0, Args1, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceShift<Args0, Args1, W, X, Y, (), X, (), (), ()>>::reduce_shift(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<ShiftOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ShiftOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_static_assert<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: *const i8,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStaticAssert<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStaticAssert<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_static_assert(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<StaticAssertOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StaticAssertOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_store<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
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
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStoreWithArgs<W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStoreWithArgs<W, X, Y, (), X, (), (), ()>>::reduce_store(
            this as *mut U,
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
            args_11,
        );
        Self::update_epoch_2::<StoreOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<StoreOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_store_data_view_element<
        Args0: Copy,
        Args1: Copy,
        Args4: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args1,
        args_4: OpIndex,
        args_5: Args4,
        args_6: ExternalArrayType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStoreDataViewElement<Args0, Args1, Args4, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStoreDataViewElement<Args0, Args1, Args4, W, X, (), (), (), (), Y, Y, ()>>::reduce_store_data_view_element(this as *mut U, args, args_2, args_3, args_4, args_5, args_6);
        Self::update_epoch::<StoreDataViewElementOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StoreDataViewElementOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_store_message<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStoreMessage<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStoreMessage<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_store_message(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<StoreMessageOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StoreMessageOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_store_typed_element<
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args2,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStoreTypedElement<Args1, Args2, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceStoreTypedElement<Args1, Args2, W, X, (), (), (), (), Y, Y, ()>>::reduce_store_typed_element(
                this as *mut U,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
            );
        Self::update_epoch::<StoreTypedElementOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StoreTypedElementOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_at<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: StringAtOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringAt<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringAt<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_string_at(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringAtOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StringAtOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_comparison<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: StringComparisonOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringComparison<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringComparison<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_string_comparison(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringComparisonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StringComparisonOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_concat<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringConcat<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringConcat<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_string_concat(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringConcatOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StringConcatOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_index_of<
        Args0: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args2,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringIndexOf<Args0, Args2, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringIndexOf<Args0, Args2, W, X, (), (), (), (), Y, Y, ()>>::reduce_string_index_of(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringIndexOfOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StringIndexOfOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_length<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringLength<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringLength<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_string_length(
            this as *mut U,
            args,
        );
        Self::update_epoch::<StringLengthOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StringLengthOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_or_oddball_strict_equal<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringOrOddballStrictEqual<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringOrOddballStrictEqual<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_string_or_oddball_strict_equal(this as *mut U, args, args_2);
        Self::update_epoch::<StringOrOddballStrictEqualOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StringOrOddballStrictEqualOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_slice<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringSlice<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringSlice<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_string_slice(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringSliceOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StringSliceOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_substring<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringSubstring<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceStringSubstring<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_string_substring(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch::<StringSubstringOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StringSubstringOp, T, V>(this, result)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_tagged_bitcast<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTaggedBitcast<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTaggedBitcast<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_tagged_bitcast(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch_2::<TaggedBitcastOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<TaggedBitcastOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_transition_and_store_array_element<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTransitionAndStoreArrayElement<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTransitionAndStoreArrayElement<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>>::reduce_transition_and_store_array_element(this as *mut U, args, args_2, args_3, args_4, args_5, args_6);
        Self::update_epoch::<TransitionAndStoreArrayElementOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<TransitionAndStoreArrayElementOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind_or_check_map<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTransitionElementsKindOrCheckMap<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTransitionElementsKindOrCheckMap<
            Args0,
            Args1,
            Args2,
            W,
            X,
            (),
            (),
            (),
            (),
            Y,
            Y,
            (),
        >>::reduce_transition_elements_kind_or_check_map(
            this as *mut U, args, args_2, args_3, args_4
        );
        Self::update_epoch::<TransitionElementsKindOrCheckMapOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<TransitionElementsKindOrCheckMapOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTruncateJsPrimitiveToUntagged<Args0, W, X, (), (), (), (), Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTruncateJsPrimitiveToUntagged<Args0, W, X, (), (), (), (), Y, (), ()>>::reduce_truncate_js_primitive_to_untagged(this as *mut U, args, args_2, args_3);
        Self::update_epoch::<TruncateJSPrimitiveToUntaggedOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<TruncateJSPrimitiveToUntaggedOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTruncateJsPrimitiveToWord32OrDeopt<Args0, Args1, W, X, (), (), (), (), X, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTruncateJsPrimitiveToWord32OrDeopt<
            Args0,
            Args1,
            W,
            X,
            (),
            (),
            (),
            (),
            X,
            Y,
            (),
            (),
        >>::reduce_truncate_js_primitive_to_word32_or_deopt(
            this as *mut U, args, args_2, args_3, args_4
        );
        Self::update_epoch::<TruncateJSPrimitiveToWord32OrDeoptOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<TruncateJSPrimitiveToWord32OrDeoptOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_unreachable<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReduceUnreachable<V, W, X, W, (), ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceUnreachable<V, W, X, W, (), ()>>::reduce_unreachable(this as *mut U);
        Self::update_epoch::<UnreachableOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_weak_collection_get<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWeakCollectionGet<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceWeakCollectionGet<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_weak_collection_get(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<WeakCollectionGetOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<WeakCollectionGetOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow<
        Args0: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args2,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWordBinopDeoptOnOverflow<Args0, Args2, W, X, (), (), (), (), Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWordBinopDeoptOnOverflow<Args0, Args2, W, X, (), (), (), (), Y, (), ()>>::reduce_word_binop_deopt_on_overflow(this as *mut U, args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::update_epoch::<WordBinopDeoptOnOverflowOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<WordBinopDeoptOnOverflowOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word_unary<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWordUnary<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWordUnary<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_word_unary(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<WordUnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<WordUnaryOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_abort_csa_dcheck<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceAbortCsaDcheck<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceAbortCsaDcheck<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_abort_csa_dcheck(
            this as *mut U,
            args,
        );
        Self::update_epoch::<AbortCSADcheckOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<AbortCSADcheckOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_atomic_rmw<
        Args0: Copy,
        Args1: Copy,
        Args3: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: OpIndex,
        args_4: Args3,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceAtomicRmw<Args0, Args1, Args3, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceAtomicRmw<Args0, Args1, Args3, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_atomic_rmw(
                this as *mut U,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
            );
        Self::update_epoch_2::<AtomicRMWOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<AtomicRMWOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_atomic_word32_pair<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args2,
        args_5: Args2,
        args_6: Args2,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceAtomicWord32PairWithArgs<Args0, Args1, Args2, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceAtomicWord32PairWithArgs<
            Args0,
            Args1,
            Args2,
            W,
            X,
            (),
            (),
            (),
            (),
            X,
            Y,
            Y,
            (),
            (),
        >>::reduce_atomic_word32_pair(
            this as *mut U, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8
        );
        Self::update_epoch_2::<AtomicWord32PairOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<AtomicWord32PairOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_bitcast_word32_pair_to_float64<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceBitcastWord32PairToFloat64<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceBitcastWord32PairToFloat64<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_bitcast_word32_pair_to_float64(this as *mut U, args, args_2);
        Self::update_epoch::<BitcastWord32PairToFloat64Op>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<BitcastWord32PairToFloat64Op, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_check_equals_internalized_string<
        Args0: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args2,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceCheckEqualsInternalizedString<Args0, Args2, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceCheckEqualsInternalizedString<Args0, Args2, W, X, (), (), (), (), Y, Y, ()>>::reduce_check_equals_internalized_string(this as *mut U, args, args_2, args_3);
        Self::update_epoch::<CheckEqualsInternalizedStringOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<CheckEqualsInternalizedStringOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_checked_closure<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceCheckedClosure<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceCheckedClosure<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_checked_closure(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<CheckedClosureOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<CheckedClosureOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_comment<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: *const i8,
    ) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReduceComment<V, W, (), (), (), X, X, ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceComment<V, W, (), (), (), X, X, ()>>::reduce_comment(this as *mut U, args);
        Self::update_epoch::<CommentOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_compare_maps<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceCompareMaps<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceCompareMaps<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_compare_maps(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<CompareMapsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<CompareMapsOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceConvert<Args0, W, X, (), (), (), (), Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceConvert<Args0, W, X, (), (), (), (), Y, (), ()>>::reduce_convert(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ConvertOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ConvertOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_object<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: ConvertReceiverMode,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceConvertJsPrimitiveToObject<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceConvertJsPrimitiveToObject<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>>::reduce_convert_js_primitive_to_object(this as *mut U, args, args_2, args_3, args_4);
        Self::update_epoch::<ConvertJSPrimitiveToObjectOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ConvertJSPrimitiveToObjectOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_double_array_min_max<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceDoubleArrayMinMax<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceDoubleArrayMinMax<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_double_array_min_max(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<DoubleArrayMinMaxOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<DoubleArrayMinMaxOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_frame_constant<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: FrameConstantOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceFrameConstant<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceFrameConstant<W, X, (), (), (), (), Y, Y, ()>>::reduce_frame_constant(this as *mut U, args);
        Self::update_epoch::<FrameConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<FrameConstantOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_stack_argument<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadStackArgument<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadStackArgument<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_load_stack_argument(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<LoadStackArgumentOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<LoadStackArgumentOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_stack_pointer<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadStackPointer<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadStackPointer<W, X, (), (), (), (), Y, Y, ()>>::reduce_load_stack_pointer(this as *mut U);
        Self::update_epoch::<LoadStackPointerOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<LoadStackPointerOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_trusted_pointer<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadTrustedPointer<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadTrustedPointer<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_load_trusted_pointer(
                this as *mut U,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            );
        Self::update_epoch_2::<LoadTrustedPointerOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<LoadTrustedPointerOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_memory_barrier<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: AtomicMemoryOrder,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceMemoryBarrier<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceMemoryBarrier<W, X, (), (), (), (), Y, Y, ()>>::reduce_memory_barrier(this as *mut U, args);
        Self::update_epoch::<MemoryBarrierOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<MemoryBarrierOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_object_is_numeric_value<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceObjectIsNumericValue<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceObjectIsNumericValue<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_object_is_numeric_value(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch::<ObjectIsNumericValueOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ObjectIsNumericValueOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_unary<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceOverflowCheckedUnary<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceOverflowCheckedUnary<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_overflow_checked_unary(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch::<OverflowCheckedUnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<OverflowCheckedUnaryOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_prepare_for_loop<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: FeedbackSource,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReducePrepareForLoop<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReducePrepareForLoop<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_prepare_for_loop(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<PrepareForLoopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<PrepareForLoopOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_same_value<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: SameValueOpMode,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSameValue<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSameValue<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_same_value(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<SameValueOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<SameValueOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_set_stack_pointer<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSetStackPointer<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSetStackPointer<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_set_stack_pointer(
                this as *mut U,
                args,
            );
        Self::update_epoch::<SetStackPointerOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<SetStackPointerOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_binop<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128Binop<Args0, W, X, Y, (), X, X, (), (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Binop<Args0, W, X, Y, (), X, X, (), (), (), ()>>::reduce_simd128_binop(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd128BinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd128BinopOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_extract_lane<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128ExtractLane<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSimd128ExtractLane<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd128_extract_lane(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch::<Simd128ExtractLaneOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd128ExtractLaneOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_replace_lane<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128ReplaceLane<Args0, Args1, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128ReplaceLane<Args0, Args1, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd128_replace_lane(this as *mut U, args, args_2, args_3, args_4);
        Self::update_epoch::<Simd128ReplaceLaneOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd128ReplaceLaneOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_shift<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128Shift<OpIndex, OpIndex, W, X, (), (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSimd128Shift<OpIndex, OpIndex, W, X, (), (), (), (), (), Y, Y, ()>>::reduce_simd128_shift(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch::<Simd128ShiftOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd128ShiftOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_splat<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128SplatOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128Splat<OpIndex, W, X, (), (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Splat<OpIndex, W, X, (), (), (), (), (), Y, Y, ()>>::reduce_simd128_splat(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128SplatOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd128SplatOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_ternary<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128Ternary<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Ternary<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd128_ternary(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<Simd128TernaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd128TernaryOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_test<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Simd128TestOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128Test<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Test<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd128_test(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128TestOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd128TestOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_unary<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Simd128UnaryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128Unary<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Unary<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd128_unary(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128UnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd128UnaryOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_stack_pointer_greater_than<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: StackCheckKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStackPointerGreaterThan<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStackPointerGreaterThan<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_stack_pointer_greater_than(this as *mut U, args, args_2);
        Self::update_epoch::<StackPointerGreaterThanOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StackPointerGreaterThanOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_stack_slot<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: bool,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStackSlot<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStackSlot<W, X, (), (), (), (), Y, Y, ()>>::reduce_stack_slot(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StackSlotOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StackSlotOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_from_code_point_at<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringFromCodePointAt<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringFromCodePointAt<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_string_from_code_point_at(this as *mut U, args, args_2);
        Self::update_epoch::<StringFromCodePointAtOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StringFromCodePointAtOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_tail_call<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReduceTailCall<Args0, Args1, V, W, (), (), (), W, X, X, (), ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTailCall<Args0, Args1, V, W, (), (), (), W, X, X, (), ()>>::reduce_tail_call(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<TailCallOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ElementsTransition,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTransitionElementsKind<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceTransitionElementsKind<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_transition_elements_kind(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<TransitionElementsKindOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<TransitionElementsKindOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_trap_if<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTrapIf<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTrapIf<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_trap_if(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<TrapIfOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<TrapIfOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_try_change<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTryChange<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTryChange<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_try_change(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<TryChangeOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<TryChangeOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_typed_array_length<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ElementsKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTypedArrayLength<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTypedArrayLength<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_typed_array_length(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<TypedArrayLengthOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<TypedArrayLengthOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word32_pair_binop<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWord32PairBinop<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWord32PairBinop<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_word32_pair_binop(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<Word32PairBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Word32PairBinopOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_any_convert_extern<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: SharedFlag,
        args_3: bool,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceAnyConvertExtern<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceAnyConvertExtern<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_any_convert_extern(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<AnyConvertExternOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<AnyConvertExternOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_array_atomic_rmw<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceArrayAtomicRmw<OpIndex, OpIndex, OpIndex, OptionalOpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceArrayAtomicRmw<
            OpIndex,
            OpIndex,
            OpIndex,
            OptionalOpIndex,
            W,
            X,
            (),
            (),
            (),
            (),
            X,
            Y,
            Y,
            (),
            (),
        >>::reduce_array_atomic_rmw(
            this as *mut U, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8
        );
        Self::update_epoch_2::<ArrayAtomicRMWOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<ArrayAtomicRMWOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_array_get<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional<u8>,
        args_6: SharedFlag,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceArrayGet<Args0, Args1, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceArrayGet<Args0, Args1, W, X, Y, (), X, (), (), ()>>::reduce_array_get(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::update_epoch_2::<ArrayGetOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<ArrayGetOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_array_length<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceArrayLength<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceArrayLength<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_array_length(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch_2::<ArrayLengthOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<ArrayLengthOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_array_set<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: ValueType,
        args_5: SharedFlag,
        args_6: optional<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceArraySet<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceArraySet<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>>::reduce_array_set(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::update_epoch_2::<ArraySetOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<ArraySetOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_assert_not_null<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceAssertNotNull<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceAssertNotNull<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_assert_not_null(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<AssertNotNullOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<AssertNotNullOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_dead<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceDead<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceDead<W, X, (), (), (), (), Y, Y, ()>>::reduce_dead(this as *mut U);
        Self::update_epoch::<DeadOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<DeadOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_debug_print<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceDebugPrint<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceDebugPrint<W, X, (), (), (), (), Y, Y, ()>>::reduce_debug_print(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<DebugPrintOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<DebugPrintOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_extern_convert_any<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: bool,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceExternConvertAny<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceExternConvertAny<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_extern_convert_any(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<ExternConvertAnyOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ExternConvertAnyOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_global_get<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: *const WasmGlobal,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceGlobalGet<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceGlobalGet<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_global_get(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<GlobalGetOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<GlobalGetOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_global_set<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: *const WasmGlobal,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceGlobalSet<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceGlobalSet<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_global_set(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<GlobalSetOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<GlobalSetOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_is_null<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ValueType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceIsNull<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceIsNull<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_is_null(this as *mut U, args, args_2);
        Self::update_epoch::<IsNullOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<IsNullOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_is_root_constant<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: RootIndex,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceIsRootConstant<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceIsRootConstant<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_is_root_constant(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<IsRootConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<IsRootConstantOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_memory_copy<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceMemoryCopy<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceMemoryCopy<W, X, (), (), (), (), Y, Y, ()>>::reduce_memory_copy(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<MemoryCopyOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<MemoryCopyOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_memory_fill<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceMemoryFill<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceMemoryFill<W, X, (), (), (), (), Y, Y, ()>>::reduce_memory_fill(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<MemoryFillOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<MemoryFillOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_null<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: ValueType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceNull<W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceNull<W, X, Y, (), X, (), (), ()>>::reduce_null(this as *mut U, args);
        Self::update_epoch::<NullOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<NullOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_pause<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReducePause<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReducePause<W, X, (), (), (), (), Y, Y, ()>>::reduce_pause(this as *mut U);
        Self::update_epoch::<PauseOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<PauseOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_root_constant<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: RootIndex,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceRootConstant<W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceRootConstant<W, X, Y, (), X, (), (), ()>>::reduce_root_constant(this as *mut U, args);
        Self::update_epoch::<RootConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<RootConstantOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_constant<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128Constant<Args0, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Constant<Args0, W, X, Y, (), X, (), (), ()>>::reduce_simd128_constant(
            this as *mut U,
            args,
        );
        Self::update_epoch::<Simd128ConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd128ConstantOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_lane_memory<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128LaneMemoryOpMode,
        args_5: LoadOpKind,
        args_6: LaneKind,
        args_7: u8,
        args_8: i32,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128LaneMemory<OpIndex, OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128LaneMemory<OpIndex, OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd128_lane_memory(this as *mut U, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        Self::update_epoch_2::<Simd128LaneMemoryOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<Simd128LaneMemoryOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_load_pair_deinterleave<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128LoadPairDeinterleave<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128LoadPairDeinterleave<W, X, (), (), (), (), Y, Y, ()>>::reduce_simd128_load_pair_deinterleave(this as *mut U, args, args_2, args_3, args_4);
        Self::update_epoch_2::<Simd128LoadPairDeinterleaveOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<Simd128LoadPairDeinterleaveOp, T, V>(this, result)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_simd128_load_transform<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128LoadTransform<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128LoadTransform<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd128_load_transform(this as *mut U, args, args_2, args_3, args_4, args_5);
        Self::update_epoch_2::<Simd128LoadTransformOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<Simd128LoadTransformOp, T, V>(this, result)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_simd128_move_lane<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128MoveLane<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128MoveLane<W, X, (), (), (), (), Y, Y, ()>>::reduce_simd128_move_lane(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<Simd128MoveLaneOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd128MoveLaneOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_reduce<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ReduceOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128Reduce<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Reduce<W, X, (), (), (), (), Y, Y, ()>>::reduce_simd128_reduce(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128ReduceOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd128ReduceOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_shuffle<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128Shuffle<OpIndex, array<u8, 16>, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Shuffle<OpIndex, array<u8, 16>, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd128_shuffle(this as *mut U, args, args_2, args_3, args_4);
        Self::update_epoch::<Simd128ShuffleOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd128ShuffleOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_binop<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256Binop<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Binop<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd256_binop(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd256BinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd256BinopOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_constant<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: array<u8, 32>,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256Constant<array<u8, 32>, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Constant<array<u8, 32>, W, X, Y, (), X, (), (), ()>>::reduce_simd256_constant(
            this as *mut U,
            args,
        );
        Self::update_epoch::<Simd256ConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd256ConstantOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: u8,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256Extract128Lane<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Extract128Lane<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd256_extract128_lane(this as *mut U, args, args_2);
        Self::update_epoch::<Simd256Extract128LaneOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd256Extract128LaneOp, T, V>(this, result)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_simd256_load_transform<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256LoadTransform<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256LoadTransform<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd256_load_transform(this as *mut U, args, args_2, args_3, args_4, args_5);
        Self::update_epoch_2::<Simd256LoadTransformOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<Simd256LoadTransformOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shift<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256Shift<OpIndex, OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSimd256Shift<OpIndex, OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd256_shift(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch::<Simd256ShiftOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd256ShiftOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shufd<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256Shufd<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Shufd<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd256_shufd(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Simd256ShufdOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd256ShufdOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shufps<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: u8,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256Shufps<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Shufps<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd256_shufps(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd256ShufpsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd256ShufpsOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_splat<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256SplatOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256Splat<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Splat<W, X, (), (), (), (), Y, Y, ()>>::reduce_simd256_splat(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Simd256SplatOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd256SplatOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_ternary<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256Ternary<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSimd256Ternary<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd256_ternary(
                this as *mut U,
                args,
                args_2,
                args_3,
                args_4,
            );
        Self::update_epoch::<Simd256TernaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd256TernaryOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_unary<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256UnaryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256Unary<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Unary<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd256_unary(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Simd256UnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd256UnaryOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_unpack<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256Unpack<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Unpack<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd256_unpack(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd256UnpackOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd256UnpackOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd_pack128_to256<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimdPack128To256<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSimdPack128To256<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_simd_pack128_to256(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<SimdPack128To256Op>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<SimdPack128To256Op, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_as_wtf16<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringAsWtf16<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringAsWtf16<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_string_as_wtf16(
            this as *mut U,
            args,
        );
        Self::update_epoch::<StringAsWtf16Op>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<StringAsWtf16Op, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReduceStringPrepareForGetCodeUnit<OpIndex, V, W, (), (), (), W, X, X, (), ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringPrepareForGetCodeUnit<OpIndex, V, W, (), (), (), W, X, X, (), ()>>::reduce_string_prepare_for_get_code_unit(this as *mut U, args);
        Self::update_epoch::<StringPrepareForGetCodeUnitOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_struct_atomic_rmw<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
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
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStructAtomicRmw<OpIndex, OpIndex, OptionalOpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStructAtomicRmw<
            OpIndex,
            OpIndex,
            OptionalOpIndex,
            W,
            X,
            (),
            (),
            (),
            (),
            X,
            Y,
            Y,
            (),
            (),
        >>::reduce_struct_atomic_rmw(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::update_epoch_2::<StructAtomicRMWOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<StructAtomicRMWOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_struct_get<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional<u8>,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStructGet<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStructGet<Args0, Args1, W, X, (), (), (), (), Y, Y, ()>>::reduce_struct_get(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::update_epoch_2::<StructGetOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<StructGetOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_struct_set<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStructSet<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStructSet<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>>::reduce_struct_set(
            this as *mut U,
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
        );
        Self::update_epoch_2::<StructSetOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<StructSetOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_array<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmAllocateArray<OpIndex, OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWasmAllocateArray<OpIndex, OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_wasm_allocate_array(this as *mut U, args, args_2, args_3);
        Self::update_epoch::<WasmAllocateArrayOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<WasmAllocateArrayOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_struct<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmAllocateStruct<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWasmAllocateStruct<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_wasm_allocate_struct(this as *mut U, args, args_2, args_3);
        Self::update_epoch::<WasmAllocateStructOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<WasmAllocateStructOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_fx_arg_buffer<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmFxArgBuffer<W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceWasmFxArgBuffer<W, X, (), (), (), (), Y, Y, ()>>::reduce_wasm_fx_arg_buffer(this as *mut U);
        Self::update_epoch::<WasmFXArgBufferOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<WasmFXArgBufferOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_inc_coverage_counter<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: usize,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmIncCoverageCounter<W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWasmIncCoverageCounter<W, X, Y, (), X, (), (), ()>>::reduce_wasm_inc_coverage_counter(
            this as *mut U,
            args,
        );
        Self::update_epoch::<WasmIncCoverageCounterOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<WasmIncCoverageCounterOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_ref_func<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: u32,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmRefFunc<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWasmRefFunc<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_wasm_ref_func(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<WasmRefFuncOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<WasmRefFuncOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_stack_check<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: JSStackCheckOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmStackCheckWithArgs<W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWasmStackCheckWithArgs<W, X, Y, (), X, (), (), ()>>::reduce_wasm_stack_check(
            this as *mut U,
            args,
        );
        Self::update_epoch_2::<WasmStackCheckOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<WasmStackCheckOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_trap<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: TrapId,
    ) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReduceWasmTrap<Args0, V, W, (), (), (), X, X, ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceWasmTrap<Args0, V, W, (), (), (), X, X, ()>>::reduce_wasm_trap(this as *mut U, args, args_2);
        Self::update_epoch::<WasmTrapOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_annotation<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ValueType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmTypeAnnotation<Args0, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceWasmTypeAnnotation<Args0, W, X, (), (), (), (), Y, Y, ()>>::reduce_wasm_type_annotation(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<WasmTypeAnnotationOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<WasmTypeAnnotationOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmTypeCast<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceWasmTypeCast<Args0, Args1, Args2, W, X, (), (), (), (), Y, Y, ()>>::reduce_wasm_type_cast(
                this as *mut U,
                args,
                args_2,
                args_3,
                args_4,
            );
        Self::update_epoch::<WasmTypeCastOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<WasmTypeCastOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmTypeCheck<OpIndex, OptionalOpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWasmTypeCheck<OpIndex, OptionalOpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_wasm_type_check(this as *mut U, args, args_2, args_3);
        Self::update_epoch::<WasmTypeCheckOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<WasmTypeCheckOp, T, V>(this, result)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_word64_add3<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWord64Add3<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWord64Add3<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_word64_add3(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Word64Add3Op>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Word64Add3Op, T, V>(this, result)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWord64AddSub128Binop<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWord64AddSub128Binop<Args0, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_word64_add_sub128_binop(this as *mut U, args, args_2, args_3, args_4, args_5);
        Self::update_epoch::<Word64AddSub128BinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Word64AddSub128BinopOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word64_mul_wide<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWord64MulWide<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWord64MulWide<OpIndex, W, X, (), (), (), (), X, Y, Y, (), ()>>::reduce_word64_mul_wide(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Word64MulWideOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Word64MulWideOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn update_epoch<Op: Copy>(this: *mut Self, idx: OpIndex)
    where
        OperationT<Op>: operations::Effects,
    {
        let mut effects = OperationT::<Op>::effects_if_static();
        if effects.to_bool() {
            if (*optional::<OpEffects>::value_mut(&raw mut effects)).can_write() {
                (*this).current_epoch = (*this).current_epoch.wrapping_add(1);
            }
        } else if <OperationT<Op> as operations::Effects>::effects().can_write() {
            (*this).current_epoch = (*this).current_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_2<Op: Copy, T: Copy>(this: *mut Self, idx: OpIndex)
    where
        T: Get,
        Self: Asm<T>,
        Op: Effects,
    {
        let mut effects = OperationT::<Op>::effects_if_static_2();
        if effects.to_bool() {
            if (*optional::<OpEffects>::value_mut(&raw mut effects)).can_write() {
                (*this).current_epoch = (*this).current_epoch.wrapping_add(1);
            }
        } else {
            let op = Operation::cast::<Op>(<T as Get>::get(<Self as Asm<T>>::asm(this), idx));
            if <Op as Effects>::effects(op).can_write() {
                (*this).current_epoch = (*this).current_epoch.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn update_epoch_retain_op(this: *mut Self, idx: OpIndex) {
        // RetainOp has CanWrite property but doesn't actually write.
    }

    #[inline]
    pub unsafe fn record_old_epoch_and_set_new(this: *mut Self, block: *mut Block) {
        // Recording epoch for previous block.
        if !(*this).current_block.is_null() {
            *GrowingSidetable::<i32, BlockIndex>::index(
                &raw mut (*this).block_end_epochs.base,
                Block::index((*this).current_block),
            ) = (*this).current_epoch;
        }
        let mut max_predecessor_epoch: i32 = 0;
        {
            let mut range = rt::room!(SmallVector<*mut Block, 8>);
            Block::predecessors(&raw mut range, block);
            let _range = rt::guard(&raw mut range);
            for pred in rt::values(
                <SmallVector<*mut Block, 8>>::begin_mut(&raw mut range),
                <SmallVector<*mut Block, 8>>::end_mut(&raw mut range),
            ) {
                if *GrowingSidetable::<i32, BlockIndex>::index(
                    &raw mut (*this).block_end_epochs.base,
                    Block::index(pred),
                ) != 0
                {
                    max_predecessor_epoch = max_predecessor_epoch.max(*GrowingSidetable::<i32, BlockIndex>::index(
                        &raw mut (*this).block_end_epochs.base,
                        Block::index(pred),
                    ));
                }
            }
        }
        (*this).current_epoch = max_predecessor_epoch;
        (*this).current_block = block;
        if Block::is_loop(block) {
            // We assume that the backedge might invalidate everything that requires
            // an epoch check. So, we increment the current_epoch, thus guaranteeing
            // that we won't replace any CanRead operation in the loop by an operation
            // from before the loop.
            (*this).current_epoch = (*this).current_epoch.wrapping_add(1);
        }
    }

    /// Resets {table} up to the first dominator of {block} that it contains.
    #[inline]
    pub unsafe fn reset_to_block(this: *mut Self, block: *mut Block) {
        let mut target = RandomAccessStackDominatorNode::get_dominator(block as *const RandomAccessStackDominatorNode);
        while !ZoneVector::<*mut Block>::empty(&raw const (*this).dominator_path)
            && !target.is_null()
            && *ZoneVector::<*mut Block>::back_mut(&raw mut (*this).dominator_path) != target
        {
            if RandomAccessStackDominatorNode::depth(*ZoneVector::<*mut Block>::back_mut(
                &raw mut (*this).dominator_path,
            ) as *const RandomAccessStackDominatorNode)
                > RandomAccessStackDominatorNode::depth(target as *const RandomAccessStackDominatorNode)
            {
                Self::clear_current_depth_entries(this);
            } else if RandomAccessStackDominatorNode::depth(*ZoneVector::<*mut Block>::back_mut(
                &raw mut (*this).dominator_path,
            ) as *const RandomAccessStackDominatorNode)
                < RandomAccessStackDominatorNode::depth(target as *const RandomAccessStackDominatorNode)
            {
                target = RandomAccessStackDominatorNode::get_dominator(target as *const RandomAccessStackDominatorNode);
            } else {
                // {target} and {dominator_path.back} have the same depth but are not
                // equal, so we go one level up for both.
                Self::clear_current_depth_entries(this);
                target = RandomAccessStackDominatorNode::get_dominator(target as *const RandomAccessStackDominatorNode);
            }
        }
    }

    #[inline]
    pub unsafe fn effects_allow_gvn(this: *mut Self, effects: OpEffects) -> bool {
        OpEffects::is_subset_of(
            &raw const effects,
            OpEffects::new()
                .can_depend_on_checks()
                .can_change_control_flow()
                .can_allocate_without_identity()
                .can_read_memory(),
        )
    }

    #[inline]
    pub unsafe fn effects_allow_gvn_op<Op: Copy>(this: *mut Self, op: *const Op) -> bool
    where
        OperationT<Op>: operations::Effects,
    {
        Self::effects_allow_gvn(this, <OperationT<Op> as operations::Effects>::effects())
    }

    #[inline]
    pub unsafe fn effects_allow_gvn_op_deoptimize_if_op(this: *mut Self, op: *const DeoptimizeIfOp) -> bool {
        // GVNing deoptimize_if even though its effect would otherwise prevent it.
        true
    }

    #[inline]
    pub unsafe fn effects_allow_gvn_op_2<Op: Copy>(this: *mut Self, op: *const Op) -> bool
    where
        Op: Effects,
    {
        Self::effects_allow_gvn(this, <Op as Effects>::effects(op))
    }

    #[inline]
    pub unsafe fn effects_allow_gvn_op_load_op(this: *mut Self, op: *const LoadOp) -> bool {
        if !LoadOp::index(op).base.valid() && (*op).offset as usize == offset_of!(HeapObject, map) {
            // We don't GVN loads at offset MAP_OFFSET, because they could be string
            // maps loads, which can get invalidated on GCs and we don't increment
            // {current_epoch} on operations that can_allocate but only on those
            // that can_write.
            return false;
        }
        Self::effects_allow_gvn(this, LoadOp::effects(op))
    }

    #[inline]
    pub unsafe fn add_or_find<Op: Copy, T: Copy, U: Copy>(this: *mut Self, op_idx: OpIndex) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T> + Find<Op, Next, T>,
        OperationT<Op>: operations::Effects,
        U: RemoveLast,
    {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::cast_mut::<Op>(Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            op_idx,
        )) as *const Op;
        if !Self::effects_allow_gvn_op::<Op>(this, op) {
            return op_idx;
        }
        Self::rehash_if_needed::<T>(this);
        let mut hash: usize = 0;
        let entry = <Self as Find<Op, Next, T>>::find(this, op, &raw mut hash);
        if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
            ValueNumberingReducerEntry::<Next>::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::back_mut(
                        &raw mut (*this).depths_heads,
                    ),
                    epoch: (*this).current_epoch,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::back_mut(&raw mut (*this).depths_heads) = entry;
            (*this).entry_count = (*this).entry_count.wrapping_add(1);
            op_idx
        } else {
            <U as RemoveLast>::remove_last(this as *mut U, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn add_or_find_deoptimize_if_op<T: Copy, U: Copy>(this: *mut Self, op_idx: OpIndex) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: RemoveLast,
    {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::cast_mut::<DeoptimizeIfOp>(Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            op_idx,
        )) as *const DeoptimizeIfOp;
        if !Self::effects_allow_gvn_op_deoptimize_if_op(this, op) {
            return op_idx;
        }
        Self::rehash_if_needed::<T>(this);
        let mut hash: usize = 0;
        let entry = Self::find_deoptimize_if_op::<T>(this, op, &raw mut hash);
        if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
            ValueNumberingReducerEntry::<Next>::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::back_mut(
                        &raw mut (*this).depths_heads,
                    ),
                    epoch: (*this).current_epoch,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::back_mut(&raw mut (*this).depths_heads) = entry;
            (*this).entry_count = (*this).entry_count.wrapping_add(1);
            op_idx
        } else {
            <U as RemoveLast>::remove_last(this as *mut U, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn add_or_find_2<Op: Copy, T: Copy, U: Copy>(this: *mut Self, op_idx: OpIndex) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T> + FindStructAtomicRmwOp<Op, Next, T>,
        Op: Effects,
        U: RemoveLast,
    {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::cast_mut::<Op>(Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            op_idx,
        )) as *const Op;
        if !Self::effects_allow_gvn_op_2::<Op>(this, op) {
            return op_idx;
        }
        Self::rehash_if_needed::<T>(this);
        let mut hash: usize = 0;
        let entry = <Self as FindStructAtomicRmwOp<Op, Next, T>>::find(this, op, &raw mut hash);
        if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
            ValueNumberingReducerEntry::<Next>::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::back_mut(
                        &raw mut (*this).depths_heads,
                    ),
                    epoch: (*this).current_epoch,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::back_mut(&raw mut (*this).depths_heads) = entry;
            (*this).entry_count = (*this).entry_count.wrapping_add(1);
            op_idx
        } else {
            <U as RemoveLast>::remove_last(this as *mut U, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn add_or_find_load_op<T: Copy, U: Copy>(this: *mut Self, op_idx: OpIndex) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: RemoveLast,
    {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::cast_mut::<LoadOp>(Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            op_idx,
        )) as *const LoadOp;
        if !Self::effects_allow_gvn_op_load_op(this, op) {
            return op_idx;
        }
        Self::rehash_if_needed::<T>(this);
        let mut hash: usize = 0;
        let entry = Self::find_load_op::<T>(this, op, &raw mut hash);
        if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
            ValueNumberingReducerEntry::<Next>::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::back_mut(
                        &raw mut (*this).depths_heads,
                    ),
                    epoch: (*this).current_epoch,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::back_mut(&raw mut (*this).depths_heads) = entry;
            (*this).entry_count = (*this).entry_count.wrapping_add(1);
            op_idx
        } else {
            <U as RemoveLast>::remove_last(this as *mut U, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn needs_epoch_check<Op: Copy>(this: *mut Self, op: *const Op) -> bool
    where
        OperationT<Op>: operations::Effects,
    {
        <OperationT<Op> as operations::Effects>::effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn needs_epoch_check_2<Op: Copy>(this: *mut Self, op: *const Op) -> bool
    where
        Op: Effects,
    {
        <Op as Effects>::effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn needs_epoch_check_load_op(this: *mut Self, op: *const LoadOp) -> bool {
        // Immutable loads don't need epoch check.
        !(*Operation::cast::<LoadOp>(op as *const Operation)).kind.is_immutable()
    }

    #[inline]
    pub unsafe fn find_allocate_op<T: Copy>(
        this: *mut Self,
        op: *const AllocateOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<AllocateOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<AllocateOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<AllocateOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<AllocateOp>::equals_for_gvn_operation_t_2::<TupleAllocationType, 1>(
                        &raw const (*Operation::cast::<AllocateOp>(entry_op)).base.base,
                        op as *const OperationT<AllocateOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_arguments_length_op<T: Copy>(
        this: *mut Self,
        op: *const ArgumentsLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ArgumentsLengthOp>(this, op);
        let same_block_only = false;
        let hash =
            Self::compute_hash_3::<ArgumentsLengthOp, TupleArgumentsLengthOpKind, 0>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ArgumentsLengthOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ArgumentsLengthOp>::equals_for_gvn_operation_t_2::<TupleArgumentsLengthOpKind, 0>(
                        &raw const (*Operation::cast::<ArgumentsLengthOp>(entry_op)).base.base,
                        op as *const OperationT<ArgumentsLengthOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_assume_map_op<T: Copy>(
        this: *mut Self,
        op: *const AssumeMapOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<AssumeMapOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<AssumeMapOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<AssumeMapOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<AssumeMapOp>::equals_for_gvn::<TupleMapRef, 1>(
                        &raw const (*Operation::cast::<AssumeMapOp>(entry_op)).base.base,
                        op as *const OperationT<AssumeMapOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_bigint_binop_op<T: Copy>(
        this: *mut Self,
        op: *const BigIntBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<BigIntBinopOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<BigIntBinopOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<BigIntBinopOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<BigIntBinopOp>::equals_for_gvn::<TupleBigIntBinopOpKind, 3>(
                        &raw const (*Operation::cast::<BigIntBinopOp>(entry_op)).base.base,
                        op as *const OperationT<BigIntBinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_bigint_comparison_op<T: Copy>(
        this: *mut Self,
        op: *const BigIntComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<BigIntComparisonOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<BigIntComparisonOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<BigIntComparisonOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<BigIntComparisonOp>::equals_for_gvn::<TupleBigIntComparisonOpKind, 2>(
                        &raw const (*Operation::cast::<BigIntComparisonOp>(entry_op)).base.base,
                        op as *const OperationT<BigIntComparisonOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_bigint_unary_op<T: Copy>(
        this: *mut Self,
        op: *const BigIntUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<BigIntUnaryOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<BigIntUnaryOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<BigIntUnaryOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<BigIntUnaryOp>::equals_for_gvn::<TupleBigIntUnaryOpKind, 1>(
                        &raw const (*Operation::cast::<BigIntUnaryOp>(entry_op)).base.base,
                        op as *const OperationT<BigIntUnaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_change_op<T: Copy>(
        this: *mut Self,
        op: *const ChangeOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ChangeOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<ChangeOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ChangeOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ChangeOp>::equals_for_gvn_operation_t_4::<
                        ChangeOpKind,
                        ChangeOpAssumption,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        1,
                    >(
                        &raw const (*Operation::cast::<ChangeOp>(entry_op)).base.base,
                        op as *const OperationT<ChangeOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_change_or_deopt_op<T: Copy>(
        this: *mut Self,
        op: *const ChangeOrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ChangeOrDeoptOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<
            ChangeOrDeoptOp,
            tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>,
            2,
        >(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ChangeOrDeoptOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ChangeOrDeoptOp>::equals_for_gvn_operation_t_3::<
                        ChangeOrDeoptOpKind,
                        CheckForMinusZeroMode,
                        FeedbackSource,
                        2,
                    >(
                        &raw const (*Operation::cast::<ChangeOrDeoptOp>(entry_op)).base.base,
                        op as *const OperationT<ChangeOrDeoptOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_check_homomorphic_op<T: Copy>(
        this: *mut Self,
        op: *const CheckHomomorphicOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<CheckHomomorphicOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<CheckHomomorphicOp, TupleNameRefWeakHomomorphicFixedArrayRef, 2>(
            this,
            op,
            needs_epoch_check,
        );
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<CheckHomomorphicOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<CheckHomomorphicOp>::equals_for_gvn_operation_t_8::<
                        NameRef,
                        WeakHomomorphicFixedArrayRef,
                        i32,
                        bool,
                        FeedbackSource,
                        2,
                    >(
                        &raw const (*Operation::cast::<CheckHomomorphicOp>(entry_op)).base.base,
                        op as *const OperationT<CheckHomomorphicOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_check_maglev_type_op<T: Copy>(
        this: *mut Self,
        op: *const CheckMaglevTypeOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<CheckMaglevTypeOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<CheckMaglevTypeOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<CheckMaglevTypeOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<CheckMaglevTypeOp>::equals_for_gvn::<tuple_1_5, 1>(
                        &raw const (*Operation::cast::<CheckMaglevTypeOp>(entry_op)).base.base,
                        op as *const OperationT<CheckMaglevTypeOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_check_maps_op<T: Copy>(
        this: *mut Self,
        op: *const CheckMapsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<CheckMapsOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_4::<CheckMapsOp, tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>>(
            this,
            op,
            needs_epoch_check,
        );
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<CheckMapsOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<CheckMapsOp>::equals_for_gvn_check_maps_op(
                        Operation::cast::<CheckMapsOp>(entry_op) as *const OperationT<CheckMapsOp>,
                        op as *const OperationT<CheckMapsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_comparison_op<T: Copy>(
        this: *mut Self,
        op: *const ComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ComparisonOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<ComparisonOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ComparisonOp>::equals_for_gvn_operation_t_2::<TupleComparisonOpKind, 2>(
                        &raw const (*Operation::cast::<ComparisonOp>(entry_op)).base.base,
                        op as *const OperationT<ComparisonOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_constant_op<T: Copy>(
        this: *mut Self,
        op: *const ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ConstantOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_constant_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OPERATION_T_OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ConstantOp>::equals_for_gvn_constant_op(
                        &raw const (*Operation::cast::<ConstantOp>(entry_op)).base.base,
                        op as *const OperationT<ConstantOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_convert_js_primitive_to_untagged_op<T: Copy>(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ConvertJSPrimitiveToUntaggedOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<ConvertJSPrimitiveToUntaggedOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ConvertJSPrimitiveToUntaggedOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ConvertJSPrimitiveToUntaggedOp>::equals_for_gvn_operation_t_2::<TupleUntaggedKind, 1>(
                        &raw const (*Operation::cast::<ConvertJSPrimitiveToUntaggedOp>(entry_op)).base.base,
                        op as *const OperationT<ConvertJSPrimitiveToUntaggedOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_convert_js_primitive_to_untagged_or_deopt_op<T: Copy>(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ConvertJSPrimitiveToUntaggedOrDeoptOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<
            ConvertJSPrimitiveToUntaggedOrDeoptOp,
            tuple_4<
                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
                ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
                CheckForMinusZeroMode,
                FeedbackSource,
            >,
            2,
        >(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::equals_for_gvn_operation_t_4::<
                        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
                        CheckForMinusZeroMode,
                        FeedbackSource,
                        2,
                    >(
                        &raw const (*Operation::cast::<ConvertJSPrimitiveToUntaggedOrDeoptOp>(entry_op)).base.base,
                        op as *const OperationT<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_convert_untagged_to_js_primitive_op<T: Copy>(
        this: *mut Self,
        op: *const ConvertUntaggedToJSPrimitiveOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ConvertUntaggedToJSPrimitiveOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<ConvertUntaggedToJSPrimitiveOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ConvertUntaggedToJSPrimitiveOp>::equals_for_gvn_operation_t_4::<
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                        RegisterRepresentation,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation,
                        CheckForMinusZeroMode,
                        1,
                    >(
                        &raw const (*Operation::cast::<ConvertUntaggedToJSPrimitiveOp>(entry_op)).base.base,
                        op as *const OperationT<ConvertUntaggedToJSPrimitiveOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_convert_word_to_smi_or_deopt_op<T: Copy>(
        this: *mut Self,
        op: *const ConvertWordToSmiOrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ConvertWordToSmiOrDeoptOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<
            ConvertWordToSmiOrDeoptOp,
            tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>,
            2,
        >(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ConvertWordToSmiOrDeoptOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ConvertWordToSmiOrDeoptOp>::equals_for_gvn_operation_t_3::<
                        RegisterRepresentation,
                        ConvertWordToSmiOrDeoptOpInputInterpretation,
                        FeedbackSource,
                        2,
                    >(
                        &raw const (*Operation::cast::<ConvertWordToSmiOrDeoptOp>(entry_op)).base.base,
                        op as *const OperationT<ConvertWordToSmiOrDeoptOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_debug_break_op<T: Copy>(
        this: *mut Self,
        op: *const DebugBreakOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<DebugBreakOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<DebugBreakOp, 0>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<DebugBreakOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<DebugBreakOp>::equals_for_gvn_operation_t::<0>(
                        &raw const (*Operation::cast::<DebugBreakOp>(entry_op)).base.base,
                        op as *const OperationT<DebugBreakOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_deoptimize_if_op<T: Copy>(
        this: *mut Self,
        op: *const DeoptimizeIfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<DeoptimizeIfOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_7::<DeoptimizeIfOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<DeoptimizeIfOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && DeoptimizeIfOp::equals_for_gvn(Operation::cast::<DeoptimizeIfOp>(entry_op), op)
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_ensure_writable_fast_elements_op<T: Copy>(
        this: *mut Self,
        op: *const EnsureWritableFastElementsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<EnsureWritableFastElementsOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<EnsureWritableFastElementsOp, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<EnsureWritableFastElementsOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<EnsureWritableFastElementsOp>::equals_for_gvn_operation_t::<2>(
                        &raw const (*Operation::cast::<EnsureWritableFastElementsOp>(entry_op)).base.base,
                        op as *const OperationT<EnsureWritableFastElementsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_find_ordered_hash_entry_op<T: Copy>(
        this: *mut Self,
        op: *const FindOrderedHashEntryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<FindOrderedHashEntryOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<FindOrderedHashEntryOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<FindOrderedHashEntryOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<FindOrderedHashEntryOp>::equals_for_gvn::<TupleFindOrderedHashEntryOpKind, 2>(
                        &raw const (*Operation::cast::<FindOrderedHashEntryOp>(entry_op)).base.base,
                        op as *const OperationT<FindOrderedHashEntryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_float64_same_value_op<T: Copy>(
        this: *mut Self,
        op: *const Float64SameValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Float64SameValueOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<Float64SameValueOp, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Float64SameValueOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Float64SameValueOp>::equals_for_gvn_operation_t::<2>(
                        &raw const (*Operation::cast::<Float64SameValueOp>(entry_op)).base.base,
                        op as *const OperationT<Float64SameValueOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_float_binop_op<T: Copy>(
        this: *mut Self,
        op: *const FloatBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<FloatBinopOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<FloatBinopOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<FloatBinopOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<FloatBinopOp>::equals_for_gvn_operation_t_2::<TupleFloatBinopOpKind, 2>(
                        &raw const (*Operation::cast::<FloatBinopOp>(entry_op)).base.base,
                        op as *const OperationT<FloatBinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_float_is_op<T: Copy>(
        this: *mut Self,
        op: *const FloatIsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<FloatIsOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<FloatIsOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<FloatIsOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<FloatIsOp>::equals_for_gvn_operation_t_2::<TupleNumericKind, 1>(
                        &raw const (*Operation::cast::<FloatIsOp>(entry_op)).base.base,
                        op as *const OperationT<FloatIsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_float_unary_op<T: Copy>(
        this: *mut Self,
        op: *const FloatUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<FloatUnaryOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<FloatUnaryOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<FloatUnaryOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<FloatUnaryOp>::equals_for_gvn_operation_t_2::<TupleFloatUnaryOpKind, 1>(
                        &raw const (*Operation::cast::<FloatUnaryOp>(entry_op)).base.base,
                        op as *const OperationT<FloatUnaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_frame_state_op<T: Copy>(
        this: *mut Self,
        op: *const FrameStateOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<FrameStateOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_7::<FrameStateOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<FrameStateOp>::equals_for_gvn_frame_state_op(
                        Operation::cast::<FrameStateOp>(entry_op) as *const OperationT<FrameStateOp>,
                        op as *const OperationT<FrameStateOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_get_continuation_preserved_embedder_data_op<T: Copy>(
        this: *mut Self,
        op: *const GetContinuationPreservedEmbedderDataOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<GetContinuationPreservedEmbedderDataOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<GetContinuationPreservedEmbedderDataOp, 0>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<GetContinuationPreservedEmbedderDataOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<GetContinuationPreservedEmbedderDataOp>::equals_for_gvn_operation_t::<0>(
                        &raw const (*Operation::cast::<GetContinuationPreservedEmbedderDataOp>(entry_op)).base.base,
                        op as *const OperationT<GetContinuationPreservedEmbedderDataOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_js_stack_check_op<T: Copy>(
        this: *mut Self,
        op: *const JSStackCheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<JSStackCheckOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_6::<JSStackCheckOp, TupleJSStackCheckOpKind, JSStackCheckOpKind>(
            this,
            op,
            needs_epoch_check,
        );
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<JSStackCheckOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<JSStackCheckOp>::equals_for_gvn_operation_t_5::<TupleJSStackCheckOpKind>(
                        Operation::cast::<JSStackCheckOp>(entry_op) as *const OperationT<JSStackCheckOp>,
                        op as *const OperationT<JSStackCheckOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_load_data_view_element_op<T: Copy>(
        this: *mut Self,
        op: *const LoadDataViewElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<LoadDataViewElementOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<LoadDataViewElementOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<LoadDataViewElementOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<LoadDataViewElementOp>::equals_for_gvn::<tuple_1_5, 4>(
                        &raw const (*Operation::cast::<LoadDataViewElementOp>(entry_op)).base.base,
                        op as *const OperationT<LoadDataViewElementOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_load_external_pointer_op<T: Copy>(
        this: *mut Self,
        op: *const LoadExternalPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<LoadExternalPointerOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<LoadExternalPointerOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<LoadExternalPointerOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<LoadExternalPointerOp>::equals_for_gvn::<TupleExternalPointerTagRange, 1>(
                        &raw const (*Operation::cast::<LoadExternalPointerOp>(entry_op)).base.base,
                        op as *const OperationT<LoadExternalPointerOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_load_field_by_index_op<T: Copy>(
        this: *mut Self,
        op: *const LoadFieldByIndexOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<LoadFieldByIndexOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<LoadFieldByIndexOp, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<LoadFieldByIndexOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<LoadFieldByIndexOp>::equals_for_gvn_operation_t::<2>(
                        &raw const (*Operation::cast::<LoadFieldByIndexOp>(entry_op)).base.base,
                        op as *const OperationT<LoadFieldByIndexOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_load_message_op<T: Copy>(
        this: *mut Self,
        op: *const LoadMessageOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<LoadMessageOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<LoadMessageOp, 1>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<LoadMessageOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<LoadMessageOp>::equals_for_gvn_operation_t::<1>(
                        &raw const (*Operation::cast::<LoadMessageOp>(entry_op)).base.base,
                        op as *const OperationT<LoadMessageOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_load_op<T: Copy>(
        this: *mut Self,
        op: *const LoadOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_load_op(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_4::<LoadOp, TupleLoadOpKindRegisterRepresentation>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<LoadOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<LoadOp>::equals_for_gvn_operation_t_7::<
                        LoadOpKind,
                        MemoryRepresentation,
                        RegisterRepresentation,
                        i32,
                        u8,
                    >(
                        Operation::cast::<LoadOp>(entry_op) as *const OperationT<LoadOp>,
                        op as *const OperationT<LoadOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_load_root_register_op<T: Copy>(
        this: *mut Self,
        op: *const LoadRootRegisterOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<LoadRootRegisterOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<LoadRootRegisterOp, 0>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<LoadRootRegisterOp>::equals_for_gvn_operation_t::<0>(
                        &raw const (*Operation::cast::<LoadRootRegisterOp>(entry_op)).base.base,
                        op as *const OperationT<LoadRootRegisterOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_load_typed_element_op<T: Copy>(
        this: *mut Self,
        op: *const LoadTypedElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<LoadTypedElementOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<LoadTypedElementOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<LoadTypedElementOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<LoadTypedElementOp>::equals_for_gvn::<tuple_1_5, 4>(
                        &raw const (*Operation::cast::<LoadTypedElementOp>(entry_op)).base.base,
                        op as *const OperationT<LoadTypedElementOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_major_gc_for_compiler_testing_op<T: Copy>(
        this: *mut Self,
        op: *const MajorGCForCompilerTestingOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<MajorGCForCompilerTestingOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<MajorGCForCompilerTestingOp, 0>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<MajorGCForCompilerTestingOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<MajorGCForCompilerTestingOp>::equals_for_gvn_operation_t::<0>(
                        &raw const (*Operation::cast::<MajorGCForCompilerTestingOp>(entry_op)).base.base,
                        op as *const OperationT<MajorGCForCompilerTestingOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_make_tuple_op<T: Copy>(
        this: *mut Self,
        op: *const MakeTupleOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<MakeTupleOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_make_tuple_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<MakeTupleOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<MakeTupleOp>::equals_for_gvn_make_tuple_op(
                        Operation::cast::<MakeTupleOp>(entry_op) as *const OperationT<MakeTupleOp>,
                        op as *const OperationT<MakeTupleOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_maybe_grow_fast_elements_op<T: Copy>(
        this: *mut Self,
        op: *const MaybeGrowFastElementsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<MaybeGrowFastElementsOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_5::<
            MaybeGrowFastElementsOp,
            TupleGrowFastElementsMode,
            GrowFastElementsMode,
            FeedbackSource,
            5,
        >(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<MaybeGrowFastElementsOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<MaybeGrowFastElementsOp>::equals_for_gvn_operation_t_2::<TupleGrowFastElementsMode, 5>(
                        &raw const (*Operation::cast::<MaybeGrowFastElementsOp>(entry_op)).base.base,
                        op as *const OperationT<MaybeGrowFastElementsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_new_arguments_elements_op<T: Copy>(
        this: *mut Self,
        op: *const NewArgumentsElementsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<NewArgumentsElementsOp>(this, op);
        let same_block_only = false;
        let hash =
            Self::compute_hash_3::<NewArgumentsElementsOp, TupleCreateArgumentsType, 1>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<NewArgumentsElementsOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<NewArgumentsElementsOp>::equals_for_gvn_operation_t_2::<TupleCreateArgumentsType, 1>(
                        &raw const (*Operation::cast::<NewArgumentsElementsOp>(entry_op)).base.base,
                        op as *const OperationT<NewArgumentsElementsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_new_array_op<T: Copy>(
        this: *mut Self,
        op: *const NewArrayOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<NewArrayOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<NewArrayOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<NewArrayOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<NewArrayOp>::equals_for_gvn_operation_t_2::<TupleNewArrayOpKind, 1>(
                        &raw const (*Operation::cast::<NewArrayOp>(entry_op)).base.base,
                        op as *const OperationT<NewArrayOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_new_cons_string_op<T: Copy>(
        this: *mut Self,
        op: *const NewConsStringOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<NewConsStringOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<NewConsStringOp, 3>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<NewConsStringOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<NewConsStringOp>::equals_for_gvn_operation_t::<3>(
                        &raw const (*Operation::cast::<NewConsStringOp>(entry_op)).base.base,
                        op as *const OperationT<NewConsStringOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_object_is_op<T: Copy>(
        this: *mut Self,
        op: *const ObjectIsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ObjectIsOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<ObjectIsOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ObjectIsOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ObjectIsOp>::equals_for_gvn_operation_t_2::<TupleObjectIsOpKind, 1>(
                        &raw const (*Operation::cast::<ObjectIsOp>(entry_op)).base.base,
                        op as *const OperationT<ObjectIsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_osr_value_op<T: Copy>(
        this: *mut Self,
        op: *const OsrValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<OsrValueOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_8::<OsrValueOp, tuple_1_3, i32, 0>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<OsrValueOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<OsrValueOp>::equals_for_gvn::<tuple_1_3, 0>(
                        &raw const (*Operation::cast::<OsrValueOp>(entry_op)).base.base,
                        op as *const OperationT<OsrValueOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_overflow_checked_binop_op<T: Copy>(
        this: *mut Self,
        op: *const OverflowCheckedBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<OverflowCheckedBinopOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<OverflowCheckedBinopOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<OverflowCheckedBinopOp>::equals_for_gvn_operation_t_2::<
                        TupleOverflowCheckedBinopOpKind,
                        2,
                    >(
                        &raw const (*Operation::cast::<OverflowCheckedBinopOp>(entry_op)).base.base,
                        op as *const OperationT<OverflowCheckedBinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_parameter_op<T: Copy>(
        this: *mut Self,
        op: *const ParameterOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ParameterOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<ParameterOp, tuple<i32, RegisterRepresentation, *const i8>, 0>(
            this,
            op,
            needs_epoch_check,
        );
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ParameterOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ParameterOp>::equals_for_gvn_operation_t_3::<
                        i32,
                        RegisterRepresentation,
                        *const i8,
                        0,
                    >(
                        &raw const (*Operation::cast::<ParameterOp>(entry_op)).base.base,
                        op as *const OperationT<ParameterOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find<Op: Copy, const N: bool, T: Copy, U: Copy, const M: u8, V: Copy>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        OperationT<Op>: operations::Effects,
        Self: ComputeHash<Op, N, T> + Asm<U>,
        U: OutputGraph + CurrentBlock,
        Op: Options<V>,
        *const V: OptionsTupleEquals,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Op>(this, op);
        let same_block_only = N;
        let hash = <Self as ComputeHash<Op, N, T>>::compute_hash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<M>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<U as CurrentBlock>::current_block(<Self as Asm<U>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Op>::equals_for_gvn_operation_t_5::<V>(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_process_wasm_argument_op<T: Copy>(
        this: *mut Self,
        op: *const ProcessWasmArgumentOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ProcessWasmArgumentOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<ProcessWasmArgumentOp, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ProcessWasmArgumentOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ProcessWasmArgumentOp>::equals_for_gvn_operation_t::<2>(
                        &raw const (*Operation::cast::<ProcessWasmArgumentOp>(entry_op)).base.base,
                        op as *const OperationT<ProcessWasmArgumentOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_projection_op<T: Copy>(
        this: *mut Self,
        op: *const ProjectionOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ProjectionOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<ProjectionOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ProjectionOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ProjectionOp>::equals_for_gvn_operation_t_2::<TupleU16RegisterRepresentation, 1>(
                        &raw const (*Operation::cast::<ProjectionOp>(entry_op)).base.base,
                        op as *const OperationT<ProjectionOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_retain_op<T: Copy>(
        this: *mut Self,
        op: *const RetainOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<RetainOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<RetainOp, 1>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<RetainOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<RetainOp>::equals_for_gvn_operation_t::<1>(
                        &raw const (*Operation::cast::<RetainOp>(entry_op)).base.base,
                        op as *const OperationT<RetainOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_rtt_canon_op<T: Copy>(
        this: *mut Self,
        op: *const RttCanonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<RttCanonOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<RttCanonOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<RttCanonOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<RttCanonOp>::equals_for_gvn::<TupleModuleTypeIndex, 1>(
                        &raw const (*Operation::cast::<RttCanonOp>(entry_op)).base.base,
                        op as *const OperationT<RttCanonOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_runtime_abort_op<T: Copy>(
        this: *mut Self,
        op: *const RuntimeAbortOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<RuntimeAbortOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<RuntimeAbortOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<RuntimeAbortOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<RuntimeAbortOp>::equals_for_gvn::<TupleAbortReason, 0>(
                        &raw const (*Operation::cast::<RuntimeAbortOp>(entry_op)).base.base,
                        op as *const OperationT<RuntimeAbortOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_select_op<T: Copy>(
        this: *mut Self,
        op: *const SelectOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<SelectOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<SelectOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<SelectOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<SelectOp>::equals_for_gvn_operation_t_3::<
                        RegisterRepresentation,
                        BranchHint,
                        SelectOpImplementation,
                        3,
                    >(
                        &raw const (*Operation::cast::<SelectOp>(entry_op)).base.base,
                        op as *const OperationT<SelectOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_set_continuation_preserved_embedder_data_op<T: Copy>(
        this: *mut Self,
        op: *const SetContinuationPreservedEmbedderDataOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<SetContinuationPreservedEmbedderDataOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<SetContinuationPreservedEmbedderDataOp, 1>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<SetContinuationPreservedEmbedderDataOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<SetContinuationPreservedEmbedderDataOp>::equals_for_gvn_operation_t::<1>(
                        &raw const (*Operation::cast::<SetContinuationPreservedEmbedderDataOp>(entry_op)).base.base,
                        op as *const OperationT<SetContinuationPreservedEmbedderDataOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_shift_op<T: Copy>(
        this: *mut Self,
        op: *const ShiftOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ShiftOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<ShiftOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ShiftOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ShiftOp>::equals_for_gvn_operation_t_2::<TupleShiftOpKind, 2>(
                        &raw const (*Operation::cast::<ShiftOp>(entry_op)).base.base,
                        op as *const OperationT<ShiftOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_static_assert_op<T: Copy>(
        this: *mut Self,
        op: *const StaticAssertOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StaticAssertOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<StaticAssertOp, tuple_1<*const i8>, 1>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StaticAssertOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StaticAssertOp>::equals_for_gvn::<tuple_1<*const i8>, 1>(
                        &raw const (*Operation::cast::<StaticAssertOp>(entry_op)).base.base,
                        op as *const OperationT<StaticAssertOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_store_data_view_element_op<T: Copy>(
        this: *mut Self,
        op: *const StoreDataViewElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StoreDataViewElementOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<StoreDataViewElementOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StoreDataViewElementOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StoreDataViewElementOp>::equals_for_gvn::<tuple_1_5, 5>(
                        &raw const (*Operation::cast::<StoreDataViewElementOp>(entry_op)).base.base,
                        op as *const OperationT<StoreDataViewElementOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_store_message_op<T: Copy>(
        this: *mut Self,
        op: *const StoreMessageOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StoreMessageOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<StoreMessageOp, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StoreMessageOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StoreMessageOp>::equals_for_gvn_operation_t::<2>(
                        &raw const (*Operation::cast::<StoreMessageOp>(entry_op)).base.base,
                        op as *const OperationT<StoreMessageOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_store_op<T: Copy>(
        this: *mut Self,
        op: *const StoreOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<StoreOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_4::<StoreOp, TupleLoadOpKindWriteBarrierKind>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StoreOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StoreOp>::equals_for_gvn_store_op(
                        Operation::cast::<StoreOp>(entry_op) as *const OperationT<StoreOp>,
                        op as *const OperationT<StoreOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_store_typed_element_op<T: Copy>(
        this: *mut Self,
        op: *const StoreTypedElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StoreTypedElementOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<StoreTypedElementOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StoreTypedElementOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StoreTypedElementOp>::equals_for_gvn::<tuple_1_5, 5>(
                        &raw const (*Operation::cast::<StoreTypedElementOp>(entry_op)).base.base,
                        op as *const OperationT<StoreTypedElementOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_string_at_op<T: Copy>(
        this: *mut Self,
        op: *const StringAtOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StringAtOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<StringAtOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StringAtOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StringAtOp>::equals_for_gvn::<TupleStringAtOpKind, 2>(
                        &raw const (*Operation::cast::<StringAtOp>(entry_op)).base.base,
                        op as *const OperationT<StringAtOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_string_comparison_op<T: Copy>(
        this: *mut Self,
        op: *const StringComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StringComparisonOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<StringComparisonOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StringComparisonOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StringComparisonOp>::equals_for_gvn::<TupleStringComparisonOpKind, 2>(
                        &raw const (*Operation::cast::<StringComparisonOp>(entry_op)).base.base,
                        op as *const OperationT<StringComparisonOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_string_concat_op<T: Copy>(
        this: *mut Self,
        op: *const StringConcatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StringConcatOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<StringConcatOp, 3>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StringConcatOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StringConcatOp>::equals_for_gvn_operation_t::<3>(
                        &raw const (*Operation::cast::<StringConcatOp>(entry_op)).base.base,
                        op as *const OperationT<StringConcatOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_string_index_of_op<T: Copy>(
        this: *mut Self,
        op: *const StringIndexOfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StringIndexOfOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<StringIndexOfOp, 3>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StringIndexOfOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StringIndexOfOp>::equals_for_gvn_operation_t::<3>(
                        &raw const (*Operation::cast::<StringIndexOfOp>(entry_op)).base.base,
                        op as *const OperationT<StringIndexOfOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_string_length_op<T: Copy>(
        this: *mut Self,
        op: *const StringLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StringLengthOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<StringLengthOp, 1>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StringLengthOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StringLengthOp>::equals_for_gvn_operation_t::<1>(
                        &raw const (*Operation::cast::<StringLengthOp>(entry_op)).base.base,
                        op as *const OperationT<StringLengthOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_string_or_oddball_strict_equal_op<T: Copy>(
        this: *mut Self,
        op: *const StringOrOddballStrictEqualOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StringOrOddballStrictEqualOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<StringOrOddballStrictEqualOp, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StringOrOddballStrictEqualOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StringOrOddballStrictEqualOp>::equals_for_gvn_operation_t::<2>(
                        &raw const (*Operation::cast::<StringOrOddballStrictEqualOp>(entry_op)).base.base,
                        op as *const OperationT<StringOrOddballStrictEqualOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_string_slice_op<T: Copy>(
        this: *mut Self,
        op: *const StringSliceOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StringSliceOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<StringSliceOp, 3>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StringSliceOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StringSliceOp>::equals_for_gvn_operation_t::<3>(
                        &raw const (*Operation::cast::<StringSliceOp>(entry_op)).base.base,
                        op as *const OperationT<StringSliceOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_string_substring_op<T: Copy>(
        this: *mut Self,
        op: *const StringSubstringOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StringSubstringOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<StringSubstringOp, 3>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StringSubstringOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StringSubstringOp>::equals_for_gvn_operation_t::<3>(
                        &raw const (*Operation::cast::<StringSubstringOp>(entry_op)).base.base,
                        op as *const OperationT<StringSubstringOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_tagged_bitcast_op<T: Copy>(
        this: *mut Self,
        op: *const TaggedBitcastOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<TaggedBitcastOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<TaggedBitcastOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<TaggedBitcastOp>::equals_for_gvn_operation_t_3::<
                        RegisterRepresentation,
                        RegisterRepresentation,
                        TaggedBitcastOpKind,
                        1,
                    >(
                        &raw const (*Operation::cast::<TaggedBitcastOp>(entry_op)).base.base,
                        op as *const OperationT<TaggedBitcastOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_transition_and_store_array_element_op<T: Copy>(
        this: *mut Self,
        op: *const TransitionAndStoreArrayElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<TransitionAndStoreArrayElementOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<TransitionAndStoreArrayElementOp, TupleTransitionAndStoreArrayElementOpKind, 3>(
            this,
            op,
            needs_epoch_check,
        );
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<TransitionAndStoreArrayElementOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<TransitionAndStoreArrayElementOp>::equals_for_gvn_operation_t_3::<
                        TransitionAndStoreArrayElementOpKind,
                        MaybeHandle<Map>,
                        MaybeHandle<Map>,
                        3,
                    >(
                        &raw const (*Operation::cast::<TransitionAndStoreArrayElementOp>(entry_op)).base.base,
                        op as *const OperationT<TransitionAndStoreArrayElementOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_transition_elements_kind_or_check_map_op<T: Copy>(
        this: *mut Self,
        op: *const TransitionElementsKindOrCheckMapOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<TransitionElementsKindOrCheckMapOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_9::<
            TransitionElementsKindOrCheckMapOp,
            TupleElementsTransitionWithMultipleSources,
            ElementsTransitionWithMultipleSources,
            3,
        >(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<TransitionElementsKindOrCheckMapOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<TransitionElementsKindOrCheckMapOp>::equals_for_gvn_operation_t_10::<
                        TupleElementsTransitionWithMultipleSources,
                        3,
                        ElementsTransitionWithMultipleSources,
                    >(
                        &raw const (*Operation::cast::<TransitionElementsKindOrCheckMapOp>(entry_op)).base.base,
                        op as *const OperationT<TransitionElementsKindOrCheckMapOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_truncate_js_primitive_to_untagged_op<T: Copy>(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToUntaggedOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<TruncateJSPrimitiveToUntaggedOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<TruncateJSPrimitiveToUntaggedOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<TruncateJSPrimitiveToUntaggedOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<TruncateJSPrimitiveToUntaggedOp>::equals_for_gvn_operation_t_2::<
                        TupleUntaggedKind_2,
                        1,
                    >(
                        &raw const (*Operation::cast::<TruncateJSPrimitiveToUntaggedOp>(entry_op)).base.base,
                        op as *const OperationT<TruncateJSPrimitiveToUntaggedOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_truncate_js_primitive_to_word32_or_deopt_op<T: Copy>(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToWord32OrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<TruncateJSPrimitiveToWord32OrDeoptOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_5::<
            TruncateJSPrimitiveToWord32OrDeoptOp,
            TupleJSPrimitiveKind,
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
            FeedbackSource,
            2,
        >(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::equals_for_gvn_operation_t_2::<
                        TupleJSPrimitiveKind,
                        2,
                    >(
                        &raw const (*Operation::cast::<TruncateJSPrimitiveToWord32OrDeoptOp>(entry_op)).base.base,
                        op as *const OperationT<TruncateJSPrimitiveToWord32OrDeoptOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_weak_collection_get_op<T: Copy>(
        this: *mut Self,
        op: *const WeakCollectionGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<WeakCollectionGetOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<WeakCollectionGetOp, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<WeakCollectionGetOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<WeakCollectionGetOp>::equals_for_gvn_operation_t::<2>(
                        &raw const (*Operation::cast::<WeakCollectionGetOp>(entry_op)).base.base,
                        op as *const OperationT<WeakCollectionGetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_word_binop_deopt_on_overflow_op<T: Copy>(
        this: *mut Self,
        op: *const WordBinopDeoptOnOverflowOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<WordBinopDeoptOnOverflowOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<
            WordBinopDeoptOnOverflowOp,
            tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>,
            3,
        >(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<WordBinopDeoptOnOverflowOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<WordBinopDeoptOnOverflowOp>::equals_for_gvn_operation_t_4::<
                        WordBinopDeoptOnOverflowOpKind,
                        WordRepresentation,
                        FeedbackSource,
                        CheckForMinusZeroMode,
                        3,
                    >(
                        &raw const (*Operation::cast::<WordBinopDeoptOnOverflowOp>(entry_op)).base.base,
                        op as *const OperationT<WordBinopDeoptOnOverflowOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_word_binop_op<T: Copy>(
        this: *mut Self,
        op: *const WordBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<WordBinopOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<WordBinopOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<WordBinopOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<WordBinopOp>::equals_for_gvn_operation_t_2::<TupleWordBinopOpKind, 2>(
                        &raw const (*Operation::cast::<WordBinopOp>(entry_op)).base.base,
                        op as *const OperationT<WordBinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_word_unary_op<T: Copy>(
        this: *mut Self,
        op: *const WordUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<WordUnaryOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<WordUnaryOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<WordUnaryOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<WordUnaryOp>::equals_for_gvn_operation_t_2::<TupleWordUnaryOpKind, 1>(
                        &raw const (*Operation::cast::<WordUnaryOp>(entry_op)).base.base,
                        op as *const OperationT<WordUnaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_abort_csa_dcheck_op<T: Copy>(
        this: *mut Self,
        op: *const AbortCSADcheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<AbortCSADcheckOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<AbortCSADcheckOp, 1>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<AbortCSADcheckOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<AbortCSADcheckOp>::equals_for_gvn_operation_t::<1>(
                        &raw const (*Operation::cast::<AbortCSADcheckOp>(entry_op)).base.base,
                        op as *const OperationT<AbortCSADcheckOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_atomic_rmw_op<T: Copy>(
        this: *mut Self,
        op: *const AtomicRMWOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<AtomicRMWOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_atomic_rmw_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<AtomicRMWOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<AtomicRMWOp>::equals_for_gvn_operation_t_7::<
                        AtomicRMWOpBinOp,
                        RegisterRepresentation,
                        MemoryRepresentation,
                        MemoryAccessKind,
                        RegisterRepresentation,
                    >(
                        Operation::cast::<AtomicRMWOp>(entry_op) as *const OperationT<AtomicRMWOp>,
                        op as *const OperationT<AtomicRMWOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_atomic_word32_pair_op<T: Copy>(
        this: *mut Self,
        op: *const AtomicWord32PairOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<AtomicWord32PairOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_4::<AtomicWord32PairOp, TupleAtomicWord32PairOpKind>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<AtomicWord32PairOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<AtomicWord32PairOp>::equals_for_gvn_operation_t_6::<TupleAtomicWord32PairOpKind>(
                        Operation::cast::<AtomicWord32PairOp>(entry_op) as *const OperationT<AtomicWord32PairOp>,
                        op as *const OperationT<AtomicWord32PairOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_bitcast_word32_pair_to_float64_op<T: Copy>(
        this: *mut Self,
        op: *const BitcastWord32PairToFloat64Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<BitcastWord32PairToFloat64Op>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<BitcastWord32PairToFloat64Op, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<BitcastWord32PairToFloat64Op>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<BitcastWord32PairToFloat64Op>::equals_for_gvn_operation_t::<2>(
                        &raw const (*Operation::cast::<BitcastWord32PairToFloat64Op>(entry_op)).base.base,
                        op as *const OperationT<BitcastWord32PairToFloat64Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_check_equals_internalized_string_op<T: Copy>(
        this: *mut Self,
        op: *const CheckEqualsInternalizedStringOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<CheckEqualsInternalizedStringOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<CheckEqualsInternalizedStringOp, 3>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<CheckEqualsInternalizedStringOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<CheckEqualsInternalizedStringOp>::equals_for_gvn_operation_t::<3>(
                        &raw const (*Operation::cast::<CheckEqualsInternalizedStringOp>(entry_op)).base.base,
                        op as *const OperationT<CheckEqualsInternalizedStringOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_check_turboshaft_type_of_op<T: Copy>(
        this: *mut Self,
        op: *const CheckTurboshaftTypeOfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<CheckTurboshaftTypeOfOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<CheckTurboshaftTypeOfOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<CheckTurboshaftTypeOfOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<CheckTurboshaftTypeOfOp>::equals_for_gvn_check_turboshaft_type_of_op(
                        &raw const (*Operation::cast::<CheckTurboshaftTypeOfOp>(entry_op)).base.base,
                        op as *const OperationT<CheckTurboshaftTypeOfOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_checked_closure_op<T: Copy>(
        this: *mut Self,
        op: *const CheckedClosureOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<CheckedClosureOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_8::<CheckedClosureOp, TupleHandle<Handle<FeedbackCell>>, Handle<FeedbackCell>, 2>(
            this,
            op,
            needs_epoch_check,
        );
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<CheckedClosureOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<CheckedClosureOp>::equals_for_gvn::<TupleHandle<Handle<FeedbackCell>>, 2>(
                        &raw const (*Operation::cast::<CheckedClosureOp>(entry_op)).base.base,
                        op as *const OperationT<CheckedClosureOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_convert_js_primitive_to_object_op<T: Copy>(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToObjectOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ConvertJSPrimitiveToObjectOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<ConvertJSPrimitiveToObjectOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ConvertJSPrimitiveToObjectOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ConvertJSPrimitiveToObjectOp>::equals_for_gvn::<TupleConvertReceiverMode, 3>(
                        &raw const (*Operation::cast::<ConvertJSPrimitiveToObjectOp>(entry_op)).base.base,
                        op as *const OperationT<ConvertJSPrimitiveToObjectOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_convert_op<T: Copy>(
        this: *mut Self,
        op: *const ConvertOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ConvertOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<ConvertOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ConvertOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ConvertOp>::equals_for_gvn_operation_t_2::<TupleConvertOpKind, 1>(
                        &raw const (*Operation::cast::<ConvertOp>(entry_op)).base.base,
                        op as *const OperationT<ConvertOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_double_array_min_max_op<T: Copy>(
        this: *mut Self,
        op: *const DoubleArrayMinMaxOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<DoubleArrayMinMaxOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<DoubleArrayMinMaxOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<DoubleArrayMinMaxOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<DoubleArrayMinMaxOp>::equals_for_gvn::<TupleDoubleArrayMinMaxOpKind, 1>(
                        &raw const (*Operation::cast::<DoubleArrayMinMaxOp>(entry_op)).base.base,
                        op as *const OperationT<DoubleArrayMinMaxOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_frame_constant_op<T: Copy>(
        this: *mut Self,
        op: *const FrameConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<FrameConstantOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<FrameConstantOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<FrameConstantOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<FrameConstantOp>::equals_for_gvn::<TupleFrameConstantOpKind, 0>(
                        &raw const (*Operation::cast::<FrameConstantOp>(entry_op)).base.base,
                        op as *const OperationT<FrameConstantOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_load_stack_argument_op<T: Copy>(
        this: *mut Self,
        op: *const LoadStackArgumentOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<LoadStackArgumentOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<LoadStackArgumentOp, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<LoadStackArgumentOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<LoadStackArgumentOp>::equals_for_gvn_operation_t::<2>(
                        &raw const (*Operation::cast::<LoadStackArgumentOp>(entry_op)).base.base,
                        op as *const OperationT<LoadStackArgumentOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_load_stack_pointer_op<T: Copy>(
        this: *mut Self,
        op: *const LoadStackPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<LoadStackPointerOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<LoadStackPointerOp, 0>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<LoadStackPointerOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<LoadStackPointerOp>::equals_for_gvn_operation_t::<0>(
                        &raw const (*Operation::cast::<LoadStackPointerOp>(entry_op)).base.base,
                        op as *const OperationT<LoadStackPointerOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_load_trusted_pointer_op<T: Copy>(
        this: *mut Self,
        op: *const LoadTrustedPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<LoadTrustedPointerOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<LoadTrustedPointerOp, tuple<LoadOpKind, CppHeapPointerTagRange, i32>, 2>(
            this,
            op,
            needs_epoch_check,
        );
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<LoadTrustedPointerOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<LoadTrustedPointerOp>::equals_for_gvn_operation_t_3::<
                        LoadOpKind,
                        CppHeapPointerTagRange,
                        i32,
                        2,
                    >(
                        &raw const (*Operation::cast::<LoadTrustedPointerOp>(entry_op)).base.base,
                        op as *const OperationT<LoadTrustedPointerOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_memory_barrier_op<T: Copy>(
        this: *mut Self,
        op: *const MemoryBarrierOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<MemoryBarrierOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_memory_barrier_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<MemoryBarrierOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<MemoryBarrierOp>::equals_for_gvn::<tuple_1_6, 0>(
                        &raw const (*Operation::cast::<MemoryBarrierOp>(entry_op)).base.base,
                        op as *const OperationT<MemoryBarrierOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_object_is_numeric_value_op<T: Copy>(
        this: *mut Self,
        op: *const ObjectIsNumericValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ObjectIsNumericValueOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<ObjectIsNumericValueOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ObjectIsNumericValueOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ObjectIsNumericValueOp>::equals_for_gvn_operation_t_2::<TupleNumericKind, 1>(
                        &raw const (*Operation::cast::<ObjectIsNumericValueOp>(entry_op)).base.base,
                        op as *const OperationT<ObjectIsNumericValueOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_overflow_checked_unary_op<T: Copy>(
        this: *mut Self,
        op: *const OverflowCheckedUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<OverflowCheckedUnaryOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<OverflowCheckedUnaryOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<OverflowCheckedUnaryOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<OverflowCheckedUnaryOp>::equals_for_gvn_operation_t_2::<
                        TupleOverflowCheckedUnaryOpKind,
                        1,
                    >(
                        &raw const (*Operation::cast::<OverflowCheckedUnaryOp>(entry_op)).base.base,
                        op as *const OperationT<OverflowCheckedUnaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_prepare_for_loop_op<T: Copy>(
        this: *mut Self,
        op: *const PrepareForLoopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<PrepareForLoopOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_prepare_for_loop_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<PrepareForLoopOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<PrepareForLoopOp>::equals_for_gvn::<TupleFeedbackSource, 1>(
                        &raw const (*Operation::cast::<PrepareForLoopOp>(entry_op)).base.base,
                        op as *const OperationT<PrepareForLoopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_same_value_op<T: Copy>(
        this: *mut Self,
        op: *const SameValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<SameValueOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<SameValueOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<SameValueOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<SameValueOp>::equals_for_gvn::<TupleSameValueOpMode, 2>(
                        &raw const (*Operation::cast::<SameValueOp>(entry_op)).base.base,
                        op as *const OperationT<SameValueOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_set_stack_pointer_op<T: Copy>(
        this: *mut Self,
        op: *const SetStackPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<SetStackPointerOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<SetStackPointerOp, 1>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<SetStackPointerOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<SetStackPointerOp>::equals_for_gvn_operation_t::<1>(
                        &raw const (*Operation::cast::<SetStackPointerOp>(entry_op)).base.base,
                        op as *const OperationT<SetStackPointerOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_binop_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd128BinopOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd128BinopOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128BinopOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128BinopOp>::equals_for_gvn::<TupleSimd128BinopOpKind, 2>(
                        &raw const (*Operation::cast::<Simd128BinopOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128BinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_extract_lane_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128ExtractLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd128ExtractLaneOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd128ExtractLaneOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128ExtractLaneOp>::equals_for_gvn_operation_t_2::<
                        TupleSimd128ExtractLaneOpKind,
                        1,
                    >(
                        &raw const (*Operation::cast::<Simd128ExtractLaneOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128ExtractLaneOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_replace_lane_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128ReplaceLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd128ReplaceLaneOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd128ReplaceLaneOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128ReplaceLaneOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128ReplaceLaneOp>::equals_for_gvn_operation_t_2::<
                        TupleSimd128ReplaceLaneOpKind,
                        2,
                    >(
                        &raw const (*Operation::cast::<Simd128ReplaceLaneOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128ReplaceLaneOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_shift_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128ShiftOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd128ShiftOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd128ShiftOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128ShiftOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128ShiftOp>::equals_for_gvn::<TupleSimd128ShiftOpKind, 2>(
                        &raw const (*Operation::cast::<Simd128ShiftOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128ShiftOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_splat_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128SplatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd128SplatOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd128SplatOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128SplatOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128SplatOp>::equals_for_gvn::<TupleSimd128SplatOpKind, 1>(
                        &raw const (*Operation::cast::<Simd128SplatOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128SplatOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_ternary_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128TernaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd128TernaryOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd128TernaryOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128TernaryOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128TernaryOp>::equals_for_gvn::<TupleSimd128TernaryOpKind, 3>(
                        &raw const (*Operation::cast::<Simd128TernaryOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128TernaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_test_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128TestOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd128TestOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd128TestOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128TestOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128TestOp>::equals_for_gvn::<TupleSimd128TestOpKind, 1>(
                        &raw const (*Operation::cast::<Simd128TestOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128TestOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_unary_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128UnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd128UnaryOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd128UnaryOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128UnaryOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128UnaryOp>::equals_for_gvn::<TupleSimd128UnaryOpKind, 1>(
                        &raw const (*Operation::cast::<Simd128UnaryOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128UnaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_stack_pointer_greater_than_op<T: Copy>(
        this: *mut Self,
        op: *const StackPointerGreaterThanOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StackPointerGreaterThanOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<StackPointerGreaterThanOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StackPointerGreaterThanOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StackPointerGreaterThanOp>::equals_for_gvn::<TupleStackCheckKind, 1>(
                        &raw const (*Operation::cast::<StackPointerGreaterThanOp>(entry_op)).base.base,
                        op as *const OperationT<StackPointerGreaterThanOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_stack_slot_op<T: Copy>(
        this: *mut Self,
        op: *const StackSlotOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StackSlotOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<StackSlotOp, tuple<i32, i32, bool>, 0>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StackSlotOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StackSlotOp>::equals_for_gvn_operation_t_3::<i32, i32, bool, 0>(
                        &raw const (*Operation::cast::<StackSlotOp>(entry_op)).base.base,
                        op as *const OperationT<StackSlotOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_string_from_code_point_at_op<T: Copy>(
        this: *mut Self,
        op: *const StringFromCodePointAtOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StringFromCodePointAtOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<StringFromCodePointAtOp, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StringFromCodePointAtOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StringFromCodePointAtOp>::equals_for_gvn_operation_t::<2>(
                        &raw const (*Operation::cast::<StringFromCodePointAtOp>(entry_op)).base.base,
                        op as *const OperationT<StringFromCodePointAtOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_transition_elements_kind_op<T: Copy>(
        this: *mut Self,
        op: *const TransitionElementsKindOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<TransitionElementsKindOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_9::<TransitionElementsKindOp, TupleElementsTransition, ElementsTransition, 1>(
            this,
            op,
            needs_epoch_check,
        );
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<TransitionElementsKindOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<TransitionElementsKindOp>::equals_for_gvn_operation_t_10::<
                        TupleElementsTransition,
                        1,
                        ElementsTransition,
                    >(
                        &raw const (*Operation::cast::<TransitionElementsKindOp>(entry_op)).base.base,
                        op as *const OperationT<TransitionElementsKindOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_2<Op: Copy, T: Copy, const N: u8, U: Copy>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        OperationT<Op>: operations::Effects,
        Self: ComputeHashTrapIfOp<Op> + Asm<T>,
        T: OutputGraph + CurrentBlock,
        Op: Options<U>,
        *const U: OptionsTupleEqualsBool,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Op>(this, op);
        let same_block_only = false;
        let hash = <Self as ComputeHashTrapIfOp<Op>>::compute_hash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<N>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Op>::equals_for_gvn_operation_t_6::<U>(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_try_change_op<T: Copy>(
        this: *mut Self,
        op: *const TryChangeOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<TryChangeOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<TryChangeOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<TryChangeOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<TryChangeOp>::equals_for_gvn_operation_t_3::<
                        TryChangeOpKind,
                        FloatRepresentation,
                        WordRepresentation,
                        1,
                    >(
                        &raw const (*Operation::cast::<TryChangeOp>(entry_op)).base.base,
                        op as *const OperationT<TryChangeOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_typed_array_length_op<T: Copy>(
        this: *mut Self,
        op: *const TypedArrayLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<TypedArrayLengthOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<TypedArrayLengthOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<TypedArrayLengthOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<TypedArrayLengthOp>::equals_for_gvn::<TupleElementsKind, 1>(
                        &raw const (*Operation::cast::<TypedArrayLengthOp>(entry_op)).base.base,
                        op as *const OperationT<TypedArrayLengthOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_word32_pair_binop_op<T: Copy>(
        this: *mut Self,
        op: *const Word32PairBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Word32PairBinopOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Word32PairBinopOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Word32PairBinopOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Word32PairBinopOp>::equals_for_gvn::<TupleWord32PairBinopOpKind, 4>(
                        &raw const (*Operation::cast::<Word32PairBinopOp>(entry_op)).base.base,
                        op as *const OperationT<Word32PairBinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_any_convert_extern_op<T: Copy>(
        this: *mut Self,
        op: *const AnyConvertExternOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<AnyConvertExternOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<AnyConvertExternOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<AnyConvertExternOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<AnyConvertExternOp>::equals_for_gvn_operation_t_2::<TupleSharedFlag, 1>(
                        &raw const (*Operation::cast::<AnyConvertExternOp>(entry_op)).base.base,
                        op as *const OperationT<AnyConvertExternOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_array_atomic_rmw_op<T: Copy>(
        this: *mut Self,
        op: *const ArrayAtomicRMWOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<ArrayAtomicRMWOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_array_atomic_rmw_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ArrayAtomicRMWOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ArrayAtomicRMWOp>::equals_for_gvn_array_atomic_rmw_op(
                        Operation::cast::<ArrayAtomicRMWOp>(entry_op) as *const OperationT<ArrayAtomicRMWOp>,
                        op as *const OperationT<ArrayAtomicRMWOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_array_get_op<T: Copy>(
        this: *mut Self,
        op: *const ArrayGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<ArrayGetOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<ArrayGetOp, TupleArrayType, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ArrayGetOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ArrayGetOp>::equals_for_gvn_array_get_op(
                        &raw const (*Operation::cast::<ArrayGetOp>(entry_op)).base.base,
                        op as *const OperationT<ArrayGetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_array_length_op<T: Copy>(
        this: *mut Self,
        op: *const ArrayLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<ArrayLengthOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_array_length_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ArrayLengthOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ArrayLengthOp>::equals_for_gvn_operation_t_6::<TupleCheckForNull>(
                        Operation::cast::<ArrayLengthOp>(entry_op) as *const OperationT<ArrayLengthOp>,
                        op as *const OperationT<ArrayLengthOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_array_set_op<T: Copy>(
        this: *mut Self,
        op: *const ArraySetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<ArraySetOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<ArraySetOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ArraySetOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ArraySetOp>::equals_for_gvn_array_set_op(
                        &raw const (*Operation::cast::<ArraySetOp>(entry_op)).base.base,
                        op as *const OperationT<ArraySetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_dead_op<T: Copy>(
        this: *mut Self,
        op: *const DeadOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<DeadOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<DeadOp, 0>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<DeadOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<DeadOp>::equals_for_gvn_operation_t::<0>(
                        &raw const (*Operation::cast::<DeadOp>(entry_op)).base.base,
                        op as *const OperationT<DeadOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_extern_convert_any_op<T: Copy>(
        this: *mut Self,
        op: *const ExternConvertAnyOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<ExternConvertAnyOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<ExternConvertAnyOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ExternConvertAnyOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<ExternConvertAnyOp>::equals_for_gvn::<TupleBool, 1>(
                        &raw const (*Operation::cast::<ExternConvertAnyOp>(entry_op)).base.base,
                        op as *const OperationT<ExternConvertAnyOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_global_get_op<T: Copy>(
        this: *mut Self,
        op: *const GlobalGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<GlobalGetOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<GlobalGetOp, tuple_1<*const WasmGlobal>, 1>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<GlobalGetOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<GlobalGetOp>::equals_for_gvn::<tuple_1<*const WasmGlobal>, 1>(
                        &raw const (*Operation::cast::<GlobalGetOp>(entry_op)).base.base,
                        op as *const OperationT<GlobalGetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_global_set_op<T: Copy>(
        this: *mut Self,
        op: *const GlobalSetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<GlobalSetOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<GlobalSetOp, tuple_1<*const WasmGlobal>, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<GlobalSetOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<GlobalSetOp>::equals_for_gvn::<tuple_1<*const WasmGlobal>, 2>(
                        &raw const (*Operation::cast::<GlobalSetOp>(entry_op)).base.base,
                        op as *const OperationT<GlobalSetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_is_null_op<T: Copy>(
        this: *mut Self,
        op: *const IsNullOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<IsNullOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<IsNullOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<IsNullOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<IsNullOp>::equals_for_gvn::<TupleValueType, 1>(
                        &raw const (*Operation::cast::<IsNullOp>(entry_op)).base.base,
                        op as *const OperationT<IsNullOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_is_root_constant_op<T: Copy>(
        this: *mut Self,
        op: *const IsRootConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<IsRootConstantOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<IsRootConstantOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<IsRootConstantOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<IsRootConstantOp>::equals_for_gvn::<TupleRootIndex, 1>(
                        &raw const (*Operation::cast::<IsRootConstantOp>(entry_op)).base.base,
                        op as *const OperationT<IsRootConstantOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_memory_copy_op<T: Copy>(
        this: *mut Self,
        op: *const MemoryCopyOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<MemoryCopyOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<MemoryCopyOp, 3>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<MemoryCopyOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<MemoryCopyOp>::equals_for_gvn_operation_t::<3>(
                        &raw const (*Operation::cast::<MemoryCopyOp>(entry_op)).base.base,
                        op as *const OperationT<MemoryCopyOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_memory_fill_op<T: Copy>(
        this: *mut Self,
        op: *const MemoryFillOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<MemoryFillOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<MemoryFillOp, 3>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<MemoryFillOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<MemoryFillOp>::equals_for_gvn_operation_t::<3>(
                        &raw const (*Operation::cast::<MemoryFillOp>(entry_op)).base.base,
                        op as *const OperationT<MemoryFillOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_null_op<T: Copy>(
        this: *mut Self,
        op: *const NullOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<NullOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<NullOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<NullOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<NullOp>::equals_for_gvn::<TupleValueType, 0>(
                        &raw const (*Operation::cast::<NullOp>(entry_op)).base.base,
                        op as *const OperationT<NullOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_pause_op<T: Copy>(
        this: *mut Self,
        op: *const PauseOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<PauseOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<PauseOp, 0>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<PauseOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<PauseOp>::equals_for_gvn_operation_t::<0>(
                        &raw const (*Operation::cast::<PauseOp>(entry_op)).base.base,
                        op as *const OperationT<PauseOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_root_constant_op<T: Copy>(
        this: *mut Self,
        op: *const RootConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<RootConstantOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<RootConstantOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<RootConstantOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<RootConstantOp>::equals_for_gvn::<TupleRootIndex, 0>(
                        &raw const (*Operation::cast::<RootConstantOp>(entry_op)).base.base,
                        op as *const OperationT<RootConstantOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_constant_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd128ConstantOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<Simd128ConstantOp, TupleArray<array<u8, 16>>, 0>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128ConstantOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128ConstantOp>::equals_for_gvn_operation_t_9::<16>(
                        &raw const (*Operation::cast::<Simd128ConstantOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128ConstantOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_lane_memory_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128LaneMemoryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<Simd128LaneMemoryOp>(this, op);
        let same_block_only = false;
        let hash =
            Self::compute_hash_3::<Simd128LaneMemoryOp, TupleSimd128LaneMemoryOpMode, 3>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128LaneMemoryOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128LaneMemoryOp>::equals_for_gvn_operation_t_8::<
                        Simd128LaneMemoryOpMode,
                        LoadOpKind,
                        LaneKind,
                        u8,
                        i32,
                        3,
                    >(
                        &raw const (*Operation::cast::<Simd128LaneMemoryOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128LaneMemoryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_load_pair_deinterleave_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128LoadPairDeinterleaveOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<Simd128LoadPairDeinterleaveOp>(this, op);
        let same_block_only = false;
        let hash =
            Self::compute_hash_3::<Simd128LoadPairDeinterleaveOp, TupleLoadOpKind, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128LoadPairDeinterleaveOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128LoadPairDeinterleaveOp>::equals_for_gvn_operation_t_2::<TupleLoadOpKind, 2>(
                        &raw const (*Operation::cast::<Simd128LoadPairDeinterleaveOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128LoadPairDeinterleaveOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_load_transform_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128LoadTransformOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<Simd128LoadTransformOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<
            Simd128LoadTransformOp,
            tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>,
            2,
        >(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128LoadTransformOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128LoadTransformOp>::equals_for_gvn_operation_t_3::<
                        LoadOpKind,
                        Simd128LoadTransformOpTransformKind,
                        i32,
                        2,
                    >(
                        &raw const (*Operation::cast::<Simd128LoadTransformOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128LoadTransformOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_move_lane_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128MoveLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd128MoveLaneOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd128MoveLaneOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128MoveLaneOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128MoveLaneOp>::equals_for_gvn_operation_t_3::<
                        Simd128ReplaceLaneOpKind,
                        u8,
                        u8,
                        2,
                    >(
                        &raw const (*Operation::cast::<Simd128MoveLaneOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128MoveLaneOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_reduce_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128ReduceOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd128ReduceOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd128ReduceOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128ReduceOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128ReduceOp>::equals_for_gvn::<TupleSimd128ReduceOpKind, 1>(
                        &raw const (*Operation::cast::<Simd128ReduceOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128ReduceOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd128_shuffle_op<T: Copy>(
        this: *mut Self,
        op: *const Simd128ShuffleOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd128ShuffleOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_5::<
            Simd128ShuffleOp,
            TupleSimd128ShuffleOpKind,
            Simd128ShuffleOpKind,
            array<u8, 16>,
            2,
        >(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd128ShuffleOp>::equals_for_gvn_simd128_shuffle_op(
                        &raw const (*Operation::cast::<Simd128ShuffleOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128ShuffleOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd256_binop_op<T: Copy>(
        this: *mut Self,
        op: *const Simd256BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd256BinopOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd256BinopOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd256BinopOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd256BinopOp>::equals_for_gvn::<TupleSimd256BinopOpKind, 2>(
                        &raw const (*Operation::cast::<Simd256BinopOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256BinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd256_constant_op<T: Copy>(
        this: *mut Self,
        op: *const Simd256ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd256ConstantOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<Simd256ConstantOp, TupleArray<array<u8, 32>>, 0>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd256ConstantOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd256ConstantOp>::equals_for_gvn_operation_t_9::<32>(
                        &raw const (*Operation::cast::<Simd256ConstantOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256ConstantOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd256_extract128_lane_op<T: Copy>(
        this: *mut Self,
        op: *const Simd256Extract128LaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd256Extract128LaneOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd256Extract128LaneOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd256Extract128LaneOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd256Extract128LaneOp>::equals_for_gvn::<tuple_1_6, 1>(
                        &raw const (*Operation::cast::<Simd256Extract128LaneOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256Extract128LaneOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd256_load_transform_op<T: Copy>(
        this: *mut Self,
        op: *const Simd256LoadTransformOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<Simd256LoadTransformOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<
            Simd256LoadTransformOp,
            tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>,
            2,
        >(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd256LoadTransformOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd256LoadTransformOp>::equals_for_gvn_operation_t_3::<
                        LoadOpKind,
                        Simd256LoadTransformOpTransformKind,
                        i32,
                        2,
                    >(
                        &raw const (*Operation::cast::<Simd256LoadTransformOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256LoadTransformOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd256_shift_op<T: Copy>(
        this: *mut Self,
        op: *const Simd256ShiftOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd256ShiftOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd256ShiftOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd256ShiftOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd256ShiftOp>::equals_for_gvn::<TupleSimd256ShiftOpKind, 2>(
                        &raw const (*Operation::cast::<Simd256ShiftOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256ShiftOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd256_shufd_op<T: Copy>(
        this: *mut Self,
        op: *const Simd256ShufdOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd256ShufdOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd256ShufdOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd256ShufdOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd256ShufdOp>::equals_for_gvn::<tuple_1_6, 1>(
                        &raw const (*Operation::cast::<Simd256ShufdOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256ShufdOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd256_shufps_op<T: Copy>(
        this: *mut Self,
        op: *const Simd256ShufpsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd256ShufpsOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd256ShufpsOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd256ShufpsOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd256ShufpsOp>::equals_for_gvn::<tuple_1_6, 2>(
                        &raw const (*Operation::cast::<Simd256ShufpsOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256ShufpsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd256_splat_op<T: Copy>(
        this: *mut Self,
        op: *const Simd256SplatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd256SplatOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd256SplatOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd256SplatOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd256SplatOp>::equals_for_gvn::<TupleSimd256SplatOpKind, 1>(
                        &raw const (*Operation::cast::<Simd256SplatOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256SplatOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd256_ternary_op<T: Copy>(
        this: *mut Self,
        op: *const Simd256TernaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd256TernaryOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd256TernaryOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd256TernaryOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd256TernaryOp>::equals_for_gvn::<TupleSimd256TernaryOpKind, 3>(
                        &raw const (*Operation::cast::<Simd256TernaryOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256TernaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd256_unary_op<T: Copy>(
        this: *mut Self,
        op: *const Simd256UnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd256UnaryOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd256UnaryOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd256UnaryOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd256UnaryOp>::equals_for_gvn::<TupleSimd256UnaryOpKind, 1>(
                        &raw const (*Operation::cast::<Simd256UnaryOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256UnaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd256_unpack_op<T: Copy>(
        this: *mut Self,
        op: *const Simd256UnpackOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Simd256UnpackOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Simd256UnpackOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Simd256UnpackOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Simd256UnpackOp>::equals_for_gvn::<TupleSimd256UnpackOpKind, 2>(
                        &raw const (*Operation::cast::<Simd256UnpackOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256UnpackOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_simd_pack128_to256_op<T: Copy>(
        this: *mut Self,
        op: *const SimdPack128To256Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<SimdPack128To256Op>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<SimdPack128To256Op, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<SimdPack128To256Op>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<SimdPack128To256Op>::equals_for_gvn_operation_t::<2>(
                        &raw const (*Operation::cast::<SimdPack128To256Op>(entry_op)).base.base,
                        op as *const OperationT<SimdPack128To256Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_string_as_wtf16_op<T: Copy>(
        this: *mut Self,
        op: *const StringAsWtf16Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<StringAsWtf16Op>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<StringAsWtf16Op, 1>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StringAsWtf16Op>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StringAsWtf16Op>::equals_for_gvn_operation_t::<1>(
                        &raw const (*Operation::cast::<StringAsWtf16Op>(entry_op)).base.base,
                        op as *const OperationT<StringAsWtf16Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_3<Op: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: Effects + Options<tuple_6<T, U, V, W, CheckForNull, X>>,
        *const ConstVector<OpIndex>: FastHashCombineOpIndex<
                *const tuple_6<T, U, V, W, CheckForNull, X>,
                ConstVector<OpIndex>,
                tuple_6<T, U, V, W, CheckForNull, X>,
                (),
            >,
        OperationT<Op>: Opcode_4,
        Y: OutputGraph + CurrentBlock,
        Self: Asm<Y>,
        *const tuple_6<T, U, V, W, CheckForNull, X>: OptionsTupleEqualsStructType_2,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<Op>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_4::<Op, tuple_6<T, U, V, W, CheckForNull, X>>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<Y as OutputGraph>::output_graph(<Self as Asm<Y>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<N>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<Y as CurrentBlock>::current_block(<Self as Asm<Y>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Op>::equals_for_gvn_operation_t_11::<T, U, V, W, X>(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_struct_set_op<T: Copy>(
        this: *mut Self,
        op: *const StructSetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<StructSetOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_4::<StructSetOp, TupleStructTypeCheckForNull>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<StructSetOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<StructSetOp>::equals_for_gvn_struct_set_op(
                        Operation::cast::<StructSetOp>(entry_op) as *const OperationT<StructSetOp>,
                        op as *const OperationT<StructSetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_wasm_allocate_array_op<T: Copy>(
        this: *mut Self,
        op: *const WasmAllocateArrayOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<WasmAllocateArrayOp>(this, op);
        let same_block_only = false;
        let hash =
            Self::compute_hash_3::<WasmAllocateArrayOp, tuple_1<*const ArrayType>, 2>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<WasmAllocateArrayOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<WasmAllocateArrayOp>::equals_for_gvn::<tuple_1<*const ArrayType>, 2>(
                        &raw const (*Operation::cast::<WasmAllocateArrayOp>(entry_op)).base.base,
                        op as *const OperationT<WasmAllocateArrayOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_wasm_allocate_struct_op<T: Copy>(
        this: *mut Self,
        op: *const WasmAllocateStructOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<WasmAllocateStructOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<WasmAllocateStructOp, TupleStructType, 1>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<WasmAllocateStructOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<WasmAllocateStructOp>::equals_for_gvn_operation_t_2::<TupleStructType, 1>(
                        &raw const (*Operation::cast::<WasmAllocateStructOp>(entry_op)).base.base,
                        op as *const OperationT<WasmAllocateStructOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_wasm_fx_arg_buffer_op<T: Copy>(
        this: *mut Self,
        op: *const WasmFXArgBufferOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<WasmFXArgBufferOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<WasmFXArgBufferOp, 0>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<WasmFXArgBufferOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<WasmFXArgBufferOp>::equals_for_gvn_operation_t::<0>(
                        &raw const (*Operation::cast::<WasmFXArgBufferOp>(entry_op)).base.base,
                        op as *const OperationT<WasmFXArgBufferOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_wasm_inc_coverage_counter_op<T: Copy>(
        this: *mut Self,
        op: *const WasmIncCoverageCounterOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<WasmIncCoverageCounterOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<WasmIncCoverageCounterOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<WasmIncCoverageCounterOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<WasmIncCoverageCounterOp>::equals_for_gvn::<tuple_1_4, 0>(
                        &raw const (*Operation::cast::<WasmIncCoverageCounterOp>(entry_op)).base.base,
                        op as *const OperationT<WasmIncCoverageCounterOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_wasm_ref_func_op<T: Copy>(
        this: *mut Self,
        op: *const WasmRefFuncOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<WasmRefFuncOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_wasm_ref_func_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<WasmRefFuncOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<WasmRefFuncOp>::equals_for_gvn::<tuple_1_5, 1>(
                        &raw const (*Operation::cast::<WasmRefFuncOp>(entry_op)).base.base,
                        op as *const OperationT<WasmRefFuncOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_wasm_stack_check_op<T: Copy>(
        this: *mut Self,
        op: *const WasmStackCheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2::<WasmStackCheckOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<WasmStackCheckOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<WasmStackCheckOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<WasmStackCheckOp>::equals_for_gvn::<TupleJSStackCheckOpKind, 0>(
                        &raw const (*Operation::cast::<WasmStackCheckOp>(entry_op)).base.base,
                        op as *const OperationT<WasmStackCheckOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_wasm_type_annotation_op<T: Copy>(
        this: *mut Self,
        op: *const WasmTypeAnnotationOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<WasmTypeAnnotationOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<WasmTypeAnnotationOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<WasmTypeAnnotationOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<WasmTypeAnnotationOp>::equals_for_gvn::<TupleValueType, 1>(
                        &raw const (*Operation::cast::<WasmTypeAnnotationOp>(entry_op)).base.base,
                        op as *const OperationT<WasmTypeAnnotationOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_4<Op: Copy, T: Copy, const N: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        OperationT<Op>: operations::Effects + Opcode_9,
        Op: Options<TupleWasmTypeCheckConfig>,
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Op>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_10::<Op>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<N>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Op>::equals_for_gvn_operation_t_5::<TupleWasmTypeCheckConfig>(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_word64_add3_op<T: Copy>(
        this: *mut Self,
        op: *const Word64Add3Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Word64Add3Op>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2::<Word64Add3Op, 3>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Word64Add3Op>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Word64Add3Op>::equals_for_gvn_operation_t::<3>(
                        &raw const (*Operation::cast::<Word64Add3Op>(entry_op)).base.base,
                        op as *const OperationT<Word64Add3Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_word64_add_sub128_binop_op<T: Copy>(
        this: *mut Self,
        op: *const Word64AddSub128BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Word64AddSub128BinopOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Word64AddSub128BinopOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Word64AddSub128BinopOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Word64AddSub128BinopOp>::equals_for_gvn::<TupleWord64AddSub128BinopOpKind, 4>(
                        &raw const (*Operation::cast::<Word64AddSub128BinopOp>(entry_op)).base.base,
                        op as *const OperationT<Word64AddSub128BinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_word64_mul_wide_op<T: Copy>(
        this: *mut Self,
        op: *const Word64MulWideOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check::<Word64MulWideOp>(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash::<Word64MulWideOp>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::<Next>::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<Word64MulWideOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Word64MulWideOp>::equals_for_gvn::<TupleWord64MulWideOpKind, 2>(
                        &raw const (*Operation::cast::<Word64MulWideOp>(entry_op)).base.base,
                        op as *const OperationT<Word64MulWideOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::next_entry_index(this, i);
        }
    }

    /// Remove all of the Entries of the current depth.
    #[inline]
    pub unsafe fn clear_current_depth_entries(this: *mut Self) {
        let mut entry = *ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::back_mut(&raw mut (*this).depths_heads);
        while !entry.is_null() {
            (*entry).hash = 0;
            let next_entry = (*entry).depth_neighboring_entry;
            (*entry).depth_neighboring_entry = std::ptr::null_mut::<ValueNumberingReducerEntry<Next>>();
            entry = next_entry;
            (*this).entry_count = (*this).entry_count.wrapping_sub(1);
        }
        ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::pop_back(&raw mut (*this).depths_heads);
        ZoneVector::<*mut Block>::pop_back(&raw mut (*this).dominator_path);
    }

    /// If the table is too full, double its size and re-insert the old entries.
    #[inline]
    pub unsafe fn rehash_if_needed<T: Copy>(this: *mut Self)
    where
        T: PhaseZone,
        Self: Asm<T>,
    {
        if (*this).table.size().wrapping_sub((*this).table.size() / 4) > (*this).entry_count {
            return;
        }
        (*this).table = Zone::new_vector::<ValueNumberingReducerEntry<Next>>(
            <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)),
            (*this).table.size().wrapping_mul(2),
        );
        let new_table = (*this).table;
        (*this).mask = (*this).table.size().wrapping_sub(1);
        let mask = (*this).mask;
        let mut depth_idx: usize = 0;
        while depth_idx < ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::size(&raw const (*this).depths_heads) {
            // It's important to fill the new hash by inserting data in increasing
            // depth order, in order to avoid holes when later calling
            // clear_current_depth_entries. Consider for instance:
            //
            //  ---+------+------+------+----
            //     |  a1  |  a2  |  a3  |
            //  ---+------+------+------+----
            //
            // Where a1, a2 and a3 have the same hash. By construction, we know that
            // depth(a1) <= depth(a2) <= depth(a3). If, when re-hashing, we were to
            // insert them in another order, say:
            //
            //  ---+------+------+------+----
            //     |  a3  |  a1  |  a2  |
            //  ---+------+------+------+----
            //
            // Then, when we'll call clear_current_depth_entries to remove entries from
            // a3's depth, we'll get this:
            //
            //  ---+------+------+------+----
            //     | null |  a1  |  a2  |
            //  ---+------+------+------+----
            //
            // And, when looking if a1 is in the hash, we'd find a "null" where we
            // expect it, and assume that it's not present. If, instead, we always
            // conserve the increasing depth order, then when removing a3, we'd get:
            //
            //  ---+------+------+------+----
            //     |  a1  |  a2  | null |
            //  ---+------+------+------+----
            //
            // Where we can still find a1 and a2.
            let mut entry = *ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::index_mut(
                &raw mut (*this).depths_heads,
                depth_idx,
            );
            *ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::index_mut(&raw mut (*this).depths_heads, depth_idx) =
                std::ptr::null_mut::<ValueNumberingReducerEntry<Next>>();
            while !entry.is_null() {
                let mut i = (*entry).hash & mask;
                loop {
                    if (*new_table.index(i)).hash == 0 {
                        ValueNumberingReducerEntry::<Next>::assign(new_table.index(i), entry);
                        let next_entry = (*entry).depth_neighboring_entry;
                        (*new_table.index(i)).depth_neighboring_entry = *ZoneVector::<
                            *mut ValueNumberingReducerEntry<Next>,
                        >::index_mut(
                            &raw mut (*this).depths_heads, depth_idx
                        );
                        *ZoneVector::<*mut ValueNumberingReducerEntry<Next>>::index_mut(
                            &raw mut (*this).depths_heads,
                            depth_idx,
                        ) = new_table.index(i);
                        entry = next_entry;
                        break;
                    }
                    i = Self::next_entry_index(this, i);
                }
            }
            depth_idx += 1;
        }
    }

    #[inline]
    pub unsafe fn compute_hash<Op: Copy>(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize
    where
        OperationT<Op>: HashValue,
    {
        let mut hash = <OperationT<Op> as HashValue>::hash_value(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_3<Op: Copy, T: Copy, const N: usize>(
        this: *mut Self,
        op: *const Op,
        needs_epoch_check: bool,
    ) -> usize
    where
        *const ConstVector<OpIndex>: FastHashCombineOpIndex<*const T, ConstVector<OpIndex>, T, ()>,
        OperationT<Op>: Opcode_3,
        FixedArityOperationT<N, Op>: InputCount,
        Op: Options<T>,
    {
        let mut hash = OperationT::<Op>::hash_value_3::<T, N>(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_4<Op: Copy, T: Copy>(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize
    where
        *const ConstVector<OpIndex>: FastHashCombineOpIndex<*const T, ConstVector<OpIndex>, T, ()>,
        OperationT<Op>: Opcode_4,
        Op: Options<T>,
    {
        let mut hash = OperationT::<Op>::hash_value_8::<T>(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_constant_op(this: *mut Self, op: *const ConstantOp, needs_epoch_check: bool) -> usize {
        let mut hash = ConstantOp::hash_value(op, HashingStrategy::Default);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_2<Op: Copy, const N: usize>(
        this: *mut Self,
        op: *const Op,
        needs_epoch_check: bool,
    ) -> usize
    where
        OperationT<Op>: Opcode_2,
        FixedArityOperationT<N, Op>: InputCount,
        Op: Options_2,
    {
        let mut hash = OperationT::<Op>::hash_value_7::<N>(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_7<Op: Copy>(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize
    where
        Op: HashValue_2,
    {
        let mut hash = <Op as HashValue_2>::hash_value(op);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_6<Op: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        op: *const Op,
        needs_epoch_check: bool,
    ) -> usize
    where
        U: FastHashCombine,
        *const T: GetOperation<*const U, U>,
        OperationT<Op>: Opcode_5,
        Op: Options<T>,
    {
        let mut hash = OperationT::<Op>::hash_value_6::<T, U>(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_make_tuple_op(
        this: *mut Self,
        op: *const MakeTupleOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<MakeTupleOp>::hash_value_13(op as *const OperationT<MakeTupleOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_5<Op: Copy, T: Copy, U: Copy, V: Copy, const N: usize>(
        this: *mut Self,
        op: *const Op,
        needs_epoch_check: bool,
    ) -> usize
    where
        *const U: FastHashCombineGrowFastElementsMode<V>,
        *const T: fast_hash::Get<U, V> + Get_2<V, U>,
        OperationT<Op>: Opcode_8,
        FixedArityOperationT<N, Op>: InputCount,
        Op: Options<T>,
    {
        let mut hash = OperationT::<Op>::hash_value_9::<T, U, V, N>(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_8<Op: Copy, T: Copy, U: Copy, const N: usize>(
        this: *mut Self,
        op: *const Op,
        needs_epoch_check: bool,
    ) -> usize
    where
        U: FastHashCombine,
        *const T: GetOperation<*const U, U>,
        OperationT<Op>: Opcode_10,
        FixedArityOperationT<N, Op>: InputCount,
        Op: Options<T>,
    {
        let mut hash = OperationT::<Op>::hash_value_11::<T, U, N>(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_9<Op: Copy, T: Copy, U: Copy, const N: usize>(
        this: *mut Self,
        op: *const Op,
        needs_epoch_check: bool,
    ) -> usize
    where
        U: HashValueWithTransition,
        *const T: GetOperation<*const U, U>,
        OperationT<Op>: Opcode_12,
        FixedArityOperationT<N, Op>: InputCount,
        Op: Options<T>,
    {
        let mut hash = OperationT::<Op>::hash_value_14::<T, U, N>(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_phi_op<T: Copy>(this: *mut Self, op: *const PhiOp, needs_epoch_check: bool) -> usize
    where
        T: CurrentBlock,
        Self: Asm<T>,
    {
        let mut hash = OperationT::<PhiOp>::hash_value_6::<TupleRegisterRepresentation, RegisterRepresentation>(
            op as *const OperationT<PhiOp>,
        );
        hash = fast_hash_combine_with_v_block_index_usize(
            Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
            hash,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_atomic_rmw_op(
        this: *mut Self,
        op: *const AtomicRMWOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<AtomicRMWOp>::hash_value_atomic_rmw_op(op as *const OperationT<AtomicRMWOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_compare_maps_op(
        this: *mut Self,
        op: *const CompareMapsOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<CompareMapsOp>::hash_value_compare_maps_op(op as *const OperationT<CompareMapsOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_memory_barrier_op(
        this: *mut Self,
        op: *const MemoryBarrierOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT::<MemoryBarrierOp>::hash_value_memory_barrier_op(op as *const OperationT<MemoryBarrierOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_prepare_for_loop_op(
        this: *mut Self,
        op: *const PrepareForLoopOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT::<PrepareForLoopOp>::hash_value_prepare_for_loop_op(op as *const OperationT<PrepareForLoopOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_trap_if_op(this: *mut Self, op: *const TrapIfOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT::<TrapIfOp>::hash_value_trap_if_op(op as *const OperationT<TrapIfOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_array_atomic_rmw_op(
        this: *mut Self,
        op: *const ArrayAtomicRMWOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT::<ArrayAtomicRMWOp>::hash_value_array_atomic_rmw_op(op as *const OperationT<ArrayAtomicRMWOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_array_length_op(
        this: *mut Self,
        op: *const ArrayLengthOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<ArrayLengthOp>::hash_value_array_length_op(op as *const OperationT<ArrayLengthOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_assert_not_null_op(
        this: *mut Self,
        op: *const AssertNotNullOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT::<AssertNotNullOp>::hash_value_assert_not_null_op(op as *const OperationT<AssertNotNullOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_wasm_ref_func_op(
        this: *mut Self,
        op: *const WasmRefFuncOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<WasmRefFuncOp>::hash_value_wasm_ref_func_op(op as *const OperationT<WasmRefFuncOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_10<Op: Copy>(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize
    where
        OperationT<Op>: Opcode_9,
        Op: Options<TupleWasmTypeCheckConfig>,
    {
        let mut hash = OperationT::<Op>::hash_value_15(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_v_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn next_entry_index(this: *mut Self, index: usize) -> usize { index.wrapping_add(1) & (*this).mask }

    #[inline]
    pub unsafe fn is_disabled(this: *mut Self) -> bool { ScopeCounter::is_active(&raw mut (*this).disabled_scope) }
}

impl<Next: Copy> Destroy for ValueNumberingReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ValueNumberingReducer::<Next>::destroy(this) }
}

/// TODO(dmercadier): Once the mapping from Operations to Blocks has been added
/// to turboshaft, remove the `block` field from the `Entry` structure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerEntry<Next> {
    pub value: OpIndex,
    pub block: BlockIndex,
    pub hash: usize,
    pub depth_neighboring_entry: *mut ValueNumberingReducerEntry<Next>,
    pub epoch: i32,
    pub _of: std::marker::PhantomData<Next>,
}

impl<Next: Copy> ValueNumberingReducerEntry<Next> {
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).hash == 0 }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            value: OpIndex::new(),
            block: BlockIndex::new(),
            hash: 0,
            depth_neighboring_entry: std::ptr::null_mut::<Self>(),
            epoch: MAX_EPOCH,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).value = (*other).value;
        (*this).block = (*other).block;
        (*this).hash = (*other).hash;
        (*this).depth_neighboring_entry = (*other).depth_neighboring_entry;
        (*this).epoch = (*other).epoch;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).value = (*other).value;
        (*this).block = (*other).block;
        (*this).hash = (*other).hash;
        (*this).depth_neighboring_entry = (*other).depth_neighboring_entry;
        (*this).epoch = (*other).epoch;
        this
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerTurbolevEarlyLoweringReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerTurbolevEarlyLoweringReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerSimplifiedOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerSimplifiedOptimizationReducer
    }

    #[inline]
    pub unsafe fn reduce_fast_api_call_object(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: V<Object>,
        args_3: V<Context>,
        args_4: ConstVector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        let next_index =
            Graph::next_operation_index(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>::reduce_fast_api_call::<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, args, args_2, args_3, args_4, args_5, args_6);
        Self::update_epoch::<FastApiCallOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_simd128_shift_simd128(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Word32>,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        let next_index =
            Graph::next_operation_index(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>::reduce_simd128_shift(
            this as *mut GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd128ShiftOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<
            Simd128ShiftOp,
            AssemblerSimplifiedOptimizationReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_splat_any(this: *mut Self, args: V<Any>, args_2: Simd128SplatOpKind) -> OpIndex {
        let next_index =
            Graph::next_operation_index(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>::reduce_simd128_splat(
            this as *mut GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128SplatOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<
            Simd128SplatOp,
            AssemblerSimplifiedOptimizationReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_switch_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let next_index =
            Graph::next_operation_index(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)));
        let result =
            ReducerBase::<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>::reduce_switch::<
                GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            >(
                this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                V::<Word32>::from_op_index(args),
                args_2,
                args_3,
                args_4,
            )
            .base;
        Self::update_epoch::<SwitchOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBlockInstrumentationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBlockInstrumentationReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerIfElseCascadeToSwitchReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerIfElseCascadeToSwitchReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLateEscapeAnalysisReducerValueNumberingReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerLateEscapeAnalysisReducerValueNumberingReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLateLoadEliminationReducerMachineOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerLateLoadEliminationReducerMachineOptimizationReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLoopOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerLoopOptimizationReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLoopPeelingReducerMachineOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerLoopPeelingReducerMachineOptimizationReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerMachineOptimizationReducerBranchEliminationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerMachineOptimizationReducerBranchEliminationReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerMachineOptimizationReducerMemoryOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerMachineOptimizationReducerMemoryOptimizationReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerMachineOptimizationReducerValueNumberingReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerMachineOptimizationReducerValueNumberingReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerMaglevAssertTypesReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerMaglevAssertTypesReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmInJSInliningReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerWasmInJSInliningReducer
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer
    }
}

impl ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerAssertTypesReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerAssertTypesReducer
    }

    #[inline]
    pub unsafe fn reduce_branch(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result =
            UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_branch::<
                V<Word32>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                (),
                (),
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, args, args_2, args_3, args_4
            );
        Self::update_epoch::<BranchOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_catch_block_begin::<
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>);
        Self::update_epoch::<CatchBlockBeginOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_check_turboshaft_type_of(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_check_turboshaft_type_of(
            this as *mut TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<CheckTurboshaftTypeOfOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<
            CheckTurboshaftTypeOfOp,
            AssemblerAssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_comparison(
            this as *mut TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            V::<Any>::from_op_index(args),
            V::<Any>::from_op_index(args_2),
            args_3,
            args_4,
        )
        .base;
        Self::update_epoch::<ComparisonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<
            ComparisonOp,
            AssemblerAssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_constant_constant_op_storage(
        this: *mut Self,
        args: ConstantOpKind,
        args_2: ConstantOpStorage,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_constant(
            this as *mut TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            args,
            args_2,
        );
        Self::update_epoch::<ConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<
            ConstantOp,
            AssemblerAssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_fast_api_call(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_fast_api_call::<
            OpIndex,
            Vector<OpIndex>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::update_epoch::<FastApiCallOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_float_binop(
            this as *mut TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            V::<Float>::from_op_index(args),
            V::<Float>::from_op_index(args_2),
            args_3,
            args_4,
        )
        .base;
        Self::update_epoch::<FloatBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<
            FloatBinopOp,
            AssemblerAssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_generic_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_generic_binop::<
            OpIndex,
            OpIndex,
            OpIndex,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::update_epoch::<GenericBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_generic_unop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_generic_unop::<
            OpIndex,
            OpIndex,
            OpIndex,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<GenericUnopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_goto::<
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            (),
            (),
        >(this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, args, args_2);
        Self::update_epoch::<GotoOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_load_dictionary_field(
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
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_load_dictionary_field::<
            OpIndex,
            OpIndex,
            OpIndex,
            OpIndex,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::update_epoch::<LoadDictionaryFieldOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_overflow_checked_binop(
            this as *mut TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            V::<Word>::from_op_index(args),
            V::<Word>::from_op_index(args_2),
            args_3,
            args_4,
        );
        Self::update_epoch::<OverflowCheckedBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<
            OverflowCheckedBinopOp,
            AssemblerAssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_projection(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_projection(
            this as *mut TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            args,
            args_2,
            args_3,
        )
        .base;
        Self::update_epoch::<ProjectionOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<
            ProjectionOp,
            AssemblerAssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_locale_compare_intl(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_string_locale_compare_intl::<
            OpIndex,
            OpIndex,
            OpIndex,
            OpIndex,
            OpIndex,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        Self::update_epoch::<StringLocaleCompareIntlOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_string_to_case_intl(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_string_to_case_intl::<
            OpIndex,
            OpIndex,
            OpIndex,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<StringToCaseIntlOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_switch(
        this: *mut Self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result =
            UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_switch::<
                V<Word32>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                (),
                (),
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, args, args_2, args_3, args_4
            );
        Self::update_epoch::<SwitchOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_to_number_or_numeric(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_to_number_or_numeric::<
            OpIndex,
            OpIndex,
            OpIndex,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<ToNumberOrNumericOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(Self::asm(this)));
        let result = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_word_binop(
            this as *mut TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            V::<Word>::from_op_index(args),
            V::<Word>::from_op_index(args_2),
            args_3,
            args_4,
        )
        .base;
        Self::update_epoch::<WordBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<
            WordBinopOp,
            AssemblerAssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) {
        Self::record_old_epoch_and_set_new(this, block);
        TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::bind::<AssemblerAssertTypesReducer>(
            this as *mut TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            block,
        );
        Self::reset_to_block(this, block);
        ZoneVector::<*mut Block>::push_back_copy(&raw mut (*this).dominator_path, &raw const block);
        ZoneVector::<*mut ValueNumberingReducerEntry<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>::push_back(&raw mut (*this).depths_heads, &mut std::ptr::null_mut::<ValueNumberingReducerEntry<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>());
    }
}

impl<T: Copy, U: Copy> ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>> {
    #[inline]
    pub unsafe fn reduce_branch<V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
        Self: Asm<T>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_branch_2::<V>(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            index::V::<Word32>::from_op_index(args),
            args_2,
            args_3,
            args_4,
        )
        .base;
        Self::update_epoch::<BranchOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_call_2<V: Copy>(
        this: *mut Self,
        args: index::V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex
    where
        T: OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + EffectHandlersForNextCall
            + CurrentCatchBlock
            + NewBlock
            + CurrentBlock
            + AddPredecessor
            + BindReachable
            + Get,
        Self: Asm<T>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_call_2::<V>(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base;
        Self::update_epoch_2::<CallOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin<V: Copy, W: Copy, X: Copy, Y: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        Self: Asm<T>,
        V: GetSourcePositionFor,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: PhiOpIndex<W, X, Y>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_catch_block_begin_2::<V, W, X, Y>(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>,
        )
        .base;
        Self::update_epoch::<CatchBlockBeginOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_comparison<V: Copy, Args3: Copy, W: Copy>(
        this: *mut Self,
        args: index::V<V>,
        args_2: index::V<V>,
        args_3: ComparisonOpKind,
        args_4: Args3,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        OperationT<ComparisonOp>: MakeShadowyOpIndex<ShadowyOpIndex, ComparisonOpKind, Args3, ComparisonOp>,
        W: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = GraphEmitter::<StackBottom<T, U>>::reduce_comparison_2::<V, Args3, W>(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<ComparisonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ComparisonOp, T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_constant<Args1: Copy, V: Copy>(this: *mut Self, args: ConstantOpKind, args_2: Args1) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        OperationT<ConstantOp>: Make<ConstantOpKind, Args1, ConstantOp>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = GraphEmitter::<StackBottom<T, U>>::reduce_constant_2::<Args1, V>(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
        );
        Self::update_epoch::<ConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ConstantOp, T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_float_binop<V: Copy, W: Copy>(
        this: *mut Self,
        args: index::V<V>,
        args_2: index::V<V>,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        W: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = GraphEmitter::<StackBottom<T, U>>::reduce_float_binop_args::<V, W>(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<FloatBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<FloatBinopOp, T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_generic_binop<Args0: Copy, Args2: Copy, Args3: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args2,
        args_4: Args3,
        args_5: GenericBinopOpKind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex
    where
        T: OutputGraph
            + CurrentCatchBlock
            + EffectHandlersForNextCall
            + NewBlock
            + CurrentBlock
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + AddPredecessor
            + BindReachable,
        Self: Asm<T>,
        GraphEmitter<StackBottom<T, U>>: ReduceGenericBinop<Args0, Args2, Args3, V>,
        W: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_generic_binop::<Args0, Args2, Args3, V, W>(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
        .base;
        Self::update_epoch::<GenericBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_generic_unop<Args0: Copy, Args1: Copy, Args2: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: GenericUnopOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex
    where
        T: OutputGraph
            + CurrentCatchBlock
            + EffectHandlersForNextCall
            + NewBlock
            + CurrentBlock
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + AddPredecessor
            + BindReachable,
        Self: Asm<T>,
        GraphEmitter<StackBottom<T, U>>: ReduceGenericUnop<Args0, Args1, Args2, V>,
        W: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_generic_unop::<Args0, Args1, Args2, V, W>(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base;
        Self::update_epoch::<GenericUnopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_goto<V: Copy>(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex
    where
        T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
        Self: Asm<T>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_goto_2::<V>(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            args,
            args_2,
        )
        .base;
        Self::update_epoch::<GotoOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_load_dictionary_field<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, V: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: LazyDeoptOnThrow,
    ) -> OpIndex
    where
        T: OutputGraph
            + CurrentCatchBlock
            + EffectHandlersForNextCall
            + NewBlock
            + CurrentBlock
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + AddPredecessor
            + BindReachable,
        Self: Asm<T>,
        GraphEmitter<StackBottom<T, U>>: ReduceLoadDictionaryField<Args0, Args1, Args2, Args3, V>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_load_dictionary_field::<
            Args0,
            Args1,
            Args2,
            Args3,
            V,
        >(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        )
        .base;
        Self::update_epoch::<LoadDictionaryFieldOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop<V: Copy, W: Copy>(
        this: *mut Self,
        args: index::V<V>,
        args_2: index::V<V>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        W: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = GraphEmitter::<StackBottom<T, U>>::reduce_overflow_checked_binop_args::<V, W>(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<OverflowCheckedBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<OverflowCheckedBinopOp, T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_projection<Args0: Copy, V: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        GraphEmitter<StackBottom<T, U>>: ReduceProjection<Args0, V, (), ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <GraphEmitter<StackBottom<T, U>> as ReduceProjection<Args0, V, (), ()>>::reduce_projection(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ProjectionOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ProjectionOp, T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_locale_compare_intl<
        Args0: Copy,
        Args1: Copy,
        Args3: Copy,
        Args4: Copy,
        Args5: Copy,
        V: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args1,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex
    where
        T: OutputGraph
            + CurrentCatchBlock
            + EffectHandlersForNextCall
            + NewBlock
            + CurrentBlock
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + AddPredecessor
            + BindReachable,
        Self: Asm<T>,
        GraphEmitter<StackBottom<T, U>>: ReduceStringLocaleCompareIntl<Args0, Args1, Args3, Args4, Args5, V>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_string_locale_compare_intl::<
            Args0,
            Args1,
            Args3,
            Args4,
            Args5,
            V,
        >(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
        .base;
        Self::update_epoch::<StringLocaleCompareIntlOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_switch<V: Copy>(
        this: *mut Self,
        args: index::V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
        Self: Asm<T>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_switch::<V>(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            args,
            args_2,
            args_3,
            args_4,
        )
        .base;
        Self::update_epoch::<SwitchOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_to_number_or_numeric<Args0: Copy, Args1: Copy, Args2: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: ObjectConversion,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex
    where
        T: OutputGraph
            + CurrentCatchBlock
            + EffectHandlersForNextCall
            + NewBlock
            + CurrentBlock
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + AddPredecessor
            + BindReachable,
        Self: Asm<T>,
        GraphEmitter<StackBottom<T, U>>: ReduceToNumberOrNumeric<Args0, Args1, Args2, V>,
        W: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_to_number_or_numeric::<
            Args0,
            Args1,
            Args2,
            V,
            W,
        >(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>, args, args_2, args_3, args_4, args_5
        )
        .base;
        Self::update_epoch::<ToNumberOrNumericOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_word_binop<V: Copy, W: Copy>(
        this: *mut Self,
        args: index::V<V>,
        args_2: index::V<V>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        W: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = GraphEmitter::<StackBottom<T, U>>::reduce_word_binop_args::<V, W>(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<WordBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<WordBinopOp, T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_branch_word32<V: Copy>(
        this: *mut Self,
        args: index::V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
        Self: Asm<T>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_branch_2::<V>(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            args,
            args_2,
            args_3,
            args_4,
        )
        .base;
        Self::update_epoch::<BranchOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_call(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex
    where
        T: OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + EffectHandlersForNextCall
            + CurrentCatchBlock
            + NewBlock
            + CurrentBlock
            + AddPredecessor
            + BindReachable
            + Get,
        Self: Asm<T>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_call_2::<GraphEmitter<StackBottom<T, U>>>(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            args,
            args_2,
            args_3.to_op_index_vector(),
            args_4,
            args_5,
        )
        .base;
        Self::update_epoch_2::<CallOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_check_turboshaft_type_of<V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = GraphEmitter::<StackBottom<T, U>>::reduce_check_turboshaft_type_of::<V>(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<CheckTurboshaftTypeOfOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<CheckTurboshaftTypeOfOp, T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_comparison_op_index<V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = GraphEmitter::<StackBottom<T, U>>::reduce_comparison_op_index_2::<V>(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<ComparisonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<ComparisonOp, T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_fast_api_call<V: Copy>(
        this: *mut Self,
        args: index::V<LazyFrameState>,
        args_2: OpIndex,
        args_3: index::V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex
    where
        T: OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + CurrentCatchBlock
            + EffectHandlersForNextCall
            + NewBlock
            + CurrentBlock
            + AddPredecessor
            + BindReachable,
        Self: Asm<T>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_fast_api_call::<V>(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            args,
            index::V::<Object>::from_op_index(args_2),
            args_3,
            args_4.to_op_index_vector(),
            args_5,
            args_6,
        );
        Self::update_epoch::<FastApiCallOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_float_binop_op_index<V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = GraphEmitter::<StackBottom<T, U>>::reduce_float_binop_args_op_index::<V>(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<FloatBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<FloatBinopOp, T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop_op_index<V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = GraphEmitter::<StackBottom<T, U>>::reduce_overflow_checked_binop_args_op_index::<V>(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<OverflowCheckedBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<OverflowCheckedBinopOp, T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_to_case_intl<Args0: Copy, Args1: Copy, Args2: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex
    where
        T: OutputGraph
            + CurrentCatchBlock
            + EffectHandlersForNextCall
            + NewBlock
            + CurrentBlock
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + AddPredecessor
            + BindReachable,
        Self: Asm<T>,
        GraphEmitter<StackBottom<T, U>>: ReduceStringToCaseIntl<Args0, Args1, Args2, V>,
        W: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_string_to_case_intl::<
            Args0,
            Args1,
            Args2,
            V,
            W,
        >(
            this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>, args, args_2, args_3, args_4, args_5
        )
        .base;
        Self::update_epoch::<StringToCaseIntlOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_word_binop_op_index<V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = GraphEmitter::<StackBottom<T, U>>::reduce_word_binop_args_op_index::<V>(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<WordBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<WordBinopOp, T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) {
        Self::record_old_epoch_and_set_new(this, block);
        Self::reset_to_block(this, block);
        ZoneVector::<*mut Block>::push_back_copy(&raw mut (*this).dominator_path, &raw const block);
        ZoneVector::<*mut ValueNumberingReducerEntry<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>::push_back(&raw mut (*this).depths_heads, &mut std::ptr::null_mut::<ValueNumberingReducerEntry<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>());
    }

    #[inline]
    pub unsafe fn will_gvn_op(this: *mut Self, op: *const ComparisonOp) -> bool
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let entry = Self::find_comparison_op::<T>(this, op, std::ptr::null_mut::<usize>());
        !ValueNumberingReducerEntry::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::is_empty(
            entry,
        )
    }

    #[inline]
    pub unsafe fn gvn_disabled_scope(this: *mut Self) -> *mut ScopeCounter { &raw mut (*this).disabled_scope }
}

impl ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> {
    #[inline]
    pub unsafe fn reduce_call<Args2: Copy>(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Args2,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex
    where
        TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>: ReduceOperationWith5ArgsCallTarget<
                Args2,
                ReduceCallContinuation<AssemblerOpInterfaceAssertTypesReducer>,
                (),
                (),
            >,
    {
        let next_index =
            Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(ValueNumberingReducer::<
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >::asm(this)));
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_call::<
            Args2,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch_2::<CallOp, AssemblerAssertTypesReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_constant<Args1: Copy>(this: *mut Self, args: ConstantOpKind, args_2: Args1) -> OpIndex
    where
        ConstantOpStorage: operations::New<Args1>,
    {
        let next_index =
            Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(ValueNumberingReducer::<
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >::asm(this)));
        let result = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_constant(
            this as *mut TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            args,
            <ConstantOpStorage as operations::New<Args1>>::new(args_2),
        );
        Self::update_epoch::<ConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<
            ConstantOp,
            AssemblerAssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(this, result)
    }
}

pub const MAX_EPOCH: i32 = i32::MAX;

rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer> as Asm<AssemblerTurbolevEarlyLoweringReducer>: asm(this: *mut Self) -> *mut AssemblerTurbolevEarlyLoweringReducer = ValueNumberingReducer::<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer> as Asm<AssemblerSimplifiedOptimizationReducer>: asm(this: *mut Self) -> *mut AssemblerSimplifiedOptimizationReducer = ValueNumberingReducer::<AssemblerOpInterfaceSimplifiedOptimizationReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer> as Asm<AssemblerBlockInstrumentationReducer>: asm(this: *mut Self) -> *mut AssemblerBlockInstrumentationReducer = ValueNumberingReducer::<AssemblerOpInterfaceBlockInstrumentationReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer> as Asm<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>: asm(this: *mut Self) -> *mut AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer = ValueNumberingReducer::<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer> as Asm<AssemblerIfElseCascadeToSwitchReducer>: asm(this: *mut Self) -> *mut AssemblerIfElseCascadeToSwitchReducer = ValueNumberingReducer::<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer> as Asm<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>: asm(this: *mut Self) -> *mut AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer = ValueNumberingReducer::<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer> as Asm<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>: asm(this: *mut Self) -> *mut AssemblerLateEscapeAnalysisReducerValueNumberingReducer = ValueNumberingReducer::<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer> as Asm<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>: asm(this: *mut Self) -> *mut AssemblerLateLoadEliminationReducerMachineOptimizationReducer = ValueNumberingReducer::<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer> as Asm<AssemblerLoopOptimizationReducer>: asm(this: *mut Self) -> *mut AssemblerLoopOptimizationReducer = ValueNumberingReducer::<AssemblerOpInterfaceLoopOptimizationReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer> as Asm<AssemblerLoopPeelingReducerMachineOptimizationReducer>: asm(this: *mut Self) -> *mut AssemblerLoopPeelingReducerMachineOptimizationReducer = ValueNumberingReducer::<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer> as Asm<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>: asm(this: *mut Self) -> *mut AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer = ValueNumberingReducer::<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer> as Asm<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>: asm(this: *mut Self) -> *mut AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer = ValueNumberingReducer::<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer> as Asm<AssemblerMachineOptimizationReducerBranchEliminationReducer>: asm(this: *mut Self) -> *mut AssemblerMachineOptimizationReducerBranchEliminationReducer = ValueNumberingReducer::<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer> as Asm<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>: asm(this: *mut Self) -> *mut AssemblerMachineOptimizationReducerMemoryOptimizationReducer = ValueNumberingReducer::<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer> as Asm<AssemblerMachineOptimizationReducerValueNumberingReducer>: asm(this: *mut Self) -> *mut AssemblerMachineOptimizationReducerValueNumberingReducer = ValueNumberingReducer::<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer> as Asm<AssemblerMaglevAssertTypesReducer>: asm(this: *mut Self) -> *mut AssemblerMaglevAssertTypesReducer = ValueNumberingReducer::<AssemblerOpInterfaceMaglevAssertTypesReducer>::asm);
#[cfg(feature = "unittests")]
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as Asm<AssemblerValueNumberingReducer>: asm(this: *mut Self) -> *mut AssemblerValueNumberingReducer = ValueNumberingReducer::<AssemblerOpInterfaceValueNumberingReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer> as Asm<AssemblerWasmInJSInliningReducer>: asm(this: *mut Self) -> *mut AssemblerWasmInJSInliningReducer = ValueNumberingReducer::<AssemblerOpInterfaceWasmInJSInliningReducer>::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer> as Asm<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>: asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer = ValueNumberingReducer::<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>::asm);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as Asm<AssemblerAssertTypesReducer>: asm(this: *mut Self) -> *mut AssemblerAssertTypesReducer = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::asm);

pub trait Asm<T>: Sized {
    unsafe fn asm(this: *mut Self) -> *mut T;
}

impl<Next: Copy, T: Copy, U: Copy> Construct<T, U, (), (), (), (), (), (), (), ()> for ValueNumberingReducer<Next>
where
    Next: Construct<U, (), (), (), (), (), (), (), (), ()>,
    T: PhaseZone + InputGraph,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ValueNumberingReducer::<Next>::construct::<T, U>(this) }
}

pub trait ReducePendingLoopPhi<T>: Sized {
    unsafe fn reduce_pending_loop_phi(this: *mut Self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex;
}

impl<T: Copy, U: Copy, V: Copy> ReduceBranch<OpIndex, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
    Self: Asm<T>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_branch(
        this: *mut Self,
        args: OpIndex,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_branch::<V>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceCall<ConstVector<OpIndex>, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + EffectHandlersForNextCall
        + CurrentCatchBlock
        + NewBlock
        + CurrentBlock
        + AddPredecessor
        + BindReachable
        + Get,
    Self: Asm<T>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_call(
        this: *mut Self,
        args: index::V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_call_2::<V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> ReduceCatchBlockBegin_2<V, W, X, Y>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    Self: Asm<T>,
    V: GetSourcePositionFor,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: PhiOpIndex<W, X, Y>,
{
    #[inline(always)]
    unsafe fn reduce_catch_block_begin(this: *mut Self) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_catch_block_begin::<V, W, X, Y>(this)
    }
}

impl<V: Copy, Args3: Copy, T: Copy, U: Copy, W: Copy> ReduceComparison<index::V<V>, Args3, W>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    OperationT<ComparisonOp>: MakeShadowyOpIndex<ShadowyOpIndex, ComparisonOpKind, Args3, ComparisonOp>,
    W: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_comparison(
        this: *mut Self,
        args: index::V<V>,
        args_2: index::V<V>,
        args_3: ComparisonOpKind,
        args_4: Args3,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_comparison::<
            V,
            Args3,
            W,
        >(this, args, args_2, args_3, args_4)
    }
}

impl<Args1: Copy, T: Copy, U: Copy, V: Copy> ReduceConstant<Args1, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    OperationT<ConstantOp>: Make<ConstantOpKind, Args1, ConstantOp>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_constant(this: *mut Self, args: ConstantOpKind, args_2: Args1) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_constant::<
            Args1,
            V,
        >(this, args, args_2)
    }
}

impl<V: Copy, T: Copy, U: Copy, W: Copy> ReduceFloatBinop<index::V<V>, W>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    W: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_float_binop(
        this: *mut Self,
        args: index::V<V>,
        args_2: index::V<V>,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_float_binop::<
            V,
            W,
        >(this, args, args_2, args_3, args_4)
    }
}

impl<Args0: Copy, Args2: Copy, Args3: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    uniform_reducer_adapter::ReduceGenericBinop<Args0, Args2, Args3, V, W>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph
        + CurrentCatchBlock
        + EffectHandlersForNextCall
        + NewBlock
        + CurrentBlock
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + AddPredecessor
        + BindReachable,
    Self: Asm<T>,
    GraphEmitter<StackBottom<T, U>>: ReduceGenericBinop<Args0, Args2, Args3, V>,
    W: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_generic_binop(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args2,
        args_4: Args3,
        args_5: GenericBinopOpKind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_generic_binop::<Args0, Args2, Args3, V, W>(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    uniform_reducer_adapter::ReduceGenericUnop<Args0, Args1, Args2, V, W>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph
        + CurrentCatchBlock
        + EffectHandlersForNextCall
        + NewBlock
        + CurrentBlock
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + AddPredecessor
        + BindReachable,
    Self: Asm<T>,
    GraphEmitter<StackBottom<T, U>>: ReduceGenericUnop<Args0, Args1, Args2, V>,
    W: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_generic_unop(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: GenericUnopOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_generic_unop::<
            Args0,
            Args1,
            Args2,
            V,
            W,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceGotoWithArgs<V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
    Self: Asm<T>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_goto::<V>(
            this, args, args_2,
        )
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, T: Copy, U: Copy, V: Copy>
    uniform_reducer_adapter::ReduceLoadDictionaryField<Args0, Args1, Args2, Args3, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph
        + CurrentCatchBlock
        + EffectHandlersForNextCall
        + NewBlock
        + CurrentBlock
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + AddPredecessor
        + BindReachable,
    Self: Asm<T>,
    GraphEmitter<StackBottom<T, U>>: ReduceLoadDictionaryField<Args0, Args1, Args2, Args3, V>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_load_dictionary_field(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: LazyDeoptOnThrow,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_load_dictionary_field::<Args0, Args1, Args2, Args3, V>(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl<V: Copy, T: Copy, U: Copy, W: Copy> ReduceOverflowCheckedBinop<index::V<V>, W>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    W: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        args: index::V<V>,
        args_2: index::V<V>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_overflow_checked_binop::<V, W>(this, args, args_2, args_3, args_4)
    }
}

impl<Args0: Copy, T: Copy, U: Copy, V: Copy> ReduceProjection_2<Args0, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    GraphEmitter<StackBottom<T, U>>: ReduceProjection<Args0, V, (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_projection(this: *mut Self, args: Args0, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_projection::<
            Args0,
            V,
        >(this, args, args_2, args_3)
    }
}

impl<Args0: Copy, Args1: Copy, Args3: Copy, Args4: Copy, Args5: Copy, T: Copy, U: Copy, V: Copy>
    uniform_reducer_adapter::ReduceStringLocaleCompareIntl<Args0, Args1, Args3, Args4, Args5, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph
        + CurrentCatchBlock
        + EffectHandlersForNextCall
        + NewBlock
        + CurrentBlock
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + AddPredecessor
        + BindReachable,
    Self: Asm<T>,
    GraphEmitter<StackBottom<T, U>>: ReduceStringLocaleCompareIntl<Args0, Args1, Args3, Args4, Args5, V>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_string_locale_compare_intl(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args1,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_string_locale_compare_intl::<Args0, Args1, Args3, Args4, Args5, V>(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceSwitch<index::V<Word32>, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
    Self: Asm<T>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_switch(
        this: *mut Self,
        args: index::V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_switch::<V>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    uniform_reducer_adapter::ReduceToNumberOrNumeric<Args0, Args1, Args2, V, W>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph
        + CurrentCatchBlock
        + EffectHandlersForNextCall
        + NewBlock
        + CurrentBlock
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + AddPredecessor
        + BindReachable,
    Self: Asm<T>,
    GraphEmitter<StackBottom<T, U>>: ReduceToNumberOrNumeric<Args0, Args1, Args2, V>,
    W: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_to_number_or_numeric(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: ObjectConversion,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_to_number_or_numeric::<Args0, Args1, Args2, V, W>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<V: Copy, T: Copy, U: Copy, W: Copy> ReduceWordBinopWithArgs<index::V<V>, W>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    W: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_word_binop(
        this: *mut Self,
        args: index::V<V>,
        args_2: index::V<V>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_word_binop::<
            V,
            W,
        >(this, args, args_2, args_3, args_4)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceBranch<index::V<Word32>, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
    Self: Asm<T>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_branch(
        this: *mut Self,
        args: index::V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_branch_word32::<V>(this, args, args_2, args_3, args_4)
    }
}

impl<T: Copy, U: Copy> ReduceCall<Vector<OpIndex>, ()>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + EffectHandlersForNextCall
        + CurrentCatchBlock
        + NewBlock
        + CurrentBlock
        + AddPredecessor
        + BindReachable
        + Get,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_call(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_call(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceCheckTurboshaftTypeOf<V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_check_turboshaft_type_of(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_check_turboshaft_type_of::<V>(this, args, args_2, args_3, args_4)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceComparison<OpIndex, RegisterRepresentation, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_comparison(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_comparison_op_index::<V>(this, args, args_2, args_3, args_4)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceFastApiCall<OpIndex, Vector<OpIndex>, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + CurrentCatchBlock
        + EffectHandlersForNextCall
        + NewBlock
        + CurrentBlock
        + AddPredecessor
        + BindReachable,
    Self: Asm<T>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_fast_api_call(
        this: *mut Self,
        args: index::V<LazyFrameState>,
        args_2: OpIndex,
        args_3: index::V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_fast_api_call::<V>(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer> as ReduceFastApiCall<V<Object>, ConstVector<OpIndex>, ()>: reduce_fast_api_call(this: *mut Self, args: V<LazyFrameState>, args_2: V<Object>, args_3: V<Context>, args_4: ConstVector<OpIndex>, args_5: *const FastApiCallParameters, args_6: ConstVector<RegisterRepresentation>) -> OpIndex = ValueNumberingReducer::<AssemblerOpInterfaceSimplifiedOptimizationReducer>::reduce_fast_api_call_object);

impl<T: Copy, U: Copy, V: Copy> ReduceFloatBinop<OpIndex, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_float_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_float_binop_op_index::<V>(this, args, args_2, args_3, args_4)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceOverflowCheckedBinop<OpIndex, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_overflow_checked_binop_op_index::<V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    ReduceSimd128Shift_2<OpIndex, OpIndex, T, U, V, W, X, Y> for ValueNumberingReducer<Next>
where
    T: OutputGraph + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    U: ReduceSimd128Shift<OpIndex, OpIndex, W, X, (), (), (), (), (), Y, Y, ()>,
    V: RemoveLast,
{
    #[inline(always)]
    unsafe fn reduce_simd128_shift(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        ValueNumberingReducer::<Next>::reduce_simd128_shift::<T, U, V, W, X, Y>(this, args, args_2, args_3)
    }
}

rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer> as ReduceSimd128Shift_2<V<Simd128>, V<Word32>, (), (), (), (), (), ()>: reduce_simd128_shift(this: *mut Self, args: V<Simd128>, args_2: V<Word32>, args_3: Simd128ShiftOpKind) -> OpIndex = ValueNumberingReducer::<AssemblerOpInterfaceSimplifiedOptimizationReducer>::reduce_simd128_shift_simd128);

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> ReduceSimd128Splat_2<OpIndex, T, U, V, W, X, Y>
    for ValueNumberingReducer<Next>
where
    T: OutputGraph + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    U: ReduceSimd128Splat<OpIndex, W, X, (), (), (), (), (), Y, Y, ()>,
    V: RemoveLast,
{
    #[inline(always)]
    unsafe fn reduce_simd128_splat(this: *mut Self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        ValueNumberingReducer::<Next>::reduce_simd128_splat::<T, U, V, W, X, Y>(this, args, args_2)
    }
}

rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer> as ReduceSimd128Splat_2<V<Any>, (), (), (), (), (), ()>: reduce_simd128_splat(this: *mut Self, args: V<Any>, args_2: Simd128SplatOpKind) -> OpIndex = ValueNumberingReducer::<AssemblerOpInterfaceSimplifiedOptimizationReducer>::reduce_simd128_splat_any);

impl<Args0: Copy, Args1: Copy, Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    uniform_reducer_adapter::ReduceStringToCaseIntl<Args0, Args1, Args2, V, W>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph
        + CurrentCatchBlock
        + EffectHandlersForNextCall
        + NewBlock
        + CurrentBlock
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + AddPredecessor
        + BindReachable,
    Self: Asm<T>,
    GraphEmitter<StackBottom<T, U>>: ReduceStringToCaseIntl<Args0, Args1, Args2, V>,
    W: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_string_to_case_intl(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_string_to_case_intl::<Args0, Args1, Args2, V, W>(this, args, args_2, args_3, args_4, args_5)
    }
}

rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer> as ReduceSwitch<OpIndex, ()>: reduce_switch(this: *mut Self, args: OpIndex, args_2: Vector<SwitchOpCase>, args_3: *mut Block, args_4: BranchHint) -> OpIndex = ValueNumberingReducer::<AssemblerOpInterfaceSimplifiedOptimizationReducer>::reduce_switch_op_index);

impl<T: Copy, U: Copy, V: Copy> ReduceWordBinopWithArgs<OpIndex, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_word_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_word_binop_op_index::<V>(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as ReduceFrameState_2<ConstVector<OpIndex>>: reduce_frame_state(this: *mut Self, args: ConstVector<OpIndex>, args_2: bool, args_3: *const FrameStateData) -> OpIndex = ValueNumberingReducer::<AssemblerOpInterfaceValueNumberingReducer>::reduce_frame_state_2);
#[cfg(feature = "unittests")]
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as ReduceFrameState_2<Vector<OpIndex>>: reduce_frame_state(this: *mut Self, args: Vector<OpIndex>, args_2: bool, args_3: *const FrameStateData) -> OpIndex = ValueNumberingReducer::<AssemblerOpInterfaceValueNumberingReducer>::reduce_frame_state_3);
#[cfg(feature = "unittests")]
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as ReduceMakeTuple_2<ConstVector<V<Any>>>: reduce_make_tuple(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex = ValueNumberingReducer::<AssemblerOpInterfaceValueNumberingReducer>::reduce_make_tuple_any);
#[cfg(feature = "unittests")]
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as ReduceMakeTuple_2<Vector<OpIndex>>: reduce_make_tuple(this: *mut Self, args: Vector<OpIndex>) -> OpIndex = ValueNumberingReducer::<AssemblerOpInterfaceValueNumberingReducer>::reduce_make_tuple_op_index);
#[cfg(feature = "unittests")]
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as ReduceRttCanon_2<OpIndex>: reduce_rtt_canon(this: *mut Self, args: OpIndex, args_2: ModuleTypeIndex) -> OpIndex = ValueNumberingReducer::<AssemblerOpInterfaceValueNumberingReducer>::reduce_rtt_canon_op_index);
#[cfg(feature = "unittests")]
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as ReduceRttCanon_2<V<FixedArray>>: reduce_rtt_canon(this: *mut Self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex = ValueNumberingReducer::<AssemblerOpInterfaceValueNumberingReducer>::reduce_rtt_canon_fixed_array);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceBranch<V<Word32>, ()>: reduce_branch(this: *mut Self, args: V<Word32>, args_2: *mut Block, args_3: *mut Block, args_4: BranchHint) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_branch);

impl<Args2: Copy> ReduceCall<Args2, ()>
    for ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>
where
    TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>: ReduceOperationWith5ArgsCallTarget<
            Args2,
            ReduceCallContinuation<AssemblerOpInterfaceAssertTypesReducer>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn reduce_call(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Args2,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_call::<Args2>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceCatchBlockBegin_2<(), (), (), ()>: reduce_catch_block_begin(this: *mut Self) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_catch_block_begin);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceCheckTurboshaftTypeOf<()>: reduce_check_turboshaft_type_of(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation, args_3: Type, args_4: bool) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_check_turboshaft_type_of);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceComparison<OpIndex, RegisterRepresentation, ()>: reduce_comparison(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: ComparisonOpKind, args_4: RegisterRepresentation) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_comparison);

impl<Args1: Copy> ReduceConstant<Args1, ()>
    for ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>
where
    ConstantOpStorage: operations::New<Args1>,
{
    #[inline(always)]
    unsafe fn reduce_constant(this: *mut Self, args: ConstantOpKind, args_2: Args1) -> OpIndex {
        ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_constant::<Args1>(
            this, args, args_2,
        )
    }
}

rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceFastApiCall<OpIndex, Vector<OpIndex>, ()>: reduce_fast_api_call(this: *mut Self, args: V<LazyFrameState>, args_2: OpIndex, args_3: V<Context>, args_4: Vector<OpIndex>, args_5: *const FastApiCallParameters, args_6: ConstVector<RegisterRepresentation>) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_fast_api_call);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceFloatBinop<OpIndex, ()>: reduce_float_binop(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: FloatBinopOpKind, args_4: FloatRepresentation) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_float_binop);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as uniform_reducer_adapter::ReduceGenericBinop<OpIndex, OpIndex, OpIndex, (), ()>: reduce_generic_binop(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: GenericBinopOpKind, args_6: LazyDeoptOnThrow) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_generic_binop);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as uniform_reducer_adapter::ReduceGenericUnop<OpIndex, OpIndex, OpIndex, (), ()>: reduce_generic_unop(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: GenericUnopOpKind, args_5: LazyDeoptOnThrow) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_generic_unop);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceGotoWithArgs<()>: reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_goto);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as uniform_reducer_adapter::ReduceLoadDictionaryField<OpIndex, OpIndex, OpIndex, OpIndex, ()>: reduce_load_dictionary_field(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: usize, args_6: NameRef, args_7: FeedbackSource, args_8: bool, args_9: LazyDeoptOnThrow) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_load_dictionary_field);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceOverflowCheckedBinop<OpIndex, ()>: reduce_overflow_checked_binop(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OverflowCheckedBinopOpKind, args_4: WordRepresentation) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_overflow_checked_binop);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceProjection_2<V<Any>, ()>: reduce_projection(this: *mut Self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_projection);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as uniform_reducer_adapter::ReduceStringLocaleCompareIntl<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, ()>: reduce_string_locale_compare_intl(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: OpIndex, args_6: OpIndex, args_7: LazyDeoptOnThrow) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_string_locale_compare_intl);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as uniform_reducer_adapter::ReduceStringToCaseIntl<OpIndex, OpIndex, OpIndex, (), ()>: reduce_string_to_case_intl(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: StringToCaseIntlOpKind, args_5: LazyDeoptOnThrow) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_string_to_case_intl);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceSwitch<V<Word32>, ()>: reduce_switch(this: *mut Self, args: V<Word32>, args_2: Vector<SwitchOpCase>, args_3: *mut Block, args_4: BranchHint) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_switch);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as uniform_reducer_adapter::ReduceToNumberOrNumeric<OpIndex, OpIndex, OpIndex, (), ()>: reduce_to_number_or_numeric(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: ObjectConversion, args_5: LazyDeoptOnThrow) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_to_number_or_numeric);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceWordBinopWithArgs<OpIndex, ()>: reduce_word_binop(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::reduce_word_binop);

pub trait Effects: Sized {
    unsafe fn effects(this: *const Self) -> OpEffects;
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> Bind<(), (), (), (), (), (), (), (), (), (), ()>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, block: *mut Block) {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::bind(this, block)
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as Bind<(), (), (), (), (), (), (), (), (), (), ()>: bind(this: *mut Self, block: *mut Block) = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::bind);

impl<Next: Copy> memory::New for ValueNumberingReducerEntry<Next> {
    #[inline(always)]
    unsafe fn new() -> Self { ValueNumberingReducerEntry::<Next>::new() }
}

pub trait RemoveLast: Sized {
    unsafe fn remove_last(this: *mut Self, index_of_last_operation: OpIndex);
}

pub trait Find<Op, Next, T>: Sized {
    unsafe fn find(this: *mut Self, op: *const Op, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<Next>;
}

pub trait FindStructAtomicRmwOp<Op, Next, T>: Sized {
    unsafe fn find(this: *mut Self, op: *const Op, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<Next>;
}

pub trait ComputeHash<Op, const SAME_BLOCK_ONLY: bool, T>: Sized {
    unsafe fn compute_hash(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize;
}

pub trait ComputeHashTrapIfOp<Op>: Sized {
    unsafe fn compute_hash(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize;
}

impl<Next: Copy, T: Copy> Find<AllocateOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const AllocateOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_allocate_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ArgumentsLengthOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ArgumentsLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_arguments_length_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<AssumeMapOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const AssumeMapOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_assume_map_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<BigIntBinopOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const BigIntBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_bigint_binop_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<BigIntComparisonOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const BigIntComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_bigint_comparison_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<BigIntUnaryOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const BigIntUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_bigint_unary_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ChangeOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ChangeOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_change_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ChangeOrDeoptOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ChangeOrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_change_or_deopt_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<CheckHomomorphicOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const CheckHomomorphicOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_check_homomorphic_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<CheckMaglevTypeOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const CheckMaglevTypeOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_check_maglev_type_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<CheckMapsOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const CheckMapsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_check_maps_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ComparisonOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_comparison_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ConstantOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_constant_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ConvertJSPrimitiveToUntaggedOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_convert_js_primitive_to_untagged_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ConvertJSPrimitiveToUntaggedOrDeoptOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_convert_js_primitive_to_untagged_or_deopt_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ConvertUntaggedToJSPrimitiveOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ConvertUntaggedToJSPrimitiveOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_convert_untagged_to_js_primitive_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ConvertWordToSmiOrDeoptOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ConvertWordToSmiOrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_convert_word_to_smi_or_deopt_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<DebugBreakOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const DebugBreakOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_debug_break_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<EnsureWritableFastElementsOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const EnsureWritableFastElementsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_ensure_writable_fast_elements_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<FindOrderedHashEntryOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const FindOrderedHashEntryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_find_ordered_hash_entry_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Float64SameValueOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Float64SameValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_float64_same_value_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<FloatBinopOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const FloatBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_float_binop_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<FloatIsOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const FloatIsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_float_is_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<FloatUnaryOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const FloatUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_float_unary_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<FrameStateOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const FrameStateOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_frame_state_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<GetContinuationPreservedEmbedderDataOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const GetContinuationPreservedEmbedderDataOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_get_continuation_preserved_embedder_data_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<JSStackCheckOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const JSStackCheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_js_stack_check_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<LoadDataViewElementOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const LoadDataViewElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_load_data_view_element_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<LoadExternalPointerOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const LoadExternalPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_load_external_pointer_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<LoadFieldByIndexOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const LoadFieldByIndexOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_load_field_by_index_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<LoadMessageOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const LoadMessageOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_load_message_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<LoadRootRegisterOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const LoadRootRegisterOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_load_root_register_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<LoadTypedElementOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const LoadTypedElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_load_typed_element_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<MajorGCForCompilerTestingOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const MajorGCForCompilerTestingOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_major_gc_for_compiler_testing_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<MakeTupleOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const MakeTupleOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_make_tuple_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<MaybeGrowFastElementsOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const MaybeGrowFastElementsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_maybe_grow_fast_elements_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<NewArgumentsElementsOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const NewArgumentsElementsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_new_arguments_elements_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<NewArrayOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const NewArrayOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_new_array_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<NewConsStringOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const NewConsStringOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_new_cons_string_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ObjectIsOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ObjectIsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_object_is_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<OsrValueOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const OsrValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_osr_value_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<OverflowCheckedBinopOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const OverflowCheckedBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_overflow_checked_binop_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ParameterOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ParameterOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_parameter_op::<T>(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<PhiOp, T, U> for ValueNumberingReducer<T>
where
    U: CurrentBlock + OutputGraph,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const PhiOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<
            PhiOp,
            true,
            U,
            U,
            { OperationT::<PhiOp>::OPCODE as u8 },
            TupleRegisterRepresentation,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<CompareMapsOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const CompareMapsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<
            CompareMapsOp,
            false,
            (),
            U,
            { OperationT::<CompareMapsOp>::OPCODE as u8 },
            TupleMapRef,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<DebugPrintOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const DebugPrintOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<
            DebugPrintOp,
            false,
            (),
            U,
            { OperationT::<DebugPrintOp>::OPCODE as u8 },
            TupleRegisterRepresentation,
        >(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ProcessWasmArgumentOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ProcessWasmArgumentOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_process_wasm_argument_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ProjectionOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ProjectionOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_projection_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<RetainOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const RetainOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_retain_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<RttCanonOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const RttCanonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_rtt_canon_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<RuntimeAbortOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const RuntimeAbortOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_runtime_abort_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<SelectOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const SelectOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_select_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<SetContinuationPreservedEmbedderDataOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const SetContinuationPreservedEmbedderDataOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_set_continuation_preserved_embedder_data_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ShiftOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const ShiftOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_shift_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StaticAssertOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StaticAssertOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_static_assert_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StoreDataViewElementOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StoreDataViewElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_store_data_view_element_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StoreMessageOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StoreMessageOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_store_message_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<StoreOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const StoreOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_store_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StoreTypedElementOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StoreTypedElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_store_typed_element_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StringAtOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StringAtOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_string_at_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StringComparisonOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StringComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_string_comparison_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StringConcatOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StringConcatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_string_concat_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StringIndexOfOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StringIndexOfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_string_index_of_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StringLengthOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StringLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_string_length_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StringOrOddballStrictEqualOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StringOrOddballStrictEqualOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_string_or_oddball_strict_equal_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StringSliceOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StringSliceOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_string_slice_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StringSubstringOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StringSubstringOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_string_substring_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<TaggedBitcastOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const TaggedBitcastOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_tagged_bitcast_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<TransitionAndStoreArrayElementOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const TransitionAndStoreArrayElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_transition_and_store_array_element_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<TransitionElementsKindOrCheckMapOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const TransitionElementsKindOrCheckMapOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_transition_elements_kind_or_check_map_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<TruncateJSPrimitiveToUntaggedOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToUntaggedOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_truncate_js_primitive_to_untagged_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<TruncateJSPrimitiveToWord32OrDeoptOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToWord32OrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_truncate_js_primitive_to_word32_or_deopt_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<WeakCollectionGetOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WeakCollectionGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_weak_collection_get_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<WordBinopDeoptOnOverflowOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WordBinopDeoptOnOverflowOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_word_binop_deopt_on_overflow_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<WordBinopOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WordBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_word_binop_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<WordUnaryOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WordUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_word_unary_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<AbortCSADcheckOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const AbortCSADcheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_abort_csa_dcheck_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<AtomicRMWOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const AtomicRMWOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_atomic_rmw_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<AtomicWord32PairOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const AtomicWord32PairOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_atomic_word32_pair_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<BitcastWord32PairToFloat64Op, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const BitcastWord32PairToFloat64Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_bitcast_word32_pair_to_float64_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<CheckEqualsInternalizedStringOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const CheckEqualsInternalizedStringOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_check_equals_internalized_string_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<CheckTurboshaftTypeOfOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const CheckTurboshaftTypeOfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_check_turboshaft_type_of_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<CheckedClosureOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const CheckedClosureOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_checked_closure_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ConvertJSPrimitiveToObjectOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToObjectOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_convert_js_primitive_to_object_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ConvertOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ConvertOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_convert_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<DoubleArrayMinMaxOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const DoubleArrayMinMaxOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_double_array_min_max_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<FrameConstantOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const FrameConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_frame_constant_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<LoadStackArgumentOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const LoadStackArgumentOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_load_stack_argument_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<LoadStackPointerOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const LoadStackPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_load_stack_pointer_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<LoadTrustedPointerOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const LoadTrustedPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_load_trusted_pointer_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<MemoryBarrierOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const MemoryBarrierOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_memory_barrier_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ObjectIsNumericValueOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ObjectIsNumericValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_object_is_numeric_value_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<OverflowCheckedUnaryOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const OverflowCheckedUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_overflow_checked_unary_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<PrepareForLoopOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const PrepareForLoopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_prepare_for_loop_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<SameValueOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const SameValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_same_value_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<SetStackPointerOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const SetStackPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_set_stack_pointer_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd128BinopOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_binop_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd128ExtractLaneOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128ExtractLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_extract_lane_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd128ReplaceLaneOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128ReplaceLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_replace_lane_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd128ShiftOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128ShiftOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_shift_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd128SplatOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128SplatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_splat_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd128TernaryOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128TernaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_ternary_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd128TestOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128TestOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_test_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd128UnaryOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128UnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_unary_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StackPointerGreaterThanOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StackPointerGreaterThanOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_stack_pointer_greater_than_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StackSlotOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StackSlotOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_stack_slot_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StringFromCodePointAtOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StringFromCodePointAtOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_string_from_code_point_at_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<TransitionElementsKindOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const TransitionElementsKindOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_transition_elements_kind_op::<T>(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<TrapIfOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const TrapIfOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<TrapIfOp, U, { OperationT::<TrapIfOp>::OPCODE as u8 }, TupleBoolTrapId>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<AssertNotNullOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const AssertNotNullOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<
            AssertNotNullOp,
            U,
            { OperationT::<AssertNotNullOp>::OPCODE as u8 },
            TupleValueTypeTrapId,
        >(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<TryChangeOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const TryChangeOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_try_change_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<TypedArrayLengthOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const TypedArrayLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_typed_array_length_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Word32PairBinopOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Word32PairBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_word32_pair_binop_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<AnyConvertExternOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const AnyConvertExternOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_any_convert_extern_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<ArrayAtomicRMWOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ArrayAtomicRMWOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_array_atomic_rmw_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<ArrayGetOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ArrayGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_array_get_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<ArrayLengthOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ArrayLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_array_length_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<ArraySetOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ArraySetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_array_set_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<DeadOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const DeadOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_dead_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<ExternConvertAnyOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ExternConvertAnyOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_extern_convert_any_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<GlobalGetOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const GlobalGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_global_get_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<GlobalSetOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const GlobalSetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_global_set_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<IsNullOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const IsNullOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_is_null_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<IsRootConstantOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const IsRootConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_is_root_constant_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<MemoryCopyOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const MemoryCopyOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_memory_copy_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<MemoryFillOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const MemoryFillOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_memory_fill_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<NullOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const NullOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_null_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<PauseOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const PauseOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_pause_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<RootConstantOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const RootConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_root_constant_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd128ConstantOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_constant_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<Simd128LaneMemoryOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128LaneMemoryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_lane_memory_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<Simd128LoadPairDeinterleaveOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128LoadPairDeinterleaveOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_load_pair_deinterleave_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<Simd128LoadTransformOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128LoadTransformOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_load_transform_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd128MoveLaneOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128MoveLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_move_lane_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd128ReduceOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128ReduceOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_reduce_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd128ShuffleOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128ShuffleOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd128_shuffle_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd256BinopOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd256_binop_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd256ConstantOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd256_constant_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd256Extract128LaneOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256Extract128LaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd256_extract128_lane_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<Simd256LoadTransformOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256LoadTransformOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd256_load_transform_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd256ShiftOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256ShiftOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd256_shift_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd256ShufdOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256ShufdOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd256_shufd_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd256ShufpsOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256ShufpsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd256_shufps_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd256SplatOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256SplatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd256_splat_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd256TernaryOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256TernaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd256_ternary_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd256UnaryOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256UnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd256_unary_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Simd256UnpackOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256UnpackOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd256_unpack_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<SimdPack128To256Op, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const SimdPack128To256Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_simd_pack128_to256_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<StringAsWtf16Op, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StringAsWtf16Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_string_as_wtf16_op::<T>(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> FindStructAtomicRmwOp<StructAtomicRMWOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StructAtomicRMWOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_3::<
            StructAtomicRMWOp,
            AtomicRMWOpBinOp,
            *const StructType,
            ModuleTypeIndex,
            i32,
            AtomicMemoryOrder,
            U,
            { OperationT::<StructAtomicRMWOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> FindStructAtomicRmwOp<StructGetOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StructGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_3::<
            StructGetOp,
            *const StructType,
            ModuleTypeIndex,
            i32,
            bool,
            optional<u8>,
            U,
            { OperationT::<StructGetOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<StructSetOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StructSetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_struct_set_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<WasmAllocateArrayOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WasmAllocateArrayOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_wasm_allocate_array_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<WasmAllocateStructOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WasmAllocateStructOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_wasm_allocate_struct_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<WasmFXArgBufferOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WasmFXArgBufferOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_wasm_fx_arg_buffer_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<WasmIncCoverageCounterOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WasmIncCoverageCounterOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_wasm_inc_coverage_counter_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<WasmRefFuncOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WasmRefFuncOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_wasm_ref_func_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindStructAtomicRmwOp<WasmStackCheckOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WasmStackCheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_wasm_stack_check_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<WasmTypeAnnotationOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WasmTypeAnnotationOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_wasm_type_annotation_op::<T>(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<WasmTypeCastOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WasmTypeCastOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_4::<WasmTypeCastOp, U, { OperationT::<WasmTypeCastOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<WasmTypeCheckOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WasmTypeCheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_4::<WasmTypeCheckOp, U, { OperationT::<WasmTypeCheckOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<Next: Copy, T: Copy> Find<Word64Add3Op, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Word64Add3Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_word64_add3_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Word64AddSub128BinopOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Word64AddSub128BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_word64_add_sub128_binop_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<Word64MulWideOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Word64MulWideOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_word64_mul_wide_op::<T>(this, op, hash_ret)
    }
}

impl<T: Copy> ComputeHash<JSStackCheckOp, false, ()> for ValueNumberingReducer<T> {
    #[inline(always)]
    unsafe fn compute_hash(this: *mut Self, op: *const JSStackCheckOp, needs_epoch_check: bool) -> usize {
        ValueNumberingReducer::<T>::compute_hash_6::<JSStackCheckOp, TupleJSStackCheckOpKind, JSStackCheckOpKind>(
            this,
            op,
            needs_epoch_check,
        )
    }
}

impl<T: Copy> ComputeHash<DebugPrintOp, false, ()> for ValueNumberingReducer<T> {
    #[inline(always)]
    unsafe fn compute_hash(this: *mut Self, op: *const DebugPrintOp, needs_epoch_check: bool) -> usize {
        ValueNumberingReducer::<T>::compute_hash_6::<DebugPrintOp, TupleRegisterRepresentation, RegisterRepresentation>(
            this,
            op,
            needs_epoch_check,
        )
    }
}

impl<Next: Copy, T: Copy> ComputeHash<PhiOp, true, T> for ValueNumberingReducer<Next>
where
    T: CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn compute_hash(this: *mut Self, op: *const PhiOp, needs_epoch_check: bool) -> usize {
        ValueNumberingReducer::<Next>::compute_hash_phi_op::<T>(this, op, needs_epoch_check)
    }
}

impl<Next: Copy> ComputeHash<CompareMapsOp, false, ()> for ValueNumberingReducer<Next> {
    #[inline(always)]
    unsafe fn compute_hash(this: *mut Self, op: *const CompareMapsOp, needs_epoch_check: bool) -> usize {
        ValueNumberingReducer::<Next>::compute_hash_compare_maps_op(this, op, needs_epoch_check)
    }
}

impl<Next: Copy> ComputeHashTrapIfOp<TrapIfOp> for ValueNumberingReducer<Next> {
    #[inline(always)]
    unsafe fn compute_hash(this: *mut Self, op: *const TrapIfOp, needs_epoch_check: bool) -> usize {
        ValueNumberingReducer::<Next>::compute_hash_trap_if_op(this, op, needs_epoch_check)
    }
}

impl<Next: Copy> ComputeHashTrapIfOp<AssertNotNullOp> for ValueNumberingReducer<Next> {
    #[inline(always)]
    unsafe fn compute_hash(this: *mut Self, op: *const AssertNotNullOp, needs_epoch_check: bool) -> usize {
        ValueNumberingReducer::<Next>::compute_hash_assert_not_null_op(this, op, needs_epoch_check)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/value_numbering_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
