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
use crate::lib::tuple::{TupleArray, TupleHandle, tuple, tuple_1, tuple_1_3, tuple_1_5, tuple_4, tuple_6};
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::hashing::{Call, hash};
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
use crate::src::compiler::turboshaft::{index, operations, uniform_reducer_adapter};
use crate::src::compiler::turboshaft::assembler::{
    AddPredecessor, AddShadowyOpIndex, AssemblerAssertTypesReducer, AssemblerBlockInstrumentationReducer,
    AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerIfElseCascadeToSwitchReducer,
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
    GraphEmitter, InputGraph, NewBlock, OutputGraph, Phi, ReduceAtomicRmw, ReduceBigintComparison,
    ReduceCatchBlockBegin_2, ReduceCheckMaps, ReduceConvertJsPrimitiveToUntagged, ReduceFindOrderedHashEntry,
    ReduceGenericBinop, ReduceGenericUnop, ReduceLoadDictionaryField, ReduceNewArgumentsElements, ReduceNewArray,
    ReduceNewConsString, ReducePhi, ReduceStringAt, ReduceStringComparison, ReduceStringConcat, ReduceStringIndexOf,
    ReduceStringLocaleCompareIntl, ReduceStringSubstring, ReduceStringToCaseIntl, ReduceToNumberOrNumeric,
    ReduceWith5Args, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy, PhaseZone};
use crate::src::compiler::turboshaft::copying_phase::{
    ReduceGetContinuationPreservedEmbedderData, ReduceMajorGcForCompilerTesting, ReduceStructAtomicRmw,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::{DuplicationOptimizationReducer, Get, New};
use crate::src::compiler::turboshaft::fast_hash::{
    FastHashTuple, Impl, ImplStructType, fast_hash_combine_with_value_i32_i32_usize, fast_hash_combine_with_value_usize,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, RandomAccessStackDominatorNode};
use crate::src::compiler::turboshaft::index::{
    Any, BlockIndex, CallTarget, FastHashBlockIndex, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV,
    ShadowyOpIndex, Simd128, V, Word32,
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
    HasEffects, HashingStrategy, InputCount, InputCount_2, InputCount_3, InputCount_4, IsNullOp, IsRootConstantOp,
    JSStackCheckOp, JSStackCheckOpKind, LaneKind, LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp,
    LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOpKind, LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp,
    LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp,
    MemoryBarrierOp, MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp, NewArrayOp, NewArrayOpKind, NewConsStringOp,
    NullOp, NumericKind, OPERATION_T_OPCODE, ObjectIsNumericValueOp, ObjectIsOp, ObjectIsOpInputAssumptions,
    ObjectIsOpKind, OpEffects, Opcode_10, Opcode_11, Opcode_12, Opcode_14, Opcode_2, Opcode_3, Opcode_4, Opcode_5,
    Opcode_7, Opcode_8, Opcode_9, Operation, OperationT, Options, OptionsTupleEqualsChangeOpKind,
    OptionsTupleEqualsChangeOrDeoptOpKind, OptionsTupleEqualsComparisonOpKind, OptionsTupleEqualsStructType,
    OptionsTupleEqualsStructType_2, Options_2, Options_3, Options_4, Options_6, Options_7, OsrValueOp,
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
    ReduceArrayGet, ReduceArrayLength, ReduceArraySet, ReduceAssertNotNull, ReduceAssumeMap, ReduceAtomicWord32Pair,
    ReduceBigintBinop, ReduceBigintUnary, ReduceBitcastWord32PairToFloat64, ReduceBranch, ReduceCall,
    ReduceCallContinuation, ReduceChange, ReduceChangeOrDeopt, ReduceCheckEqualsInternalizedString,
    ReduceCheckHomomorphic, ReduceCheckMaglevType, ReduceCheckTurboshaftTypeOf, ReduceCheckedClosure, ReduceComment,
    ReduceCompareMaps, ReduceComparison, ReduceConstant, ReduceConvert, ReduceConvertJsPrimitiveToObject,
    ReduceConvertJsPrimitiveToUntaggedOrDeopt, ReduceConvertUntaggedToJsPrimitive, ReduceConvertWordToSmiOrDeopt,
    ReduceDead, ReduceDebugBreak, ReduceDebugPrint, ReduceDeoptimize, ReduceDeoptimizeIf, ReduceDoubleArrayMinMax,
    ReduceEnsureWritableFastElements, ReduceExternConvertAny, ReduceFastApiCall, ReduceFloat64SameValue,
    ReduceFloatBinop, ReduceFloatIs, ReduceFloatUnary, ReduceFrameConstant, ReduceFrameState, ReduceGlobalGet,
    ReduceGlobalSet, ReduceGotoWithArgs_2, ReduceIsNull, ReduceIsRootConstant, ReduceJsStackCheckWithArgs, ReduceLoad,
    ReduceLoadDataViewElement, ReduceLoadExternalPointer, ReduceLoadFieldByIndex, ReduceLoadMessage,
    ReduceLoadRootRegister, ReduceLoadStackArgument, ReduceLoadStackPointer, ReduceLoadTrustedPointer,
    ReduceLoadTypedElement, ReduceMakeTuple, ReduceMaybeGrowFastElements, ReduceMemoryBarrier, ReduceMemoryCopy,
    ReduceMemoryFill, ReduceNull, ReduceObjectIs, ReduceObjectIsNumericValue, ReduceOsrValue,
    ReduceOverflowCheckedBinop, ReduceOverflowCheckedUnary, ReduceParameter, ReducePause, ReducePrepareForLoop,
    ReduceProcessWasmArgument, ReduceProjection, ReduceProjection_2, ReduceRetain, ReduceReturn, ReduceRootConstant,
    ReduceRttCanon, ReduceRuntimeAbort, ReduceSameValue, ReduceSelect, ReduceSetContinuationPreservedEmbedderData,
    ReduceSetStackPointer, ReduceShift, ReduceSimd128BinopWithArgs, ReduceSimd128Constant, ReduceSimd128ExtractLane,
    ReduceSimd128LaneMemory, ReduceSimd128LoadPairDeinterleave, ReduceSimd128LoadTransform, ReduceSimd128MoveLane,
    ReduceSimd128Reduce, ReduceSimd128ReplaceLane, ReduceSimd128Shift, ReduceSimd128Shift_2, ReduceSimd128Shuffle,
    ReduceSimd128Splat, ReduceSimd128Splat_2, ReduceSimd128Ternary, ReduceSimd128Test, ReduceSimd128Unary,
    ReduceSimd256Binop, ReduceSimd256Constant, ReduceSimd256Extract128Lane, ReduceSimd256LoadTransform,
    ReduceSimd256Shift, ReduceSimd256Shufd, ReduceSimd256Shufps, ReduceSimd256Splat, ReduceSimd256Ternary,
    ReduceSimd256Unary, ReduceSimd256Unpack, ReduceSimdPack128To256, ReduceStackPointerGreaterThan, ReduceStackSlot,
    ReduceStaticAssert, ReduceStore, ReduceStoreDataViewElement, ReduceStoreMessage, ReduceStoreTypedElement,
    ReduceStringAsWtf16, ReduceStringFromCodePointAt, ReduceStringLength, ReduceStringOrOddballStrictEqual,
    ReduceStringPrepareForGetCodeUnit, ReduceStringSlice, ReduceStructGet, ReduceStructSet, ReduceSwitch,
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
    TupleAllocationType, TupleAtomicWord32PairOpKind, TupleBoolTrapId, TupleCheckForNull, TupleComparisonOpKind,
    TupleConvertOpKind, TupleCreateArgumentsType, TupleElementsTransition, TupleFeedbackSource, TupleFloatBinopOpKind,
    TupleFloatUnaryOpKind, TupleJSPrimitiveKind, TupleJSStackCheckOpKind, TupleLoadOpKind, TupleMapRef,
    TupleNewArrayOpKind, TupleNumericKind, TupleObjectIsOpKind, TupleOverflowCheckedBinopOpKind,
    TupleOverflowCheckedUnaryOpKind, TupleRegisterRepresentation, TupleSharedFlag, TupleShiftOpKind,
    TupleSimd128ExtractLaneOpKind, TupleSimd128ReplaceLaneOpKind, TupleStructType, TupleU16RegisterRepresentation,
    TupleUntaggedKind, TupleUntaggedKind_2, TupleValueTypeTrapId, TupleWasmTypeCheckConfig, TupleWordBinopOpKind,
    TupleWordUnaryOpKind,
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
use std::ptr;
use std::marker::PhantomData;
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
        let mut this = Self { scopes: ptr::null_mut() };
        this.scopes = ValueNumberingReducer::gvn_disabled_scope(
            reducer as *mut ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        );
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
        (*this).dominator_path = ZoneVector::new(<T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)));
        (*this).table = Zone::new_vector::<ValueNumberingReducerEntry<Next>>(
            <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)),
            bit_ceil(
                ((Graph::op_id_capacity(<T as InputGraph>::input_graph(<Self as Asm<T>>::asm(this))) / 2) as usize)
                    .max(128),
            ),
        );
        (*this).mask = (*this).table.size().wrapping_sub(1);
        (*this).entry_count = 0;
        (*this).depths_heads = ZoneVector::new(<T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)));
        (*this).disabled_scope = ScopeCounter::new();
        (*this).current_epoch = 0;
        (*this).current_block = ptr::null_mut();
        (*this).block_end_epochs =
            GrowingBlockSidetable::new(<T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)));
    }

    #[inline]
    pub unsafe fn reduce_allocate<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceAllocate<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceAllocate<Args0, V, (), (), (), X, (), (), ()>>::reduce_allocate(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<AllocateOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<AllocateOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_arguments_length<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: ArgumentsLengthOpKind,
        args_2: i32,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceArgumentsLength<V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceArgumentsLength<V, (), (), X, (), (), (), ()>>::reduce_arguments_length(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<ArgumentsLengthOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ArgumentsLengthOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_assume_map<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceAssumeMap<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceAssumeMap<Args0, V, (), (), X, (), (), (), ()>>::reduce_assume_map(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<AssumeMapOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<AssumeMapOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_bigint_binop<Args0: Copy, Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args2,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceBigintBinop<Args0, Args2, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceBigintBinop<Args0, Args2, V, W, (), (), (), (), (), (), ()>>::reduce_bigint_binop(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<BigIntBinopOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_bigint_comparison<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceBigintComparison<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceBigintComparison<Args0, V, (), (), (), X, (), (), ()>>::reduce_bigint_comparison(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<BigIntComparisonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<BigIntComparisonOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_bigint_unary<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: BigIntUnaryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceBigintUnary<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceBigintUnary<Args0, V, (), (), X, (), (), (), ()>>::reduce_bigint_unary(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<BigIntUnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<BigIntUnaryOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_change<Args0: Copy, Args3: Copy, Args4: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceChange<Args0, Args3, Args4, W, (), (), X, (), (), (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceChange<Args0, Args3, Args4, W, (), (), X, (), (), (), (), ()>>::reduce_change(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ChangeOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceChangeOrDeopt<Args0, Args1, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceChangeOrDeopt<Args0, Args1, V, (), (), X, (), (), (), ()>>::reduce_change_or_deopt(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ChangeOrDeoptOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_check_homomorphic<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceCheckHomomorphic<Args0, Args1, V, (), X, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceCheckHomomorphic<Args0, Args1, V, (), X, (), (), (), (), ()>>::reduce_check_homomorphic(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<CheckHomomorphicOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_check_maglev_type<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: NodeType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceCheckMaglevType<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceCheckMaglevType<Args0, V, (), (), X, (), (), (), ()>>::reduce_check_maglev_type(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<CheckMaglevTypeOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<CheckMaglevTypeOp, T, W>(this, result)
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
        U: ReduceCheckMaps<Args0, Args1, Args2, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceCheckMaps<Args0, Args1, Args2, V, W, (), (), (), (), (), (), ()>>::reduce_check_maps(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<CheckMapsOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceConvertJsPrimitiveToUntagged<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceConvertJsPrimitiveToUntagged<Args0, V, (), (), (), X, (), (), ()>>::reduce_convert_js_primitive_to_untagged(this as *mut U, args, args_2, args_3);
        Self::update_epoch::<ConvertJSPrimitiveToUntaggedOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ConvertJSPrimitiveToUntaggedOp, T, W>(this, result)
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
        U: ReduceConvertJsPrimitiveToUntaggedOrDeopt<Args0, Args1, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceConvertJsPrimitiveToUntaggedOrDeopt<Args0, Args1, V, W, (), (), (), (), (), (), ()>>::reduce_convert_js_primitive_to_untagged_or_deopt(this as *mut U, args, args_2, args_3, args_4, args_5, args_6);
        Self::update_epoch::<ConvertJSPrimitiveToUntaggedOrDeoptOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ConvertJSPrimitiveToUntaggedOrDeoptOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert_untagged_to_js_primitive<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceConvertUntaggedToJsPrimitive<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceConvertUntaggedToJsPrimitive<Args0, V, (), (), X, (), (), (), ()>>::reduce_convert_untagged_to_js_primitive(this as *mut U, args, args_2, args_3, args_4, args_5);
        Self::update_epoch::<ConvertUntaggedToJSPrimitiveOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ConvertUntaggedToJSPrimitiveOp, T, W>(this, result)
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
        U: ReduceConvertWordToSmiOrDeopt<Args0, Args1, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceConvertWordToSmiOrDeopt<Args0, Args1, V, (), (), X, (), (), (), ()>>::reduce_convert_word_to_smi_or_deopt(this as *mut U, args, args_2, args_3, args_4, args_5);
        Self::update_epoch::<ConvertWordToSmiOrDeoptOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ConvertWordToSmiOrDeoptOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_debug_break<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceDebugBreak<V, (), X, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceDebugBreak<V, (), X, (), (), (), (), ()>>::reduce_debug_break(this as *mut U);
        Self::update_epoch::<DebugBreakOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<DebugBreakOp, T, { OperationT::<DebugBreakOp>::OPCODE as u8 }, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_deoptimize<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReduceDeoptimize<Args0, V, (), (), W, (), (), ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceDeoptimize<Args0, V, (), (), W, (), (), ()>>::reduce_deoptimize(this as *mut U, args, args_2);
        Self::update_epoch::<DeoptimizeOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceDeoptimizeIf<Args0, Args1, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceDeoptimizeIf<Args0, Args1, V, W, (), (), (), (), (), (), ()>>::reduce_deoptimize_if(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_deoptimize_if_op::<T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_ensure_writable_fast_elements<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceEnsureWritableFastElements<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceEnsureWritableFastElements<Args0, V, (), (), X, (), (), (), ()>>::reduce_ensure_writable_fast_elements(this as *mut U, args, args_2);
        Self::update_epoch::<EnsureWritableFastElementsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            EnsureWritableFastElementsOp,
            T,
            { OperationT::<EnsureWritableFastElementsOp>::OPCODE as u8 },
            W,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_find_ordered_hash_entry<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceFindOrderedHashEntry<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceFindOrderedHashEntry<Args0, V, (), (), (), X, (), (), ()>>::reduce_find_ordered_hash_entry(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch_2::<FindOrderedHashEntryOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<FindOrderedHashEntryOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_float64_same_value<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceFloat64SameValue<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceFloat64SameValue<Args0, V, (), (), X, (), (), (), ()>>::reduce_float64_same_value(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Float64SameValueOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<Float64SameValueOp, T, { OperationT::<Float64SameValueOp>::OPCODE as u8 }, W>(
            this, result,
        )
    }

    #[inline]
    pub unsafe fn reduce_float_is<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceFloatIs<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceFloatIs<Args0, V, (), (), (), X, (), (), ()>>::reduce_float_is(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<FloatIsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<FloatIsOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_float_unary<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceFloatUnary<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceFloatUnary<Args0, V, (), (), (), X, (), (), ()>>::reduce_float_unary(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<FloatUnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<FloatUnaryOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_frame_state<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceFrameState<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceFrameState<Args0, V, (), (), (), X, (), (), ()>>::reduce_frame_state(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<FrameStateOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_frame_state_op::<T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_get_continuation_preserved_embedder_data<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceGetContinuationPreservedEmbedderData<OpIndex, V, (), X, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceGetContinuationPreservedEmbedderData<OpIndex, V, (), X, (), (), (), (), ()>>::reduce_get_continuation_preserved_embedder_data(this as *mut U);
        Self::update_epoch::<GetContinuationPreservedEmbedderDataOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<
            GetContinuationPreservedEmbedderDataOp,
            T,
            { OperationT::<GetContinuationPreservedEmbedderDataOp>::OPCODE as u8 },
            W,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_js_stack_check<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceJsStackCheckWithArgs<Args0, Args1, W, (), (), (), X, (), (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceJsStackCheckWithArgs<Args0, Args1, W, (), (), (), X, (), (), (), ()>>::reduce_js_stack_check(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch_2::<JSStackCheckOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<JSStackCheckOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceLoad<V, (), X, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceLoad<V, (), X, (), (), (), (), ()>>::reduce_load(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_load_op::<T, W>(this, result)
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
        U: ReduceLoadDataViewElement<Args0, Args1, Args3, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceLoadDataViewElement<Args0, Args1, Args3, V, (), (), X, (), (), (), ()>>::reduce_load_data_view_element(this as *mut U, args, args_2, args_3, args_4, args_5);
        Self::update_epoch::<LoadDataViewElementOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<LoadDataViewElementOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadExternalPointer<Args0, Args1, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadExternalPointer<Args0, Args1, V, (), (), X, (), (), (), ()>>::reduce_load_external_pointer(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<LoadExternalPointerOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<LoadExternalPointerOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_field_by_index<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadFieldByIndex<Args0, Args1, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadFieldByIndex<Args0, Args1, V, (), (), X, (), (), (), ()>>::reduce_load_field_by_index(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<LoadFieldByIndexOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<LoadFieldByIndexOp, T, { OperationT::<LoadFieldByIndexOp>::OPCODE as u8 }, W>(
            this, result,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_message<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadMessage<Args0, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceLoadMessage<Args0, V, W, (), (), (), (), (), (), ()>>::reduce_load_message(
            this as *mut U,
            args,
        );
        Self::update_epoch::<LoadMessageOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<LoadMessageOp, T, { OperationT::<LoadMessageOp>::OPCODE as u8 }, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_root_register<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadRootRegister<V, (), X, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadRootRegister<V, (), X, (), (), (), (), ()>>::reduce_load_root_register(this as *mut U);
        Self::update_epoch::<LoadRootRegisterOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<LoadRootRegisterOp, T, { OperationT::<LoadRootRegisterOp>::OPCODE as u8 }, W>(
            this, result,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_typed_element<Args1: Copy, Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceLoadTypedElement<Args1, Args2, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadTypedElement<Args1, Args2, V, (), (), X, (), (), (), ()>>::reduce_load_typed_element(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<LoadTypedElementOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceMajorGcForCompilerTesting<OpIndex, V, (), X, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceMajorGcForCompilerTesting<OpIndex, V, (), X, (), (), (), (), ()>>::reduce_major_gc_for_compiler_testing(this as *mut U);
        Self::update_epoch::<MajorGCForCompilerTestingOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<
            MajorGCForCompilerTestingOp,
            T,
            { OperationT::<MajorGCForCompilerTestingOp>::OPCODE as u8 },
            W,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_make_tuple<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceMakeTuple<Args0, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceMakeTuple<Args0, V, W, (), (), (), (), (), (), ()>>::reduce_make_tuple(this as *mut U, args);
        Self::update_epoch::<MakeTupleOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_make_tuple_op::<T, X>(this, result)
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
        U: ReduceMaybeGrowFastElements<Args0, Args2, Args4, V, (), X, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceMaybeGrowFastElements<Args0, Args2, Args4, V, (), X, (), (), (), (), ()>>::reduce_maybe_grow_fast_elements(this as *mut U, args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::update_epoch::<MaybeGrowFastElementsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<MaybeGrowFastElementsOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_new_arguments_elements<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceNewArgumentsElements<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceNewArgumentsElements<Args0, V, (), (), (), X, (), (), ()>>::reduce_new_arguments_elements(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch::<NewArgumentsElementsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<NewArgumentsElementsOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_new_array<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceNewArray<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceNewArray<Args0, V, (), (), (), X, (), (), ()>>::reduce_new_array(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<NewArrayOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<NewArrayOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_new_cons_string<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceNewConsString<Args0, Args1, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceNewConsString<Args0, Args1, V, (), (), (), X, (), (), ()>>::reduce_new_cons_string(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<NewConsStringOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<NewConsStringOp, T, { OperationT::<NewConsStringOp>::OPCODE as u8 }, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_object_is<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceObjectIs<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceObjectIs<Args0, V, (), (), (), X, (), (), ()>>::reduce_object_is(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ObjectIsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ObjectIsOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_osr_value<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self, args: i32) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceOsrValue<V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceOsrValue<V, W, (), (), (), (), (), (), ()>>::reduce_osr_value(this as *mut U, args);
        Self::update_epoch::<OsrValueOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<OsrValueOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_parameter<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceParameter<W, (), (), (), X, (), (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceParameter<W, (), (), (), X, (), (), (), ()>>::reduce_parameter(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ParameterOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<PhiOp, T, U>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_process_wasm_argument<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceProcessWasmArgument<Args0, Args1, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceProcessWasmArgument<Args0, Args1, V, (), (), X, (), (), (), ()>>::reduce_process_wasm_argument(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<ProcessWasmArgumentOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<ProcessWasmArgumentOp, T, { OperationT::<ProcessWasmArgumentOp>::OPCODE as u8 }, W>(
            this, result,
        )
    }

    #[inline]
    pub unsafe fn reduce_retain<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceRetain<Args0, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceRetain<Args0, V, W, (), (), (), (), (), (), ()>>::reduce_retain(this as *mut U, args);
        Self::update_epoch_retain_op(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<RetainOp, T, { OperationT::<RetainOp>::OPCODE as u8 }, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_return<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReduceReturn<Args0, Args1, V, (), (), W, (), (), ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceReturn<Args0, Args1, V, (), (), W, (), (), ()>>::reduce_return(this as *mut U, args, args_2);
        Self::update_epoch::<ReturnOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ModuleTypeIndex,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceRttCanon<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceRttCanon<Args0, V, (), (), X, (), (), (), ()>>::reduce_rtt_canon(this as *mut U, args, args_2);
        Self::update_epoch::<RttCanonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<RttCanonOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_runtime_abort<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: AbortReason,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceRuntimeAbort<V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceRuntimeAbort<V, W, (), (), (), (), (), (), ()>>::reduce_runtime_abort(this as *mut U, args);
        Self::update_epoch::<RuntimeAbortOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<RuntimeAbortOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_select<Args0: Copy, Args1: Copy, Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceSelect<Args0, Args1, Args2, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSelect<Args0, Args1, Args2, V, W, (), (), (), (), (), (), ()>>::reduce_select(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<SelectOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_set_continuation_preserved_embedder_data<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSetContinuationPreservedEmbedderData<Args0, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSetContinuationPreservedEmbedderData<Args0, V, W, (), (), (), (), (), (), ()>>::reduce_set_continuation_preserved_embedder_data(this as *mut U, args);
        Self::update_epoch::<SetContinuationPreservedEmbedderDataOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<
            SetContinuationPreservedEmbedderDataOp,
            T,
            { OperationT::<SetContinuationPreservedEmbedderDataOp>::OPCODE as u8 },
            X,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_shift<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceShift<Args0, Args1, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceShift<Args0, Args1, V, W, (), (), (), (), (), (), ()>>::reduce_shift(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ShiftOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_static_assert<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: *const i8,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStaticAssert<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStaticAssert<Args0, V, (), (), X, (), (), (), ()>>::reduce_static_assert(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<StaticAssertOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<StaticAssertOp, T, W>(this, result)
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
        U: ReduceStore<V, W, W, X, (), W, X, (), (), (), ()>,
        Y: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStore<V, W, W, X, (), W, X, (), (), (), ()>>::reduce_store(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<StoreOp, T, Y>(this, result)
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
        U: ReduceStoreDataViewElement<Args0, Args1, Args4, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStoreDataViewElement<Args0, Args1, Args4, V, W, (), (), (), (), (), (), ()>>::reduce_store_data_view_element(this as *mut U, args, args_2, args_3, args_4, args_5, args_6);
        Self::update_epoch::<StoreDataViewElementOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<StoreDataViewElementOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_store_message<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStoreMessage<Args0, Args1, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStoreMessage<Args0, Args1, V, (), (), X, (), (), (), ()>>::reduce_store_message(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<StoreMessageOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<StoreMessageOp, T, { OperationT::<StoreMessageOp>::OPCODE as u8 }, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_store_typed_element<Args1: Copy, Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceStoreTypedElement<Args1, Args2, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceStoreTypedElement<Args1, Args2, V, W, (), (), (), (), (), (), ()>>::reduce_store_typed_element(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<StoreTypedElementOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_at<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: StringAtOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringAt<Args0, Args1, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringAt<Args0, Args1, V, (), (), (), X, (), (), ()>>::reduce_string_at(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringAtOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<StringAtOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_comparison<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: StringComparisonOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringComparison<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringComparison<Args0, V, (), (), (), X, (), (), ()>>::reduce_string_comparison(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringComparisonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<StringComparisonOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_concat<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringConcat<Args0, Args1, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringConcat<Args0, Args1, V, (), (), (), X, (), (), ()>>::reduce_string_concat(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringConcatOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<StringConcatOp, T, { OperationT::<StringConcatOp>::OPCODE as u8 }, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_index_of<Args0: Copy, Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args2,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringIndexOf<Args0, Args2, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringIndexOf<Args0, Args2, V, (), (), (), X, (), (), ()>>::reduce_string_index_of(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringIndexOfOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<StringIndexOfOp, T, { OperationT::<StringIndexOfOp>::OPCODE as u8 }, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_length<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringLength<Args0, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringLength<Args0, V, W, (), (), (), (), (), (), ()>>::reduce_string_length(
            this as *mut U,
            args,
        );
        Self::update_epoch::<StringLengthOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<StringLengthOp, T, { OperationT::<StringLengthOp>::OPCODE as u8 }, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_or_oddball_strict_equal<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringOrOddballStrictEqual<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringOrOddballStrictEqual<Args0, V, (), (), X, (), (), (), ()>>::reduce_string_or_oddball_strict_equal(this as *mut U, args, args_2);
        Self::update_epoch::<StringOrOddballStrictEqualOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            StringOrOddballStrictEqualOp,
            T,
            { OperationT::<StringOrOddballStrictEqualOp>::OPCODE as u8 },
            W,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_slice<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringSlice<Args0, Args1, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringSlice<Args0, Args1, V, (), (), (), X, (), (), ()>>::reduce_string_slice(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringSliceOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<StringSliceOp, T, { OperationT::<StringSliceOp>::OPCODE as u8 }, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_substring<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringSubstring<Args0, Args1, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringSubstring<Args0, Args1, V, (), (), (), X, (), (), ()>>::reduce_string_substring(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringSubstringOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<StringSubstringOp, T, { OperationT::<StringSubstringOp>::OPCODE as u8 }, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTaggedBitcast<Args0, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTaggedBitcast<Args0, V, W, (), (), (), (), (), (), ()>>::reduce_tagged_bitcast(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<TaggedBitcastOp, T, X>(this, result)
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
        U: ReduceTransitionAndStoreArrayElement<Args0, Args1, Args2, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTransitionAndStoreArrayElement<
            Args0,
            Args1,
            Args2,
            V,
            W,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_transition_and_store_array_element(
            this as *mut U, args, args_2, args_3, args_4, args_5, args_6
        );
        Self::update_epoch::<TransitionAndStoreArrayElementOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<TransitionAndStoreArrayElementOp, T, X>(this, result)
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
        U: ReduceTransitionElementsKindOrCheckMap<Args0, Args1, Args2, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTransitionElementsKindOrCheckMap<
            Args0,
            Args1,
            Args2,
            V,
            W,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_transition_elements_kind_or_check_map(
            this as *mut U, args, args_2, args_3, args_4
        );
        Self::update_epoch::<TransitionElementsKindOrCheckMapOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<TransitionElementsKindOrCheckMapOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTruncateJsPrimitiveToUntagged<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTruncateJsPrimitiveToUntagged<Args0, V, (), (), (), X, (), (), ()>>::reduce_truncate_js_primitive_to_untagged(this as *mut U, args, args_2, args_3);
        Self::update_epoch::<TruncateJSPrimitiveToUntaggedOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<TruncateJSPrimitiveToUntaggedOp, T, W>(this, result)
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
        U: ReduceTruncateJsPrimitiveToWord32OrDeopt<Args0, Args1, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTruncateJsPrimitiveToWord32OrDeopt<Args0, Args1, V, W, (), (), (), (), (), (), ()>>::reduce_truncate_js_primitive_to_word32_or_deopt(this as *mut U, args, args_2, args_3, args_4);
        Self::update_epoch::<TruncateJSPrimitiveToWord32OrDeoptOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<TruncateJSPrimitiveToWord32OrDeoptOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_unreachable<T: Copy, U: Copy, V: Copy, W: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReduceUnreachable<V, (), W, (), (), (), (), ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceUnreachable<V, (), W, (), (), (), (), ()>>::reduce_unreachable(this as *mut U);
        Self::update_epoch::<UnreachableOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_weak_collection_get<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWeakCollectionGet<Args0, Args1, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceWeakCollectionGet<Args0, Args1, V, (), (), X, (), (), (), ()>>::reduce_weak_collection_get(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<WeakCollectionGetOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<WeakCollectionGetOp, T, { OperationT::<WeakCollectionGetOp>::OPCODE as u8 }, W>(
            this, result,
        )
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
        U: ReduceWordBinopDeoptOnOverflow<Args0, Args2, V, (), X, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWordBinopDeoptOnOverflow<Args0, Args2, V, (), X, (), (), (), (), ()>>::reduce_word_binop_deopt_on_overflow(this as *mut U, args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::update_epoch::<WordBinopDeoptOnOverflowOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<WordBinopDeoptOnOverflowOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word_unary<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWordUnary<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWordUnary<Args0, V, (), (), (), X, (), (), ()>>::reduce_word_unary(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<WordUnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<WordUnaryOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_abort_csa_dcheck<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceAbortCsaDcheck<Args0, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceAbortCsaDcheck<Args0, V, W, (), (), (), (), (), (), ()>>::reduce_abort_csa_dcheck(
            this as *mut U,
            args,
        );
        Self::update_epoch::<AbortCSADcheckOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<AbortCSADcheckOp, T, { OperationT::<AbortCSADcheckOp>::OPCODE as u8 }, X>(this, result)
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
        U: ReduceAtomicRmw<Args0, Args1, Args3, W, X, X, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceAtomicRmw<Args0, Args1, Args3, W, X, X, Y, (), ()>>::reduce_atomic_rmw(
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
        // DCHECK_EQ(next_index, result);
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
        U: ReduceAtomicWord32Pair<Args0, Args1, Args2, V, W, (), Y, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceAtomicWord32Pair<Args0, Args1, Args2, V, W, (), Y, (), (), (), (), (), (), ()>>::reduce_atomic_word32_pair(this as *mut U, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        Self::update_epoch_2::<AtomicWord32PairOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<AtomicWord32PairOp, T, X>(this, result)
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
        U: ReduceBitcastWord32PairToFloat64<Args0, V, X, (), Y, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceBitcastWord32PairToFloat64<Args0, V, X, (), Y, (), (), (), (), ()>>::reduce_bitcast_word32_pair_to_float64(this as *mut U, args, args_2);
        Self::update_epoch::<BitcastWord32PairToFloat64Op>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            BitcastWord32PairToFloat64Op,
            T,
            { OperationT::<BitcastWord32PairToFloat64Op>::OPCODE as u8 },
            W,
        >(this, result)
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
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args2,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceCheckEqualsInternalizedString<Args0, Args2, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceCheckEqualsInternalizedString<Args0, Args2, V, (), (), (), X, (), (), ()>>::reduce_check_equals_internalized_string(this as *mut U, args, args_2, args_3);
        Self::update_epoch::<CheckEqualsInternalizedStringOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<
            CheckEqualsInternalizedStringOp,
            T,
            { OperationT::<CheckEqualsInternalizedStringOp>::OPCODE as u8 },
            W,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_checked_closure<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceCheckedClosure<Args0, Args1, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceCheckedClosure<Args0, Args1, V, (), (), (), X, (), (), ()>>::reduce_checked_closure(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<CheckedClosureOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<CheckedClosureOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_comment<T: Copy, U: Copy, V: Copy, W: Copy>(this: *mut Self, args: *const i8) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReduceComment<V, W, (), (), (), (), (), ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceComment<V, W, (), (), (), (), (), ()>>::reduce_comment(this as *mut U, args);
        Self::update_epoch::<CommentOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_compare_maps<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceCompareMaps<Args0, Args1, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceCompareMaps<Args0, Args1, V, (), (), (), X, (), (), ()>>::reduce_compare_maps(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<CompareMapsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<CompareMapsOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceConvert<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceConvert<Args0, V, (), (), (), X, (), (), ()>>::reduce_convert(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ConvertOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ConvertOp, T, W>(this, result)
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
        U: ReduceConvertJsPrimitiveToObject<Args0, Args1, Args2, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceConvertJsPrimitiveToObject<Args0, Args1, Args2, V, W, (), (), (), (), (), (), ()>>::reduce_convert_js_primitive_to_object(this as *mut U, args, args_2, args_3, args_4);
        Self::update_epoch::<ConvertJSPrimitiveToObjectOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ConvertJSPrimitiveToObjectOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_double_array_min_max<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceDoubleArrayMinMax<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceDoubleArrayMinMax<Args0, V, (), (), X, (), (), (), ()>>::reduce_double_array_min_max(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<DoubleArrayMinMaxOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<DoubleArrayMinMaxOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_frame_constant<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: FrameConstantOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceFrameConstant<V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceFrameConstant<V, W, (), (), (), (), (), (), ()>>::reduce_frame_constant(this as *mut U, args);
        Self::update_epoch::<FrameConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<FrameConstantOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_stack_argument<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadStackArgument<Args0, Args1, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadStackArgument<Args0, Args1, V, (), (), X, (), (), (), ()>>::reduce_load_stack_argument(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<LoadStackArgumentOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<LoadStackArgumentOp, T, { OperationT::<LoadStackArgumentOp>::OPCODE as u8 }, W>(
            this, result,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_stack_pointer<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadStackPointer<V, (), X, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadStackPointer<V, (), X, (), (), (), (), ()>>::reduce_load_stack_pointer(this as *mut U);
        Self::update_epoch::<LoadStackPointerOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<LoadStackPointerOp, T, { OperationT::<LoadStackPointerOp>::OPCODE as u8 }, W>(
            this, result,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_trusted_pointer<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceLoadTrustedPointer<Args0, Args1, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceLoadTrustedPointer<Args0, Args1, V, (), (), X, (), (), (), ()>>::reduce_load_trusted_pointer(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<LoadTrustedPointerOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_memory_barrier<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: AtomicMemoryOrder,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceMemoryBarrier<V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceMemoryBarrier<V, W, (), (), (), (), (), (), ()>>::reduce_memory_barrier(this as *mut U, args);
        Self::update_epoch::<MemoryBarrierOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<MemoryBarrierOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_object_is_numeric_value<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceObjectIsNumericValue<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceObjectIsNumericValue<Args0, V, (), (), (), X, (), (), ()>>::reduce_object_is_numeric_value(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch::<ObjectIsNumericValueOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ObjectIsNumericValueOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_unary<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceOverflowCheckedUnary<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceOverflowCheckedUnary<Args0, V, (), (), (), X, (), (), ()>>::reduce_overflow_checked_unary(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch::<OverflowCheckedUnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<OverflowCheckedUnaryOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_prepare_for_loop<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: FeedbackSource,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReducePrepareForLoop<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReducePrepareForLoop<Args0, V, (), (), X, (), (), (), ()>>::reduce_prepare_for_loop(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<PrepareForLoopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<PrepareForLoopOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_same_value<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: SameValueOpMode,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSameValue<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSameValue<Args0, V, (), (), (), X, (), (), ()>>::reduce_same_value(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<SameValueOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<SameValueOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_set_stack_pointer<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSetStackPointer<Args0, V, W, (), Y, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSetStackPointer<Args0, V, W, (), Y, (), (), (), (), (), (), ()>>::reduce_set_stack_pointer(
                this as *mut U,
                args,
            );
        Self::update_epoch::<SetStackPointerOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<SetStackPointerOp, T, { OperationT::<SetStackPointerOp>::OPCODE as u8 }, X>(this, result)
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
        U: ReduceSimd128BinopWithArgs<Args0, V, X, (), (), Y, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128BinopWithArgs<Args0, V, X, (), (), Y, (), (), (), ()>>::reduce_simd128_binop(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd128BinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd128BinopOp, T, W>(this, result)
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
        U: ReduceSimd128ExtractLane<Args0, V, X, (), (), Y, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSimd128ExtractLane<Args0, V, X, (), (), Y, (), (), (), ()>>::reduce_simd128_extract_lane(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch::<Simd128ExtractLaneOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd128ExtractLaneOp, T, W>(this, result)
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
        U: ReduceSimd128ReplaceLane<Args0, Args1, V, W, (), Y, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128ReplaceLane<Args0, Args1, V, W, (), Y, (), (), (), (), (), (), ()>>::reduce_simd128_replace_lane(this as *mut U, args, args_2, args_3, args_4);
        Self::update_epoch::<Simd128ReplaceLaneOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd128ReplaceLaneOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_shift<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128Shift<OpIndex, OpIndex, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Shift<OpIndex, OpIndex, V, (), (), (), X, (), (), ()>>::reduce_simd128_shift(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd128ShiftOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd128ShiftOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_splat<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128SplatOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128Splat<OpIndex, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Splat<OpIndex, V, (), (), X, (), (), (), ()>>::reduce_simd128_splat(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128SplatOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd128SplatOp, T, W>(this, result)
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
        U: ReduceSimd128Ternary<Args0, V, W, (), Y, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSimd128Ternary<Args0, V, W, (), Y, (), (), (), (), (), (), ()>>::reduce_simd128_ternary(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd128TernaryOp, T, X>(this, result)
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
        U: ReduceSimd128Test<Args0, V, X, (), Y, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Test<Args0, V, X, (), Y, (), (), (), (), ()>>::reduce_simd128_test(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128TestOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd128TestOp, T, W>(this, result)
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
        U: ReduceSimd128Unary<Args0, V, X, (), Y, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Unary<Args0, V, X, (), Y, (), (), (), (), ()>>::reduce_simd128_unary(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128UnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd128UnaryOp, T, W>(this, result)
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
        U: ReduceStackPointerGreaterThan<Args0, V, X, (), Y, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStackPointerGreaterThan<Args0, V, X, (), Y, (), (), (), (), ()>>::reduce_stack_pointer_greater_than(this as *mut U, args, args_2);
        Self::update_epoch::<StackPointerGreaterThanOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<StackPointerGreaterThanOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_stack_slot<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: bool,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStackSlot<V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStackSlot<V, (), (), (), X, (), (), ()>>::reduce_stack_slot(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StackSlotOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<StackSlotOp, T, W>(this, result)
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
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringFromCodePointAt<Args0, Args1, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringFromCodePointAt<Args0, Args1, V, (), (), X, (), (), (), ()>>::reduce_string_from_code_point_at(this as *mut U, args, args_2);
        Self::update_epoch::<StringFromCodePointAtOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<StringFromCodePointAtOp, T, { OperationT::<StringFromCodePointAtOp>::OPCODE as u8 }, W>(
            this, result,
        )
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
        U: ReduceTailCall<Args0, Args1, V, W, (), (), X, (), (), ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTailCall<Args0, Args1, V, W, (), (), X, (), (), ()>>::reduce_tail_call(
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
    pub unsafe fn reduce_transition_elements_kind<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ElementsTransition,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTransitionElementsKind<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceTransitionElementsKind<Args0, V, (), (), X, (), (), (), ()>>::reduce_transition_elements_kind(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<TransitionElementsKindOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<TransitionElementsKindOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_trap_if<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTrapIf<Args0, Args1, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTrapIf<Args0, Args1, V, W, (), (), (), (), (), (), ()>>::reduce_trap_if(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<TrapIfOp, T, X>(this, result)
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
        U: ReduceTryChange<Args0, V, W, (), Y, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTryChange<Args0, V, W, (), Y, (), (), (), (), (), (), ()>>::reduce_try_change(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<TryChangeOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_typed_array_length<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ElementsKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTypedArrayLength<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTypedArrayLength<Args0, V, (), (), X, (), (), (), ()>>::reduce_typed_array_length(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<TypedArrayLengthOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<TypedArrayLengthOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word32_pair_binop<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceWord32PairBinop<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWord32PairBinop<Args0, V, (), (), X, (), (), (), ()>>::reduce_word32_pair_binop(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Word32PairBinopOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_any_convert_extern<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: SharedFlag,
        args_3: bool,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceAnyConvertExtern<Args0, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceAnyConvertExtern<Args0, V, (), (), (), X, (), (), ()>>::reduce_any_convert_extern(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<AnyConvertExternOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<AnyConvertExternOp, T, W>(this, result)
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
        U: ReduceArrayAtomicRmw<OpIndex, OpIndex, OpIndex, OptionalOpIndex, V, W, (), Y, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceArrayAtomicRmw<
            OpIndex,
            OpIndex,
            OpIndex,
            OptionalOpIndex,
            V,
            W,
            (),
            Y,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_array_atomic_rmw(
            this as *mut U, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8
        );
        Self::update_epoch_2::<ArrayAtomicRMWOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<ArrayAtomicRMWOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_array_get<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceArrayGet<Args0, Args1, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceArrayGet<Args0, Args1, V, W, (), (), (), (), (), (), ()>>::reduce_array_get(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<ArrayGetOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_array_length<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceArrayLength<Args0, Args1, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceArrayLength<Args0, Args1, V, W, (), (), (), (), (), (), ()>>::reduce_array_length(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<ArrayLengthOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_array_set<Args0: Copy, Args1: Copy, Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceArraySet<Args0, Args1, Args2, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceArraySet<Args0, Args1, Args2, V, W, (), (), (), (), (), (), ()>>::reduce_array_set(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<ArraySetOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_assert_not_null<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceAssertNotNull<Args0, Args1, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceAssertNotNull<Args0, Args1, V, W, (), (), (), (), (), (), ()>>::reduce_assert_not_null(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<AssertNotNullOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_dead<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceDead<V, (), X, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceDead<V, (), X, (), (), (), (), ()>>::reduce_dead(this as *mut U);
        Self::update_epoch::<DeadOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<DeadOp, T, { OperationT::<DeadOp>::OPCODE as u8 }, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_debug_print<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceDebugPrint<V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceDebugPrint<V, (), (), (), X, (), (), ()>>::reduce_debug_print(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<DebugPrintOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<DebugPrintOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_extern_convert_any<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: bool,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceExternConvertAny<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceExternConvertAny<Args0, V, (), (), X, (), (), (), ()>>::reduce_extern_convert_any(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<ExternConvertAnyOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ExternConvertAnyOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_global_get<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: *const WasmGlobal,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceGlobalGet<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceGlobalGet<Args0, V, (), (), X, (), (), (), ()>>::reduce_global_get(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<GlobalGetOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<GlobalGetOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_global_set<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: *const WasmGlobal,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceGlobalSet<Args0, Args1, V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceGlobalSet<Args0, Args1, V, (), (), (), X, (), (), ()>>::reduce_global_set(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<GlobalSetOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<GlobalSetOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_is_null<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ValueType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceIsNull<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceIsNull<Args0, V, (), (), X, (), (), (), ()>>::reduce_is_null(this as *mut U, args, args_2);
        Self::update_epoch::<IsNullOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<IsNullOp, T, W>(this, result)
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
        U: ReduceIsRootConstant<OpIndex, V, X, (), Y, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceIsRootConstant<OpIndex, V, X, (), Y, (), (), (), (), ()>>::reduce_is_root_constant(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<IsRootConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<IsRootConstantOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_memory_copy<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceMemoryCopy<V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceMemoryCopy<V, (), (), (), X, (), (), ()>>::reduce_memory_copy(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<MemoryCopyOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<MemoryCopyOp, T, { OperationT::<MemoryCopyOp>::OPCODE as u8 }, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_memory_fill<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceMemoryFill<V, (), (), (), X, (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceMemoryFill<V, (), (), (), X, (), (), ()>>::reduce_memory_fill(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<MemoryFillOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<MemoryFillOp, T, { OperationT::<MemoryFillOp>::OPCODE as u8 }, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_null<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self, args: ValueType) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceNull<V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceNull<V, W, (), (), (), (), (), (), ()>>::reduce_null(this as *mut U, args);
        Self::update_epoch::<NullOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<NullOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_pause<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReducePause<V, (), X, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReducePause<V, (), X, (), (), (), (), ()>>::reduce_pause(this as *mut U);
        Self::update_epoch::<PauseOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<PauseOp, T, { OperationT::<PauseOp>::OPCODE as u8 }, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_root_constant<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: RootIndex,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceRootConstant<V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceRootConstant<V, W, (), (), (), (), (), (), ()>>::reduce_root_constant(this as *mut U, args);
        Self::update_epoch::<RootConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<RootConstantOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_constant<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128Constant<Args0, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Constant<Args0, V, W, (), (), (), (), (), (), ()>>::reduce_simd128_constant(
            this as *mut U,
            args,
        );
        Self::update_epoch::<Simd128ConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd128ConstantOp, T, X>(this, result)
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
        U: ReduceSimd128LaneMemory<OpIndex, OpIndex, V, W, (), Y, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128LaneMemory<OpIndex, OpIndex, V, W, (), Y, (), (), (), (), (), (), ()>>::reduce_simd128_lane_memory(this as *mut U, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        Self::update_epoch_2::<Simd128LaneMemoryOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<Simd128LaneMemoryOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_load_pair_deinterleave<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128LoadPairDeinterleave<V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128LoadPairDeinterleave<V, W, (), (), (), (), (), (), ()>>::reduce_simd128_load_pair_deinterleave(this as *mut U, args, args_2, args_3, args_4);
        Self::update_epoch_2::<Simd128LoadPairDeinterleaveOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<Simd128LoadPairDeinterleaveOp, T, X>(this, result)
    }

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
        U: ReduceSimd128LoadTransform<OpIndex, V, X, (), Y, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSimd128LoadTransform<OpIndex, V, X, (), Y, (), (), (), (), ()>>::reduce_simd128_load_transform(
                this as *mut U,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            );
        Self::update_epoch_2::<Simd128LoadTransformOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<Simd128LoadTransformOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_move_lane<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceSimd128MoveLane<V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128MoveLane<V, (), (), X, (), (), (), ()>>::reduce_simd128_move_lane(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd128MoveLaneOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_reduce<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ReduceOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128Reduce<V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Reduce<V, (), (), X, (), (), (), ()>>::reduce_simd128_reduce(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128ReduceOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd128ReduceOp, T, W>(this, result)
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
        U: ReduceSimd128Shuffle<OpIndex, array<u8, 16>, V, 0, W, (), Y, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128Shuffle<OpIndex, array<u8, 16>, V, 0, W, (), Y, (), (), (), (), (), (), ()>>::reduce_simd128_shuffle(this as *mut U, args, args_2, args_3, args_4);
        Self::update_epoch::<Simd128ShuffleOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd128ShuffleOp, T, X>(this, result)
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
        U: ReduceSimd256Binop<OpIndex, V, X, (), (), Y, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Binop<OpIndex, V, X, (), (), Y, (), (), (), ()>>::reduce_simd256_binop(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd256BinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd256BinopOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_constant<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: array<u8, 32>,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256Constant<array<u8, 32>, V, W, (), Y, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Constant<array<u8, 32>, V, W, (), Y, (), (), (), (), (), (), ()>>::reduce_simd256_constant(this as *mut U, args);
        Self::update_epoch::<Simd256ConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd256ConstantOp, T, X>(this, result)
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
        U: ReduceSimd256Extract128Lane<Args0, V, X, (), Y, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSimd256Extract128Lane<Args0, V, X, (), Y, (), (), (), (), ()>>::reduce_simd256_extract128_lane(
                this as *mut U,
                args,
                args_2,
            );
        Self::update_epoch::<Simd256Extract128LaneOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd256Extract128LaneOp, T, W>(this, result)
    }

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
        U: ReduceSimd256LoadTransform<OpIndex, V, X, (), Y, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSimd256LoadTransform<OpIndex, V, X, (), Y, (), (), (), (), ()>>::reduce_simd256_load_transform(
                this as *mut U,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            );
        Self::update_epoch_2::<Simd256LoadTransformOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<Simd256LoadTransformOp, T, W>(this, result)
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
        U: ReduceSimd256Shift<OpIndex, OpIndex, V, X, (), (), Y, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Shift<OpIndex, OpIndex, V, X, (), (), Y, (), (), (), ()>>::reduce_simd256_shift(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd256ShiftOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd256ShiftOp, T, W>(this, result)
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
        U: ReduceSimd256Shufd<OpIndex, V, X, (), Y, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Shufd<OpIndex, V, X, (), Y, (), (), (), (), ()>>::reduce_simd256_shufd(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Simd256ShufdOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd256ShufdOp, T, W>(this, result)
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
        U: ReduceSimd256Shufps<OpIndex, V, X, (), (), Y, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Shufps<OpIndex, V, X, (), (), Y, (), (), (), ()>>::reduce_simd256_shufps(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd256ShufpsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd256ShufpsOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_splat<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256SplatOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256Splat<V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSimd256Splat<V, (), (), X, (), (), (), ()>>::reduce_simd256_splat(this as *mut U, args, args_2);
        Self::update_epoch::<Simd256SplatOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd256SplatOp, T, W>(this, result)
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
        U: ReduceSimd256Ternary<OpIndex, V, W, (), Y, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceSimd256Ternary<OpIndex, V, W, (), Y, (), (), (), (), (), (), ()>>::reduce_simd256_ternary(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd256TernaryOp, T, X>(this, result)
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
        U: ReduceSimd256Unary<OpIndex, V, X, (), Y, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Unary<OpIndex, V, X, (), Y, (), (), (), (), ()>>::reduce_simd256_unary(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<Simd256UnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd256UnaryOp, T, W>(this, result)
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
        U: ReduceSimd256Unpack<OpIndex, V, X, (), (), Y, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256Unpack<OpIndex, V, X, (), (), Y, (), (), (), ()>>::reduce_simd256_unpack(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd256UnpackOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Simd256UnpackOp, T, W>(this, result)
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
        U: ReduceSimdPack128To256<OpIndex, V, X, (), Y, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimdPack128To256<OpIndex, V, X, (), Y, (), (), (), (), ()>>::reduce_simd_pack128_to256(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<SimdPack128To256Op>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<SimdPack128To256Op, T, { OperationT::<SimdPack128To256Op>::OPCODE as u8 }, W>(
            this, result,
        )
    }

    #[inline]
    pub unsafe fn reduce_string_as_wtf16<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceStringAsWtf16<OpIndex, V, W, (), Y, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceStringAsWtf16<OpIndex, V, W, (), Y, (), (), (), (), (), (), ()>>::reduce_string_as_wtf16(
                this as *mut U,
                args,
            );
        Self::update_epoch::<StringAsWtf16Op>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<StringAsWtf16Op, T, { OperationT::<StringAsWtf16Op>::OPCODE as u8 }, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReduceStringPrepareForGetCodeUnit<OpIndex, V, W, (), X, (), (), (), (), (), ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStringPrepareForGetCodeUnit<OpIndex, V, W, (), X, (), (), (), (), (), ()>>::reduce_string_prepare_for_get_code_unit(this as *mut U, args);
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
        U: ReduceStructAtomicRmw<OpIndex, OpIndex, OptionalOpIndex, W, X, X, Y, (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStructAtomicRmw<OpIndex, OpIndex, OptionalOpIndex, W, X, X, Y, (), ()>>::reduce_struct_atomic_rmw(this as *mut U, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        Self::update_epoch_2::<StructAtomicRMWOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<StructAtomicRMWOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_struct_get<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        U: ReduceStructGet<Args0, Args1, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStructGet<Args0, Args1, V, W, (), (), (), (), (), (), ()>>::reduce_struct_get(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<StructGetOp, T, X>(this, result)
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
        U: ReduceStructSet<Args0, Args1, Args2, V, X, X, Y, (), (), (), X, ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceStructSet<Args0, Args1, Args2, V, X, X, Y, (), (), (), X, ()>>::reduce_struct_set(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<StructSetOp, T, W>(this, result)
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
        U: ReduceWasmAllocateArray<OpIndex, OpIndex, V, X, (), (), Y, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWasmAllocateArray<OpIndex, OpIndex, V, X, (), (), Y, (), (), (), ()>>::reduce_wasm_allocate_array(this as *mut U, args, args_2, args_3);
        Self::update_epoch::<WasmAllocateArrayOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<WasmAllocateArrayOp, T, W>(this, result)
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
        U: ReduceWasmAllocateStruct<OpIndex, V, X, (), (), Y, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceWasmAllocateStruct<OpIndex, V, X, (), (), Y, (), (), (), ()>>::reduce_wasm_allocate_struct(
                this as *mut U,
                args,
                args_2,
                args_3,
            );
        Self::update_epoch::<WasmAllocateStructOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<WasmAllocateStructOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_fx_arg_buffer<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmFxArgBuffer<V, (), X, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceWasmFxArgBuffer<V, (), X, (), (), (), (), ()>>::reduce_wasm_fx_arg_buffer(this as *mut U);
        Self::update_epoch::<WasmFXArgBufferOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<WasmFXArgBufferOp, T, { OperationT::<WasmFXArgBufferOp>::OPCODE as u8 }, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_inc_coverage_counter<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: usize,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmIncCoverageCounter<V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceWasmIncCoverageCounter<V, W, (), (), (), (), (), (), ()>>::reduce_wasm_inc_coverage_counter(
                this as *mut U,
                args,
            );
        Self::update_epoch::<WasmIncCoverageCounterOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<WasmIncCoverageCounterOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_ref_func<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: u32,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmRefFunc<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWasmRefFunc<Args0, V, (), (), X, (), (), (), ()>>::reduce_wasm_ref_func(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<WasmRefFuncOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<WasmRefFuncOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_stack_check<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: JSStackCheckOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmStackCheckWithArgs<V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWasmStackCheckWithArgs<V, W, (), (), (), (), (), (), ()>>::reduce_wasm_stack_check(
            this as *mut U,
            args,
        );
        Self::update_epoch_2::<WasmStackCheckOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<WasmStackCheckOp, T, X>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_trap<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: TrapId,
    ) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T>,
        U: ReduceWasmTrap<Args0, V, (), (), W, (), (), ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceWasmTrap<Args0, V, (), (), W, (), (), ()>>::reduce_wasm_trap(this as *mut U, args, args_2);
        Self::update_epoch::<WasmTrapOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_annotation<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ValueType,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWasmTypeAnnotation<Args0, V, (), (), X, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWasmTypeAnnotation<Args0, V, (), (), X, (), (), (), ()>>::reduce_wasm_type_annotation(
            this as *mut U,
            args,
            args_2,
        );
        Self::update_epoch::<WasmTypeAnnotationOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<WasmTypeAnnotationOp, T, W>(this, result)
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
        U: ReduceWasmTypeCast<Args0, Args1, Args2, V, W, (), (), (), (), (), (), ()>,
        X: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceWasmTypeCast<Args0, Args1, Args2, V, W, (), (), (), (), (), (), ()>>::reduce_wasm_type_cast(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<WasmTypeCastOp, T, X>(this, result)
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
        U: ReduceWasmTypeCheck<OpIndex, OptionalOpIndex, V, X, (), (), Y, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWasmTypeCheck<OpIndex, OptionalOpIndex, V, X, (), (), Y, (), (), (), ()>>::reduce_wasm_type_check(this as *mut U, args, args_2, args_3);
        Self::update_epoch::<WasmTypeCheckOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<WasmTypeCheckOp, T, W>(this, result)
    }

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
        U: ReduceWord64Add3<Args0, V, X, (), (), Y, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWord64Add3<Args0, V, X, (), (), Y, (), (), (), ()>>::reduce_word64_add3(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Word64Add3Op>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<Word64Add3Op, T, { OperationT::<Word64Add3Op>::OPCODE as u8 }, W>(this, result)
    }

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
        U: ReduceWord64AddSub128Binop<Args0, V, X, (), Y, (), (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceWord64AddSub128Binop<Args0, V, X, (), Y, (), (), (), (), ()>>::reduce_word64_add_sub128_binop(
                this as *mut U,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            );
        Self::update_epoch::<Word64AddSub128BinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Word64AddSub128BinopOp, T, W>(this, result)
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
        U: ReduceWord64MulWide<OpIndex, V, X, (), (), Y, (), (), (), ()>,
        W: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWord64MulWide<OpIndex, V, X, (), (), Y, (), (), (), ()>>::reduce_word64_mul_wide(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Word64MulWideOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<Word64MulWideOp, T, W>(this, result)
    }

    #[inline]
    pub unsafe fn update_epoch<Op: Copy>(this: *mut Self, idx: OpIndex)
    where
        Op: HasEffects,
    {
        let mut effects = OperationT::<Op>::effects_if_static();
        if effects.to_bool() {
            if (*optional::value_mut(&raw mut effects)).can_write() {
                (*this).current_epoch = (*this).current_epoch.wrapping_add(1);
            }
        } else if OperationT::<Op>::effects().can_write() {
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
            if (*optional::value_mut(&raw mut effects)).can_write() {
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
            *GrowingSidetable::index(&raw mut (*this).block_end_epochs.base, Block::index((*this).current_block)) =
                (*this).current_epoch;
        }
        let mut max_predecessor_epoch: i32 = 0;
        {
            let mut range = rt::room!(SmallVector<*mut Block, 8>);
            Block::predecessors(&raw mut range, block);
            let _range = rt::guard(&raw mut range);
            for pred in rt::values(SmallVector::begin_mut(&raw mut range), SmallVector::end_mut(&raw mut range)) {
                if *GrowingSidetable::index(&raw mut (*this).block_end_epochs.base, Block::index(pred)) != 0 {
                    max_predecessor_epoch = max_predecessor_epoch
                        .max(*GrowingSidetable::index(&raw mut (*this).block_end_epochs.base, Block::index(pred)));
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
        while !ZoneVector::empty(&raw const (*this).dominator_path)
            && !target.is_null()
            && *ZoneVector::back_mut(&raw mut (*this).dominator_path) != target
        {
            if RandomAccessStackDominatorNode::depth(
                *ZoneVector::back_mut(&raw mut (*this).dominator_path) as *const RandomAccessStackDominatorNode
            ) > RandomAccessStackDominatorNode::depth(target as *const RandomAccessStackDominatorNode)
            {
                Self::clear_current_depth_entries(this);
            } else if RandomAccessStackDominatorNode::depth(
                *ZoneVector::back_mut(&raw mut (*this).dominator_path) as *const RandomAccessStackDominatorNode
            ) < RandomAccessStackDominatorNode::depth(target as *const RandomAccessStackDominatorNode)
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
        Op: HasEffects,
    {
        Self::effects_allow_gvn(this, OperationT::<Op>::effects())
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
        Op: HasEffects,
        U: RemoveLast,
    {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::cast_mut::<Op>(Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            op_idx,
        )) as *const Op;
        if !Self::effects_allow_gvn_op(this, op) {
            return op_idx;
        }
        Self::rehash_if_needed::<T>(this);
        let mut hash: usize = 0;
        let entry = <Self as Find<Op, Next, T>>::find(this, op, &raw mut hash);
        if ValueNumberingReducerEntry::is_empty(entry) {
            ValueNumberingReducerEntry::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::back_mut(&raw mut (*this).depths_heads),
                    epoch: (*this).current_epoch,
                    _of: PhantomData,
                },
            );
            *ZoneVector::back_mut(&raw mut (*this).depths_heads) = entry;
            (*this).entry_count = (*this).entry_count.wrapping_add(1);
            op_idx
        } else {
            <U as RemoveLast>::remove_last(this as *mut U, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn add_or_find_constant_op<T: Copy, U: Copy>(this: *mut Self, op_idx: OpIndex) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: RemoveLast,
    {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::cast_mut::<ConstantOp>(Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            op_idx,
        )) as *const ConstantOp;
        if !Self::effects_allow_gvn_op(this, op) {
            return op_idx;
        }
        Self::rehash_if_needed::<T>(this);
        let mut hash: usize = 0;
        let entry = Self::find_constant_op::<T>(this, op, &raw mut hash);
        if ValueNumberingReducerEntry::is_empty(entry) {
            ValueNumberingReducerEntry::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::back_mut(&raw mut (*this).depths_heads),
                    epoch: (*this).current_epoch,
                    _of: PhantomData,
                },
            );
            *ZoneVector::back_mut(&raw mut (*this).depths_heads) = entry;
            (*this).entry_count = (*this).entry_count.wrapping_add(1);
            op_idx
        } else {
            <U as RemoveLast>::remove_last(this as *mut U, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn add_or_find_5<Op: Copy, T: Copy, const N: u8, U: Copy>(this: *mut Self, op_idx: OpIndex) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        Op: HasEffects + Options_2,
        OperationT<Op>: Opcode_4,
        FixedArityOperationT<0, Op>: InputCount_3,
        U: RemoveLast,
    {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::cast_mut::<Op>(Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            op_idx,
        )) as *const Op;
        if !Self::effects_allow_gvn_op(this, op) {
            return op_idx;
        }
        Self::rehash_if_needed::<T>(this);
        let mut hash: usize = 0;
        let entry = Self::find_14::<Op, T, N>(this, op, &raw mut hash);
        if ValueNumberingReducerEntry::is_empty(entry) {
            ValueNumberingReducerEntry::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::back_mut(&raw mut (*this).depths_heads),
                    epoch: (*this).current_epoch,
                    _of: PhantomData,
                },
            );
            *ZoneVector::back_mut(&raw mut (*this).depths_heads) = entry;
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
        if ValueNumberingReducerEntry::is_empty(entry) {
            ValueNumberingReducerEntry::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::back_mut(&raw mut (*this).depths_heads),
                    epoch: (*this).current_epoch,
                    _of: PhantomData,
                },
            );
            *ZoneVector::back_mut(&raw mut (*this).depths_heads) = entry;
            (*this).entry_count = (*this).entry_count.wrapping_add(1);
            op_idx
        } else {
            <U as RemoveLast>::remove_last(this as *mut U, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn add_or_find_3<Op: Copy, T: Copy, const N: u8, U: Copy>(this: *mut Self, op_idx: OpIndex) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        Op: HasEffects + Options_2,
        OperationT<Op>: Opcode_3,
        FixedArityOperationT<2, Op>: InputCount_2,
        U: RemoveLast,
    {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::cast_mut::<Op>(Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            op_idx,
        )) as *const Op;
        if !Self::effects_allow_gvn_op(this, op) {
            return op_idx;
        }
        Self::rehash_if_needed::<T>(this);
        let mut hash: usize = 0;
        let entry = Self::find_12::<Op, T, N>(this, op, &raw mut hash);
        if ValueNumberingReducerEntry::is_empty(entry) {
            ValueNumberingReducerEntry::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::back_mut(&raw mut (*this).depths_heads),
                    epoch: (*this).current_epoch,
                    _of: PhantomData,
                },
            );
            *ZoneVector::back_mut(&raw mut (*this).depths_heads) = entry;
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
        Self: Asm<T> + FindLoadTrustedPointerOp<Op, Next, T>,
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
        if !Self::effects_allow_gvn_op_2(this, op) {
            return op_idx;
        }
        Self::rehash_if_needed::<T>(this);
        let mut hash: usize = 0;
        let entry = <Self as FindLoadTrustedPointerOp<Op, Next, T>>::find(this, op, &raw mut hash);
        if ValueNumberingReducerEntry::is_empty(entry) {
            ValueNumberingReducerEntry::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::back_mut(&raw mut (*this).depths_heads),
                    epoch: (*this).current_epoch,
                    _of: PhantomData,
                },
            );
            *ZoneVector::back_mut(&raw mut (*this).depths_heads) = entry;
            (*this).entry_count = (*this).entry_count.wrapping_add(1);
            op_idx
        } else {
            <U as RemoveLast>::remove_last(this as *mut U, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn add_or_find_frame_state_op<T: Copy, U: Copy>(this: *mut Self, op_idx: OpIndex) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: RemoveLast,
    {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::cast_mut::<FrameStateOp>(Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            op_idx,
        )) as *const FrameStateOp;
        if !Self::effects_allow_gvn_op(this, op) {
            return op_idx;
        }
        Self::rehash_if_needed::<T>(this);
        let mut hash: usize = 0;
        let entry = Self::find_frame_state_op::<T>(this, op, &raw mut hash);
        if ValueNumberingReducerEntry::is_empty(entry) {
            ValueNumberingReducerEntry::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::back_mut(&raw mut (*this).depths_heads),
                    epoch: (*this).current_epoch,
                    _of: PhantomData,
                },
            );
            *ZoneVector::back_mut(&raw mut (*this).depths_heads) = entry;
            (*this).entry_count = (*this).entry_count.wrapping_add(1);
            op_idx
        } else {
            <U as RemoveLast>::remove_last(this as *mut U, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn add_or_find_6<Op: Copy, T: Copy, const N: u8, U: Copy>(this: *mut Self, op_idx: OpIndex) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        Op: HasEffects + Options_2,
        OperationT<Op>: Opcode_2,
        FixedArityOperationT<1, Op>: InputCount,
        U: RemoveLast,
    {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::cast_mut::<Op>(Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            op_idx,
        )) as *const Op;
        if !Self::effects_allow_gvn_op(this, op) {
            return op_idx;
        }
        Self::rehash_if_needed::<T>(this);
        let mut hash: usize = 0;
        let entry = Self::find_15::<Op, T, N>(this, op, &raw mut hash);
        if ValueNumberingReducerEntry::is_empty(entry) {
            ValueNumberingReducerEntry::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::back_mut(&raw mut (*this).depths_heads),
                    epoch: (*this).current_epoch,
                    _of: PhantomData,
                },
            );
            *ZoneVector::back_mut(&raw mut (*this).depths_heads) = entry;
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
        if ValueNumberingReducerEntry::is_empty(entry) {
            ValueNumberingReducerEntry::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::back_mut(&raw mut (*this).depths_heads),
                    epoch: (*this).current_epoch,
                    _of: PhantomData,
                },
            );
            *ZoneVector::back_mut(&raw mut (*this).depths_heads) = entry;
            (*this).entry_count = (*this).entry_count.wrapping_add(1);
            op_idx
        } else {
            <U as RemoveLast>::remove_last(this as *mut U, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn add_or_find_make_tuple_op<T: Copy, U: Copy>(this: *mut Self, op_idx: OpIndex) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: RemoveLast,
    {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::cast_mut::<MakeTupleOp>(Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            op_idx,
        )) as *const MakeTupleOp;
        if !Self::effects_allow_gvn_op(this, op) {
            return op_idx;
        }
        Self::rehash_if_needed::<T>(this);
        let mut hash: usize = 0;
        let entry = Self::find_make_tuple_op::<T>(this, op, &raw mut hash);
        if ValueNumberingReducerEntry::is_empty(entry) {
            ValueNumberingReducerEntry::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::back_mut(&raw mut (*this).depths_heads),
                    epoch: (*this).current_epoch,
                    _of: PhantomData,
                },
            );
            *ZoneVector::back_mut(&raw mut (*this).depths_heads) = entry;
            (*this).entry_count = (*this).entry_count.wrapping_add(1);
            op_idx
        } else {
            <U as RemoveLast>::remove_last(this as *mut U, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn add_or_find_4<Op: Copy, T: Copy, const N: u8, U: Copy>(this: *mut Self, op_idx: OpIndex) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        Op: HasEffects + Options_2,
        OperationT<Op>: Opcode_5,
        FixedArityOperationT<3, Op>: InputCount_4,
        U: RemoveLast,
    {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::cast_mut::<Op>(Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            op_idx,
        )) as *const Op;
        if !Self::effects_allow_gvn_op(this, op) {
            return op_idx;
        }
        Self::rehash_if_needed::<T>(this);
        let mut hash: usize = 0;
        let entry = Self::find_13::<Op, T, N>(this, op, &raw mut hash);
        if ValueNumberingReducerEntry::is_empty(entry) {
            ValueNumberingReducerEntry::assign_move(
                entry,
                &mut ValueNumberingReducerEntry::<Next> {
                    value: op_idx,
                    block: Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::back_mut(&raw mut (*this).depths_heads),
                    epoch: (*this).current_epoch,
                    _of: PhantomData,
                },
            );
            *ZoneVector::back_mut(&raw mut (*this).depths_heads) = entry;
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
        Op: HasEffects,
    {
        OperationT::<Op>::effects().can_read_mutable_memory()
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
    pub unsafe fn find_2<Op: Copy, T: Copy, const N: u8, U: Copy>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: HasEffects + Options_3<U>,
        OperationT<Op>: HashValue,
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
        FixedArityOperationT<1, Op>: InputCount,
        *const U: OptionsTupleEqualsStructType,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<Op>::equals_for_gvn_operation_t_8::<U>(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_arguments_length_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<ArgumentsLengthOp>::equals_for_gvn_arguments_length_op(
                        Operation::cast::<ArgumentsLengthOp>(entry_op) as *const OperationT<ArgumentsLengthOp>,
                        op as *const OperationT<ArgumentsLengthOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find<Op: Copy, T: Copy, const N: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: HasEffects,
        OperationT<Op>: HashValue + EqualsForGvn,
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && <OperationT<Op> as EqualsForGvn>::equals_for_gvn(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_5<Op: Copy, T: Copy, const N: u8, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: HasEffects + Options_6<U, V, W, X>,
        OperationT<Op>: HashValue,
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
        FixedArityOperationT<1, Op>: InputCount,
        *const tuple_4<U, V, W, X>: OptionsTupleEqualsChangeOpKind,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<Op>::equals_for_gvn_operation_t_19::<U, V, W, X>(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_change_or_deopt_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_4::<
                        ChangeOrDeoptOpKind,
                        CheckForMinusZeroMode,
                        FeedbackSource,
                    >(
                        Operation::cast::<ChangeOrDeoptOp>(entry_op) as *const OperationT<ChangeOrDeoptOp>,
                        op as *const OperationT<ChangeOrDeoptOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_check_homomorphic_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<CheckHomomorphicOp>::equals_for_gvn_check_homomorphic_op(
                        Operation::cast::<CheckHomomorphicOp>(entry_op) as *const OperationT<CheckHomomorphicOp>,
                        op as *const OperationT<CheckHomomorphicOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_check_maps_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_3<Op: Copy, T: Copy, const N: u8, U: Copy>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: HasEffects + Options_3<U>,
        OperationT<Op>: HashValue,
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
        FixedArityOperationT<2, Op>: InputCount_2,
        *const U: OptionsTupleEqualsComparisonOpKind,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<Op>::equals_for_gvn_operation_t_9::<U>(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_constant_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                        Operation::cast::<ConstantOp>(entry_op) as *const OperationT<ConstantOp>,
                        op as *const OperationT<ConstantOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_convert_js_primitive_to_untagged_or_deopt_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::OPCODE as u8 }>(entry_op) && (!same_block_only || (*entry).block.eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))))) && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch) && OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::equals_for_gvn_convert_js_primitive_to_untagged_or_deopt_op(Operation::cast::<ConvertJSPrimitiveToUntaggedOrDeoptOp>(entry_op) as *const OperationT<ConvertJSPrimitiveToUntaggedOrDeoptOp>, op as *const OperationT<ConvertJSPrimitiveToUntaggedOrDeoptOp>) {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_convert_word_to_smi_or_deopt_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_4::<
                        RegisterRepresentation,
                        ConvertWordToSmiOrDeoptOpInputInterpretation,
                        FeedbackSource,
                    >(
                        Operation::cast::<ConvertWordToSmiOrDeoptOp>(entry_op)
                            as *const OperationT<ConvertWordToSmiOrDeoptOp>,
                        op as *const OperationT<ConvertWordToSmiOrDeoptOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_14<Op: Copy, T: Copy, const N: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: HasEffects + Options_2,
        OperationT<Op>: Opcode_4,
        FixedArityOperationT<0, Op>: InputCount_3,
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_6(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<Op>::equals_for_gvn_operation_t_17(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_12<Op: Copy, T: Copy, const N: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: HasEffects + Options_2,
        OperationT<Op>: Opcode_3,
        FixedArityOperationT<2, Op>: InputCount_2,
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_4(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<Op>::equals_for_gvn_operation_t_15(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_6<Op: Copy, T: Copy, const N: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: Effects,
        OperationT<Op>: HashValue + EqualsForGvn,
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && <OperationT<Op> as EqualsForGvn>::equals_for_gvn(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_2(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_js_stack_check_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_3::<TupleJSStackCheckOpKind>(
                        Operation::cast::<JSStackCheckOp>(entry_op) as *const OperationT<JSStackCheckOp>,
                        op as *const OperationT<JSStackCheckOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_15<Op: Copy, T: Copy, const N: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: HasEffects + Options_2,
        OperationT<Op>: Opcode_2,
        FixedArityOperationT<1, Op>: InputCount,
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_7(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<Op>::equals_for_gvn_operation_t_18(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let hash = Self::compute_hash_load_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_10::<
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
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_make_tuple_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_maybe_grow_fast_elements_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<MaybeGrowFastElementsOp>::equals_for_gvn_maybe_grow_fast_elements_op(
                        Operation::cast::<MaybeGrowFastElementsOp>(entry_op)
                            as *const OperationT<MaybeGrowFastElementsOp>,
                        op as *const OperationT<MaybeGrowFastElementsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_new_arguments_elements_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_8::<TupleCreateArgumentsType>(
                        Operation::cast::<NewArgumentsElementsOp>(entry_op)
                            as *const OperationT<NewArgumentsElementsOp>,
                        op as *const OperationT<NewArgumentsElementsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_13<Op: Copy, T: Copy, const N: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: HasEffects + Options_2,
        OperationT<Op>: Opcode_5,
        FixedArityOperationT<3, Op>: InputCount_4,
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_5(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<Op>::equals_for_gvn_operation_t_16(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_osr_value_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_2::<tuple_1_3>(
                        Operation::cast::<OsrValueOp>(entry_op) as *const OperationT<OsrValueOp>,
                        op as *const OperationT<OsrValueOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_parameter_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_11::<RegisterRepresentation, *const i8>(
                        Operation::cast::<ParameterOp>(entry_op) as *const OperationT<ParameterOp>,
                        op as *const OperationT<ParameterOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_phi_op<T: Copy>(
        this: *mut Self,
        op: *const PhiOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: CurrentBlock + OutputGraph,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = true;
        let hash = Self::compute_hash_phi_op::<T>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::equals_for_gvn_operation_t_3::<TupleRegisterRepresentation>(
                        Operation::cast::<PhiOp>(entry_op) as *const OperationT<PhiOp>,
                        op as *const OperationT<PhiOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_12::<
                        RegisterRepresentation,
                        BranchHint,
                        SelectOpImplementation,
                    >(
                        Operation::cast::<SelectOp>(entry_op) as *const OperationT<SelectOp>,
                        op as *const OperationT<SelectOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_7<Op: Copy, T: Copy, U: Copy, const N: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: HasEffects + Options<tuple_1<*const T>>,
        OperationT<Op>: Opcode_7,
        FixedArityOperationT<1, Op>: InputCount,
        U: OutputGraph + CurrentBlock,
        Self: Asm<U>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_9::<_, T>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<N>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<U as CurrentBlock>::current_block(<Self as Asm<U>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Op>::equals_for_gvn::<tuple_1<*const T>>(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_store_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_14::<
                        RegisterRepresentation,
                        RegisterRepresentation,
                        TaggedBitcastOpKind,
                    >(
                        Operation::cast::<TaggedBitcastOp>(entry_op) as *const OperationT<TaggedBitcastOp>,
                        op as *const OperationT<TaggedBitcastOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_transition_and_store_array_element_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_12::<
                        TransitionAndStoreArrayElementOpKind,
                        MaybeHandle<Map>,
                        MaybeHandle<Map>,
                    >(
                        Operation::cast::<TransitionAndStoreArrayElementOp>(entry_op)
                            as *const OperationT<TransitionAndStoreArrayElementOp>,
                        op as *const OperationT<TransitionAndStoreArrayElementOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_transition_elements_kind_or_check_map_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<TransitionElementsKindOrCheckMapOp>::OPCODE as u8 }>(entry_op) && (!same_block_only || (*entry).block.eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))))) && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch) && OperationT::<TransitionElementsKindOrCheckMapOp>::equals_for_gvn_transition_elements_kind_or_check_map_op(Operation::cast::<TransitionElementsKindOrCheckMapOp>(entry_op) as *const OperationT<TransitionElementsKindOrCheckMapOp>, op as *const OperationT<TransitionElementsKindOrCheckMapOp>) {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_truncate_js_primitive_to_word32_or_deopt_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_9::<TupleJSPrimitiveKind>(
                        Operation::cast::<TruncateJSPrimitiveToWord32OrDeoptOp>(entry_op)
                            as *const OperationT<TruncateJSPrimitiveToWord32OrDeoptOp>,
                        op as *const OperationT<TruncateJSPrimitiveToWord32OrDeoptOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_word_binop_deopt_on_overflow_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<WordBinopDeoptOnOverflowOp>::equals_for_gvn_word_binop_deopt_on_overflow_op(
                        Operation::cast::<WordBinopDeoptOnOverflowOp>(entry_op)
                            as *const OperationT<WordBinopDeoptOnOverflowOp>,
                        op as *const OperationT<WordBinopDeoptOnOverflowOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_atomic_rmw_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_10::<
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
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_atomic_word32_pair_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_5::<TupleAtomicWord32PairOpKind>(
                        Operation::cast::<AtomicWord32PairOp>(entry_op) as *const OperationT<AtomicWord32PairOp>,
                        op as *const OperationT<AtomicWord32PairOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                        Operation::cast::<CheckTurboshaftTypeOfOp>(entry_op)
                            as *const OperationT<CheckTurboshaftTypeOfOp>,
                        op as *const OperationT<CheckTurboshaftTypeOfOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_checked_closure_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t::<TupleHandle<Handle<FeedbackCell>>>(
                        Operation::cast::<CheckedClosureOp>(entry_op) as *const OperationT<CheckedClosureOp>,
                        op as *const OperationT<CheckedClosureOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_compare_maps_op<T: Copy>(
        this: *mut Self,
        op: *const CompareMapsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_compare_maps_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<CompareMapsOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::equals_for_gvn_operation_t_3::<TupleMapRef>(
                        Operation::cast::<CompareMapsOp>(entry_op) as *const OperationT<CompareMapsOp>,
                        op as *const OperationT<CompareMapsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_4<Op: Copy, T: Copy, U: Copy, const N: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: Effects + Options_4<LoadOpKind, T, i32>,
        FastHashTuple<tuple<LoadOpKind, T, i32>>: Impl<LoadOpKind, T, i32>,
        OperationT<Op>: Opcode_8,
        FixedArityOperationT<2, Op>: InputCount_2,
        U: OutputGraph + CurrentBlock,
        Self: Asm<U>,
        *const tuple<LoadOpKind, T, i32>: OptionsTupleEqualsChangeOrDeoptOpKind,
    {
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_8::<_, T>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<N>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<U as CurrentBlock>::current_block(<Self as Asm<U>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Op>::equals_for_gvn_operation_t_4::<LoadOpKind, T, i32>(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash =
            Self::compute_hash_3::<PrepareForLoopOp, TupleFeedbackSource, FeedbackSource>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn::<TupleFeedbackSource>(
                        Operation::cast::<PrepareForLoopOp>(entry_op) as *const OperationT<PrepareForLoopOp>,
                        op as *const OperationT<PrepareForLoopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_stack_slot_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_11::<i32, bool>(
                        Operation::cast::<StackSlotOp>(entry_op) as *const OperationT<StackSlotOp>,
                        op as *const OperationT<StackSlotOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_3::<TransitionElementsKindOp, TupleElementsTransition, ElementsTransition>(
            this,
            op,
            needs_epoch_check,
        );
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<TransitionElementsKindOp>::equals_for_gvn_transition_elements_kind_op(
                        Operation::cast::<TransitionElementsKindOp>(entry_op)
                            as *const OperationT<TransitionElementsKindOp>,
                        op as *const OperationT<TransitionElementsKindOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_trap_if_op<T: Copy>(
        this: *mut Self,
        op: *const TrapIfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_trap_if_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<TrapIfOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::equals_for_gvn_operation_t_5::<TupleBoolTrapId>(
                        Operation::cast::<TrapIfOp>(entry_op) as *const OperationT<TrapIfOp>,
                        op as *const OperationT<TrapIfOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_14::<
                        TryChangeOpKind,
                        FloatRepresentation,
                        WordRepresentation,
                    >(
                        Operation::cast::<TryChangeOp>(entry_op) as *const OperationT<TryChangeOp>,
                        op as *const OperationT<TryChangeOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_array_atomic_rmw_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_array_get_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                        Operation::cast::<ArrayGetOp>(entry_op) as *const OperationT<ArrayGetOp>,
                        op as *const OperationT<ArrayGetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_array_length_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_5::<TupleCheckForNull>(
                        Operation::cast::<ArrayLengthOp>(entry_op) as *const OperationT<ArrayLengthOp>,
                        op as *const OperationT<ArrayLengthOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                        Operation::cast::<ArraySetOp>(entry_op) as *const OperationT<ArraySetOp>,
                        op as *const OperationT<ArraySetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_assert_not_null_op<T: Copy>(
        this: *mut Self,
        op: *const AssertNotNullOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_assert_not_null_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<AssertNotNullOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::equals_for_gvn_operation_t_5::<TupleValueTypeTrapId>(
                        Operation::cast::<AssertNotNullOp>(entry_op) as *const OperationT<AssertNotNullOp>,
                        op as *const OperationT<AssertNotNullOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_debug_print_op<T: Copy>(
        this: *mut Self,
        op: *const DebugPrintOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_debug_print_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<{ OperationT::<DebugPrintOp>::OPCODE as u8 }>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::equals_for_gvn_operation_t_3::<TupleRegisterRepresentation>(
                        Operation::cast::<DebugPrintOp>(entry_op) as *const OperationT<DebugPrintOp>,
                        op as *const OperationT<DebugPrintOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_9<Op: Copy, T: Copy, U: Copy, const N: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: HasEffects + Options<tuple_1<*const T>>,
        OperationT<Op>: Opcode_9,
        FixedArityOperationT<2, Op>: InputCount_2,
        U: OutputGraph + CurrentBlock,
        Self: Asm<U>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_11::<_, T>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<N>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<U as CurrentBlock>::current_block(<Self as Asm<U>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Op>::equals_for_gvn_operation_t::<tuple_1<*const T>>(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_8<Op: Copy, const N: usize, T: Copy, const M: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: HasEffects + Options<TupleArray<array<u8, N>>>,
        OperationT<Op>: Opcode_10,
        FixedArityOperationT<0, Op>: InputCount_3,
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_10::<_, N>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op =
                    Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), (*entry).value)
                        as *const Operation;
                if Operation::is::<M>(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .eq(Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch == (*entry).epoch)
                    && OperationT::<Op>::equals_for_gvn_operation_t_20::<N>(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_simd128_lane_memory_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<Simd128LaneMemoryOp>::equals_for_gvn_simd128_lane_memory_op(
                        Operation::cast::<Simd128LaneMemoryOp>(entry_op) as *const OperationT<Simd128LaneMemoryOp>,
                        op as *const OperationT<Simd128LaneMemoryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_simd128_load_pair_deinterleave_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_9::<TupleLoadOpKind>(
                        Operation::cast::<Simd128LoadPairDeinterleaveOp>(entry_op)
                            as *const OperationT<Simd128LoadPairDeinterleaveOp>,
                        op as *const OperationT<Simd128LoadPairDeinterleaveOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_4::<Simd128ReplaceLaneOpKind, u8, u8>(
                        Operation::cast::<Simd128MoveLaneOp>(entry_op) as *const OperationT<Simd128MoveLaneOp>,
                        op as *const OperationT<Simd128MoveLaneOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_simd128_shuffle_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                        Operation::cast::<Simd128ShuffleOp>(entry_op) as *const OperationT<Simd128ShuffleOp>,
                        op as *const OperationT<Simd128ShuffleOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_10<Op: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: Effects + Options_7<T, U, V, W, X>,
        FastHashTuple<tuple_6<T, U, V, W, CheckForNull, X>>: ImplStructType<T, U, V, W, X>,
        OperationT<Op>: Opcode_11,
        Y: OutputGraph + CurrentBlock,
        Self: Asm<Y>,
        *const tuple_6<T, U, V, W, CheckForNull, X>: OptionsTupleEqualsStructType_2,
    {
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_12::<_, T, U, V, W, X>(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<Op>::equals_for_gvn_operation_t_21::<T, U, V, W, X>(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check_2(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_struct_set_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_wasm_allocate_struct_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn_operation_t_8::<TupleStructType>(
                        Operation::cast::<WasmAllocateStructOp>(entry_op) as *const OperationT<WasmAllocateStructOp>,
                        op as *const OperationT<WasmAllocateStructOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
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
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_wasm_ref_func_op(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::equals_for_gvn::<tuple_1_5>(
                        Operation::cast::<WasmRefFuncOp>(entry_op) as *const OperationT<WasmRefFuncOp>,
                        op as *const OperationT<WasmRefFuncOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    #[inline]
    pub unsafe fn find_11<Op: Copy, T: Copy, const N: u8>(
        this: *mut Self,
        op: *const Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next>
    where
        Op: HasEffects + Options<TupleWasmTypeCheckConfig>,
        OperationT<Op>: Opcode_12,
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let needs_epoch_check = Self::needs_epoch_check(this, op);
        let same_block_only = false;
        let hash = Self::compute_hash_13(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask;
        let mut i = start_index;
        loop {
            let entry = (*this).table.index(i);
            if ValueNumberingReducerEntry::is_empty(entry) {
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
                    && OperationT::<Op>::equals_for_gvn_operation_t_3::<TupleWasmTypeCheckConfig>(
                        Operation::cast::<Op>(entry_op) as *const OperationT<Op>,
                        op as *const OperationT<Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = Self::next_entry_index(this, i);
        }
    }

    /// Remove all of the Entries of the current depth.
    #[inline]
    pub unsafe fn clear_current_depth_entries(this: *mut Self) {
        let mut entry = *ZoneVector::back_mut(&raw mut (*this).depths_heads);
        while !entry.is_null() {
            (*entry).hash = 0;
            let next_entry = (*entry).depth_neighboring_entry;
            (*entry).depth_neighboring_entry = ptr::null_mut();
            entry = next_entry;
            (*this).entry_count = (*this).entry_count.wrapping_sub(1);
        }
        ZoneVector::pop_back(&raw mut (*this).depths_heads);
        ZoneVector::pop_back(&raw mut (*this).dominator_path);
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
        while depth_idx < ZoneVector::size(&raw const (*this).depths_heads) {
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
            let mut entry = *ZoneVector::index_mut(&raw mut (*this).depths_heads, depth_idx);
            *ZoneVector::index_mut(&raw mut (*this).depths_heads, depth_idx) = ptr::null_mut();
            while !entry.is_null() {
                let mut i = (*entry).hash & mask;
                loop {
                    if (*new_table.index(i)).hash == 0 {
                        ValueNumberingReducerEntry::assign(new_table.index(i), entry);
                        let next_entry = (*entry).depth_neighboring_entry;
                        (*new_table.index(i)).depth_neighboring_entry =
                            *ZoneVector::index_mut(&raw mut (*this).depths_heads, depth_idx);
                        *ZoneVector::index_mut(&raw mut (*this).depths_heads, depth_idx) = new_table.index(i);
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
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_arguments_length_op(
        this: *mut Self,
        op: *const ArgumentsLengthOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT::<ArgumentsLengthOp>::hash_value_arguments_length_op(op as *const OperationT<ArgumentsLengthOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_change_or_deopt_op(
        this: *mut Self,
        op: *const ChangeOrDeoptOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT::<ChangeOrDeoptOp>::hash_value_change_or_deopt_op(op as *const OperationT<ChangeOrDeoptOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_check_homomorphic_op(
        this: *mut Self,
        op: *const CheckHomomorphicOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<CheckHomomorphicOp>::hash_value_check_homomorphic_op(
            op as *const OperationT<CheckHomomorphicOp>,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_check_maps_op(
        this: *mut Self,
        op: *const CheckMapsOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<CheckMapsOp>::hash_value_check_maps_op(op as *const OperationT<CheckMapsOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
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
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_convert_js_primitive_to_untagged_or_deopt_op(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::hash_value_convert_js_primitive_to_untagged_or_deopt_op(op as *const OperationT<ConvertJSPrimitiveToUntaggedOrDeoptOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_convert_word_to_smi_or_deopt_op(
        this: *mut Self,
        op: *const ConvertWordToSmiOrDeoptOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<ConvertWordToSmiOrDeoptOp>::hash_value_convert_word_to_smi_or_deopt_op(
            op as *const OperationT<ConvertWordToSmiOrDeoptOp>,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_6<Op: Copy>(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize
    where
        OperationT<Op>: Opcode_4,
        FixedArityOperationT<0, Op>: InputCount_3,
        Op: Options_2,
    {
        let mut hash = OperationT::<Op>::hash_value_4(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_2<Op: Copy>(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize
    where
        Op: HashValue_2,
    {
        let mut hash = <Op as HashValue_2>::hash_value(op);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_4<Op: Copy>(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize
    where
        OperationT<Op>: Opcode_3,
        FixedArityOperationT<2, Op>: InputCount_2,
        Op: Options_2,
    {
        let mut hash = OperationT::<Op>::hash_value_3(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_js_stack_check_op(
        this: *mut Self,
        op: *const JSStackCheckOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT::<JSStackCheckOp>::hash_value_js_stack_check_op(op as *const OperationT<JSStackCheckOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_7<Op: Copy>(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize
    where
        OperationT<Op>: Opcode_2,
        FixedArityOperationT<1, Op>: InputCount,
        Op: Options_2,
    {
        let mut hash = OperationT::<Op>::hash_value_6(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_load_op(this: *mut Self, op: *const LoadOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT::<LoadOp>::hash_value_load_op(op as *const OperationT<LoadOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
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
        let mut hash = OperationT::hash_value_15(op as *const OperationT<MakeTupleOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_maybe_grow_fast_elements_op(
        this: *mut Self,
        op: *const MaybeGrowFastElementsOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<MaybeGrowFastElementsOp>::hash_value_maybe_grow_fast_elements_op(
            op as *const OperationT<MaybeGrowFastElementsOp>,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_new_arguments_elements_op(
        this: *mut Self,
        op: *const NewArgumentsElementsOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<NewArgumentsElementsOp>::hash_value_new_arguments_elements_op(
            op as *const OperationT<NewArgumentsElementsOp>,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_5<Op: Copy>(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize
    where
        OperationT<Op>: Opcode_5,
        FixedArityOperationT<3, Op>: InputCount_4,
        Op: Options_2,
    {
        let mut hash = OperationT::<Op>::hash_value_5(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_osr_value_op(this: *mut Self, op: *const OsrValueOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT::<OsrValueOp>::hash_value_osr_value_op(op as *const OperationT<OsrValueOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_parameter_op(this: *mut Self, op: *const ParameterOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT::<ParameterOp>::hash_value_parameter_op(op as *const OperationT<ParameterOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_9<Op: Copy, T: Copy>(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize
    where
        OperationT<Op>: Opcode_7,
        FixedArityOperationT<1, Op>: InputCount,
        Op: Options<tuple_1<*const T>>,
    {
        let mut hash = OperationT::<Op>::hash_value_7::<T>(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_store_op(this: *mut Self, op: *const StoreOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT::<StoreOp>::hash_value_store_op(op as *const OperationT<StoreOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_transition_and_store_array_element_op(
        this: *mut Self,
        op: *const TransitionAndStoreArrayElementOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<TransitionAndStoreArrayElementOp>::hash_value_transition_and_store_array_element_op(
            op as *const OperationT<TransitionAndStoreArrayElementOp>,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_transition_elements_kind_or_check_map_op(
        this: *mut Self,
        op: *const TransitionElementsKindOrCheckMapOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT::<TransitionElementsKindOrCheckMapOp>::hash_value_transition_elements_kind_or_check_map_op(
                op as *const OperationT<TransitionElementsKindOrCheckMapOp>,
            );
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_truncate_js_primitive_to_word32_or_deopt_op(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToWord32OrDeoptOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::hash_value_truncate_js_primitive_to_word32_or_deopt_op(
                op as *const OperationT<TruncateJSPrimitiveToWord32OrDeoptOp>,
            );
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_word_binop_deopt_on_overflow_op(
        this: *mut Self,
        op: *const WordBinopDeoptOnOverflowOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<WordBinopDeoptOnOverflowOp>::hash_value_word_binop_deopt_on_overflow_op(
            op as *const OperationT<WordBinopDeoptOnOverflowOp>,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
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
        let mut hash = OperationT::hash_value_2(op as *const OperationT<PhiOp>);
        hash = fast_hash_combine_with_value_usize::<_, FastHashBlockIndex>(
            Block::index(<T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this))),
            hash,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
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
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_atomic_word32_pair_op(
        this: *mut Self,
        op: *const AtomicWord32PairOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<AtomicWord32PairOp>::hash_value_atomic_word32_pair_op(
            op as *const OperationT<AtomicWord32PairOp>,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_checked_closure_op(
        this: *mut Self,
        op: *const CheckedClosureOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT::<CheckedClosureOp>::hash_value_checked_closure_op(op as *const OperationT<CheckedClosureOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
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
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_8<Op: Copy, T: Copy>(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize
    where
        FastHashTuple<tuple<LoadOpKind, T, i32>>: Impl<LoadOpKind, T, i32>,
        OperationT<Op>: Opcode_8,
        FixedArityOperationT<2, Op>: InputCount_2,
        Op: Options_4<LoadOpKind, T, i32>,
    {
        let mut hash = OperationT::<Op>::hash_value_8::<T>(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_3<Op: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        op: *const Op,
        needs_epoch_check: bool,
    ) -> usize
    where
        hash<U>: Call<*const U, ()>,
        *const T: GetOperation<*const U, U>,
        OperationT<Op>: Opcode_14,
        FixedArityOperationT<1, Op>: InputCount,
        Op: Options<T>,
    {
        let mut hash = OperationT::<Op>::hash_value_16::<T, U>(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_stack_slot_op(
        this: *mut Self,
        op: *const StackSlotOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<StackSlotOp>::hash_value_stack_slot_op(op as *const OperationT<StackSlotOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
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
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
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
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_array_get_op(this: *mut Self, op: *const ArrayGetOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT::<ArrayGetOp>::hash_value_array_get_op(op as *const OperationT<ArrayGetOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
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
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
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
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_debug_print_op(
        this: *mut Self,
        op: *const DebugPrintOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::hash_value_2(op as *const OperationT<DebugPrintOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_11<Op: Copy, T: Copy>(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize
    where
        OperationT<Op>: Opcode_9,
        FixedArityOperationT<2, Op>: InputCount_2,
        Op: Options<tuple_1<*const T>>,
    {
        let mut hash = OperationT::<Op>::hash_value_13::<T>(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_10<Op: Copy, const N: usize>(
        this: *mut Self,
        op: *const Op,
        needs_epoch_check: bool,
    ) -> usize
    where
        OperationT<Op>: Opcode_10,
        FixedArityOperationT<0, Op>: InputCount_3,
        Op: Options<TupleArray<array<u8, N>>>,
    {
        let mut hash = OperationT::<Op>::hash_value_17::<N>(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_simd128_lane_memory_op(
        this: *mut Self,
        op: *const Simd128LaneMemoryOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<Simd128LaneMemoryOp>::hash_value_simd128_lane_memory_op(
            op as *const OperationT<Simd128LaneMemoryOp>,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_simd128_load_pair_deinterleave_op(
        this: *mut Self,
        op: *const Simd128LoadPairDeinterleaveOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<Simd128LoadPairDeinterleaveOp>::hash_value_simd128_load_pair_deinterleave_op(
            op as *const OperationT<Simd128LoadPairDeinterleaveOp>,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_simd128_shuffle_op(
        this: *mut Self,
        op: *const Simd128ShuffleOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT::<Simd128ShuffleOp>::hash_value_simd128_shuffle_op(op as *const OperationT<Simd128ShuffleOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_12<Op: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        op: *const Op,
        needs_epoch_check: bool,
    ) -> usize
    where
        FastHashTuple<tuple_6<T, U, V, W, CheckForNull, X>>: ImplStructType<T, U, V, W, X>,
        OperationT<Op>: Opcode_11,
        Op: Options_7<T, U, V, W, X>,
    {
        let mut hash = OperationT::<Op>::hash_value_20::<T, U, V, W, X>(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_struct_set_op(
        this: *mut Self,
        op: *const StructSetOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<StructSetOp>::hash_value_struct_set_op(op as *const OperationT<StructSetOp>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_wasm_allocate_struct_op(
        this: *mut Self,
        op: *const WasmAllocateStructOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<WasmAllocateStructOp>::hash_value_wasm_allocate_struct_op(
            op as *const OperationT<WasmAllocateStructOp>,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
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
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn compute_hash_13<Op: Copy>(this: *mut Self, op: *const Op, needs_epoch_check: bool) -> usize
    where
        OperationT<Op>: Opcode_12,
        Op: Options<TupleWasmTypeCheckConfig>,
    {
        let mut hash = OperationT::<Op>::hash_value_21(op as *const OperationT<Op>);
        if needs_epoch_check {
            hash = fast_hash_combine_with_value_i32_i32_usize((*this).current_epoch, hash);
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
    pub _of: PhantomData<Next>,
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
            depth_neighboring_entry: ptr::null_mut(),
            epoch: MAX_EPOCH,
            _of: PhantomData,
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
        let result = ReducerBase::reduce_fast_api_call::<
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
        >(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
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
    pub unsafe fn reduce_simd128_shift_simd128(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Word32>,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        let next_index =
            Graph::next_operation_index(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_shift(
            this as *mut GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd128ShiftOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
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
        let result = GraphEmitter::reduce_simd128_splat(
            this as *mut GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128SplatOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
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
            ReducerBase::reduce_switch::<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(
                this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                V::from_op_index(args),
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
            UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_branch_type_inference_reducer(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                args,
                args_2,
                args_3,
                args_4,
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
        let result = UniformReducerAdapter::reduce_catch_block_begin::<
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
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
        // DCHECK_EQ(next_index, result);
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
            V::from_op_index(args),
            V::from_op_index(args_2),
            args_3,
            args_4,
        )
        .base;
        Self::update_epoch::<ComparisonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ComparisonOp,
            AssemblerAssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_constant_assembler(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_constant_op::<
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
        let result = UniformReducerAdapter::reduce_fast_api_call::<
            _,
            _,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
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
            V::from_op_index(args),
            V::from_op_index(args_2),
            args_3,
            args_4,
        )
        .base;
        Self::update_epoch::<FloatBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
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
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_generic_binop_type_inference_reducer(this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, args, args_2, args_3, args_4, args_5, args_6);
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
        let result =
            UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_generic_unop_type_inference_reducer(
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
        let result =
            UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_goto_type_inference_reducer(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                args,
                args_2,
            );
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
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_load_dictionary_field_type_inference_reducer(this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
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
            V::from_op_index(args),
            V::from_op_index(args_2),
            args_3,
            args_4,
        );
        Self::update_epoch::<OverflowCheckedBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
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
        // DCHECK_EQ(next_index, result);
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
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_string_locale_compare_intl_type_inference_reducer(this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, args, args_2, args_3, args_4, args_5, args_6, args_7);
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
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_string_to_case_intl_type_inference_reducer(this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, args, args_2, args_3, args_4, args_5);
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
            UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_switch_type_inference_reducer(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                args,
                args_2,
                args_3,
                args_4,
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
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_to_number_or_numeric_type_inference_reducer(this as *mut UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, args, args_2, args_3, args_4, args_5);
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
            V::from_op_index(args),
            V::from_op_index(args_2),
            args_3,
            args_4,
        )
        .base;
        Self::update_epoch::<WordBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            WordBinopOp,
            AssemblerAssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) {
        Self::record_old_epoch_and_set_new(this, block);
        TypeInferenceReducer::bind::<AssemblerAssertTypesReducer>(
            this as *mut TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            block,
        );
        Self::reset_to_block(this, block);
        ZoneVector::push_back_copy(&raw mut (*this).dominator_path, &raw const block);
        ZoneVector::push_back(
            &raw mut (*this).depths_heads,
            &mut ptr::null_mut::<
                ValueNumberingReducerEntry<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            >(),
        );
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
            index::V::from_op_index(args),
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
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Phi<W, X, Y>,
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
    pub unsafe fn reduce_comparison<Args3: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: index::V<V>,
        args_2: index::V<V>,
        args_3: ComparisonOpKind,
        args_4: Args3,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        Graph: AddShadowyOpIndex<ShadowyOpIndex, ComparisonOpKind, Args3, ComparisonOp, 0, ()>,
        W: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = GraphEmitter::<StackBottom<T, U>>::reduce_comparison_2::<Args3, V, W>(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<ComparisonOp, T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_constant<Args1: Copy, V: Copy>(this: *mut Self, args: ConstantOpKind, args_2: Args1) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        ConstantOpStorage: operations::New<Args1>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = GraphEmitter::<StackBottom<T, U>>::reduce_constant_3::<Args1, V>(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
        );
        Self::update_epoch::<ConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_constant_op::<T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_constant_constant_op_storage<V: Copy>(
        this: *mut Self,
        args: ConstantOpKind,
        args_2: ConstantOpStorage,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        V: GetSourcePositionFor,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = GraphEmitter::<StackBottom<T, U>>::reduce_constant_2::<V>(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
        );
        Self::update_epoch::<ConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_constant_op::<T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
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
        // DCHECK_EQ(next_index, result);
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
        // DCHECK_EQ(next_index, result);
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
        GraphEmitter<StackBottom<T, U>>: ReduceProjection<Args0, V, (), (), ()>,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <GraphEmitter<StackBottom<T, U>> as ReduceProjection<Args0, V, (), (), ()>>::reduce_projection(
            this as *mut GraphEmitter<StackBottom<T, U>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ProjectionOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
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
        // DCHECK_EQ(next_index, result);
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
            args_3.to_vector(),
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
        // DCHECK_EQ(next_index, result);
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
        // DCHECK_EQ(next_index, result);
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
            index::V::from_op_index(args_2),
            args_3,
            args_4.to_vector(),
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
        // DCHECK_EQ(next_index, result);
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
        // DCHECK_EQ(next_index, result);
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<WordBinopOp, T, ReducerBase<GraphEmitter<StackBottom<T, U>>>>(this, result)
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) {
        Self::record_old_epoch_and_set_new(this, block);
        Self::reset_to_block(this, block);
        ZoneVector::push_back_copy(&raw mut (*this).dominator_path, &raw const block);
        ZoneVector::push_back(
            &raw mut (*this).depths_heads,
            &mut ptr::null_mut::<
                ValueNumberingReducerEntry<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn will_gvn_op(this: *mut Self, op: *const ComparisonOp) -> bool
    where
        T: OutputGraph + CurrentBlock,
        Self: Asm<T>,
    {
        let entry = Self::find_3::<ComparisonOp, T, { OperationT::<ComparisonOp>::OPCODE as u8 }, TupleComparisonOpKind>(
            this,
            op,
            ptr::null_mut(),
        );
        !ValueNumberingReducerEntry::is_empty(entry)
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
        ReduceCallContinuation<AssemblerOpInterfaceAssertTypesReducer>: ReduceWith5Args<
                V<CallTarget>,
                OptionalV<LazyFrameState>,
                Args2,
                *const TSCallDescriptor,
                OpEffects,
                V<Any>,
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        let next_index =
            Graph::next_operation_index(AssemblerAssertTypesReducer::output_graph(ValueNumberingReducer::<
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >::asm(this)));
        let result = UniformReducerAdapter::<AssemblerOpInterfaceAssertTypesReducer>::reduce_call_4::<Args2>(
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
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_constant_op::<
            AssemblerAssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(this, result)
    }
}

pub const MAX_EPOCH: i32 = i32::MAX;

rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer> as Asm<AssemblerTurbolevEarlyLoweringReducer>: asm(this: *mut Self) -> *mut AssemblerTurbolevEarlyLoweringReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer> as Asm<AssemblerSimplifiedOptimizationReducer>: asm(this: *mut Self) -> *mut AssemblerSimplifiedOptimizationReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer> as Asm<AssemblerBlockInstrumentationReducer>: asm(this: *mut Self) -> *mut AssemblerBlockInstrumentationReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer> as Asm<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>: asm(this: *mut Self) -> *mut AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer> as Asm<AssemblerIfElseCascadeToSwitchReducer>: asm(this: *mut Self) -> *mut AssemblerIfElseCascadeToSwitchReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer> as Asm<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>: asm(this: *mut Self) -> *mut AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer> as Asm<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>: asm(this: *mut Self) -> *mut AssemblerLateEscapeAnalysisReducerValueNumberingReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer> as Asm<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>: asm(this: *mut Self) -> *mut AssemblerLateLoadEliminationReducerMachineOptimizationReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer> as Asm<AssemblerLoopOptimizationReducer>: asm(this: *mut Self) -> *mut AssemblerLoopOptimizationReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer> as Asm<AssemblerLoopPeelingReducerMachineOptimizationReducer>: asm(this: *mut Self) -> *mut AssemblerLoopPeelingReducerMachineOptimizationReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer> as Asm<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>: asm(this: *mut Self) -> *mut AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer> as Asm<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>: asm(this: *mut Self) -> *mut AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer> as Asm<AssemblerMachineOptimizationReducerBranchEliminationReducer>: asm(this: *mut Self) -> *mut AssemblerMachineOptimizationReducerBranchEliminationReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer> as Asm<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>: asm(this: *mut Self) -> *mut AssemblerMachineOptimizationReducerMemoryOptimizationReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer> as Asm<AssemblerMachineOptimizationReducerValueNumberingReducer>: asm(this: *mut Self) -> *mut AssemblerMachineOptimizationReducerValueNumberingReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer> as Asm<AssemblerMaglevAssertTypesReducer>: asm(this: *mut Self) -> *mut AssemblerMaglevAssertTypesReducer = Self::asm);
#[cfg(feature = "unittests")]
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as Asm<AssemblerValueNumberingReducer>: asm(this: *mut Self) -> *mut AssemblerValueNumberingReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer> as Asm<AssemblerWasmInJSInliningReducer>: asm(this: *mut Self) -> *mut AssemblerWasmInJSInliningReducer = Self::asm);
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer> as Asm<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>: asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer = Self::asm);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as Asm<AssemblerAssertTypesReducer>: asm(this: *mut Self) -> *mut AssemblerAssertTypesReducer = Self::asm);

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
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Phi<W, X, Y>,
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
    Graph: AddShadowyOpIndex<ShadowyOpIndex, ComparisonOpKind, Args3, ComparisonOp, 0, ()>,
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
            Args3,
            V,
            W,
        >(this, args, args_2, args_3, args_4)
    }
}

impl<Args1: Copy, T: Copy, U: Copy, V: Copy> ReduceConstant<Args1, V>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    ConstantOpStorage: operations::New<Args1>,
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

impl<T: Copy, U: Copy, V: Copy> ReduceGotoWithArgs_2<V>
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
    GraphEmitter<StackBottom<T, U>>: ReduceProjection<Args0, V, (), (), ()>,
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

rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer> as ReduceFastApiCall<V<Object>, ConstVector<OpIndex>, ()>: reduce_fast_api_call(this: *mut Self, args: V<LazyFrameState>, args_2: V<Object>, args_3: V<Context>, args_4: ConstVector<OpIndex>, args_5: *const FastApiCallParameters, args_6: ConstVector<RegisterRepresentation>) -> OpIndex = Self::reduce_fast_api_call_object);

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

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ReduceSimd128Shift_2<OpIndex, OpIndex, T, U, V, W, X>
    for ValueNumberingReducer<Next>
where
    T: OutputGraph + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    U: ReduceSimd128Shift<OpIndex, OpIndex, V, (), (), (), X, (), (), ()>,
    W: RemoveLast,
{
    #[inline(always)]
    unsafe fn reduce_simd128_shift(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        ValueNumberingReducer::<Next>::reduce_simd128_shift::<T, U, V, W, X>(this, args, args_2, args_3)
    }
}

rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer> as ReduceSimd128Shift_2<V<Simd128>, V<Word32>, (), (), (), (), ()>: reduce_simd128_shift(this: *mut Self, args: V<Simd128>, args_2: V<Word32>, args_3: Simd128ShiftOpKind) -> OpIndex = Self::reduce_simd128_shift_simd128);

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ReduceSimd128Splat_2<OpIndex, T, U, V, W, X>
    for ValueNumberingReducer<Next>
where
    T: OutputGraph + PhaseZone + CurrentBlock,
    Self: Asm<T>,
    U: ReduceSimd128Splat<OpIndex, V, (), (), X, (), (), (), ()>,
    W: RemoveLast,
{
    #[inline(always)]
    unsafe fn reduce_simd128_splat(this: *mut Self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        ValueNumberingReducer::<Next>::reduce_simd128_splat::<T, U, V, W, X>(this, args, args_2)
    }
}

rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer> as ReduceSimd128Splat_2<V<Any>, (), (), (), (), ()>: reduce_simd128_splat(this: *mut Self, args: V<Any>, args_2: Simd128SplatOpKind) -> OpIndex = Self::reduce_simd128_splat_any);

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

rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer> as ReduceSwitch<OpIndex, ()>: reduce_switch(this: *mut Self, args: OpIndex, args_2: Vector<SwitchOpCase>, args_3: *mut Block, args_4: BranchHint) -> OpIndex = Self::reduce_switch_op_index);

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
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as ReduceFrameState_2<ConstVector<OpIndex>>: reduce_frame_state(this: *mut Self, args: ConstVector<OpIndex>, args_2: bool, args_3: *const FrameStateData) -> OpIndex = Self::reduce_frame_state_2);
#[cfg(feature = "unittests")]
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as ReduceFrameState_2<Vector<OpIndex>>: reduce_frame_state(this: *mut Self, args: Vector<OpIndex>, args_2: bool, args_3: *const FrameStateData) -> OpIndex = Self::reduce_frame_state_3);
#[cfg(feature = "unittests")]
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as ReduceMakeTuple_2<ConstVector<V<Any>>>: reduce_make_tuple(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex = Self::reduce_make_tuple_any);
#[cfg(feature = "unittests")]
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as ReduceMakeTuple_2<Vector<OpIndex>>: reduce_make_tuple(this: *mut Self, args: Vector<OpIndex>) -> OpIndex = Self::reduce_make_tuple_op_index);
#[cfg(feature = "unittests")]
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as ReduceRttCanon_2<OpIndex>: reduce_rtt_canon(this: *mut Self, args: OpIndex, args_2: ModuleTypeIndex) -> OpIndex = Self::reduce_rtt_canon_op_index);
#[cfg(feature = "unittests")]
rt::forward!(ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> as ReduceRttCanon_2<V<FixedArray>>: reduce_rtt_canon(this: *mut Self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex = Self::reduce_rtt_canon_fixed_array);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceBranch<V<Word32>, ()>: reduce_branch(this: *mut Self, args: V<Word32>, args_2: *mut Block, args_3: *mut Block, args_4: BranchHint) -> OpIndex = Self::reduce_branch);

impl<Args2: Copy> ReduceCall<Args2, ()>
    for ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>
where
    ReduceCallContinuation<AssemblerOpInterfaceAssertTypesReducer>: ReduceWith5Args<
            V<CallTarget>,
            OptionalV<LazyFrameState>,
            Args2,
            *const TSCallDescriptor,
            OpEffects,
            V<Any>,
            (),
            (),
            (),
            (),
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

rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceCatchBlockBegin_2<(), (), (), ()>: reduce_catch_block_begin(this: *mut Self) -> OpIndex = Self::reduce_catch_block_begin);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceCheckTurboshaftTypeOf<()>: reduce_check_turboshaft_type_of(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation, args_3: Type, args_4: bool) -> OpIndex = Self::reduce_check_turboshaft_type_of);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceComparison<OpIndex, RegisterRepresentation, ()>: reduce_comparison(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: ComparisonOpKind, args_4: RegisterRepresentation) -> OpIndex = Self::reduce_comparison);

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

rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceFastApiCall<OpIndex, Vector<OpIndex>, ()>: reduce_fast_api_call(this: *mut Self, args: V<LazyFrameState>, args_2: OpIndex, args_3: V<Context>, args_4: Vector<OpIndex>, args_5: *const FastApiCallParameters, args_6: ConstVector<RegisterRepresentation>) -> OpIndex = Self::reduce_fast_api_call);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceFloatBinop<OpIndex, ()>: reduce_float_binop(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: FloatBinopOpKind, args_4: FloatRepresentation) -> OpIndex = Self::reduce_float_binop);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as uniform_reducer_adapter::ReduceGenericBinop<OpIndex, OpIndex, OpIndex, (), ()>: reduce_generic_binop(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: GenericBinopOpKind, args_6: LazyDeoptOnThrow) -> OpIndex = Self::reduce_generic_binop);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as uniform_reducer_adapter::ReduceGenericUnop<OpIndex, OpIndex, OpIndex, (), ()>: reduce_generic_unop(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: GenericUnopOpKind, args_5: LazyDeoptOnThrow) -> OpIndex = Self::reduce_generic_unop);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceGotoWithArgs_2<()>: reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = Self::reduce_goto);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as uniform_reducer_adapter::ReduceLoadDictionaryField<OpIndex, OpIndex, OpIndex, OpIndex, ()>: reduce_load_dictionary_field(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: usize, args_6: NameRef, args_7: FeedbackSource, args_8: bool, args_9: LazyDeoptOnThrow) -> OpIndex = Self::reduce_load_dictionary_field);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceOverflowCheckedBinop<OpIndex, ()>: reduce_overflow_checked_binop(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OverflowCheckedBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_overflow_checked_binop);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceProjection_2<V<Any>, ()>: reduce_projection(this: *mut Self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex = Self::reduce_projection);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as uniform_reducer_adapter::ReduceStringLocaleCompareIntl<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, ()>: reduce_string_locale_compare_intl(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: OpIndex, args_6: OpIndex, args_7: LazyDeoptOnThrow) -> OpIndex = Self::reduce_string_locale_compare_intl);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as uniform_reducer_adapter::ReduceStringToCaseIntl<OpIndex, OpIndex, OpIndex, (), ()>: reduce_string_to_case_intl(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: StringToCaseIntlOpKind, args_5: LazyDeoptOnThrow) -> OpIndex = Self::reduce_string_to_case_intl);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceSwitch<V<Word32>, ()>: reduce_switch(this: *mut Self, args: V<Word32>, args_2: Vector<SwitchOpCase>, args_3: *mut Block, args_4: BranchHint) -> OpIndex = Self::reduce_switch);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as uniform_reducer_adapter::ReduceToNumberOrNumeric<OpIndex, OpIndex, OpIndex, (), ()>: reduce_to_number_or_numeric(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: ObjectConversion, args_5: LazyDeoptOnThrow) -> OpIndex = Self::reduce_to_number_or_numeric);
rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as ReduceWordBinopWithArgs<OpIndex, ()>: reduce_word_binop(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_word_binop);

pub trait Effects: Sized {
    unsafe fn effects(this: *const Self) -> OpEffects;
}

impl<T: Copy, U: Copy> Bind<(), (), (), (), (), (), (), (), (), (), ()>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, block: *mut Block) {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::bind(this, block)
    }
}

rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as Bind<(), (), (), (), (), (), (), (), (), (), ()>: bind(this: *mut Self, block: *mut Block) = Self::bind);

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

pub trait FindLoadTrustedPointerOp<Op, Next, T>: Sized {
    unsafe fn find(this: *mut Self, op: *const Op, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<Next>;
}

pub trait EqualsForGvn: Sized {
    unsafe fn equals_for_gvn(this: *const Self, other: *const Self) -> bool;
}

impl<T: Copy, U: Copy> Find<AllocateOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const AllocateOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<
            AllocateOp,
            U,
            { OperationT::<AllocateOp>::OPCODE as u8 },
            TupleAllocationType,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<ConvertJSPrimitiveToUntaggedOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<
            ConvertJSPrimitiveToUntaggedOp,
            U,
            { OperationT::<ConvertJSPrimitiveToUntaggedOp>::OPCODE as u8 },
            TupleUntaggedKind,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<FloatIsOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const FloatIsOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<FloatIsOp, U, { OperationT::<FloatIsOp>::OPCODE as u8 }, TupleNumericKind>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<FloatUnaryOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const FloatUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<
            FloatUnaryOp,
            U,
            { OperationT::<FloatUnaryOp>::OPCODE as u8 },
            TupleFloatUnaryOpKind,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<NewArrayOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const NewArrayOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<
            NewArrayOp,
            U,
            { OperationT::<NewArrayOp>::OPCODE as u8 },
            TupleNewArrayOpKind,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<ObjectIsOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const ObjectIsOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<
            ObjectIsOp,
            U,
            { OperationT::<ObjectIsOp>::OPCODE as u8 },
            TupleObjectIsOpKind,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<ProjectionOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ProjectionOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<
            ProjectionOp,
            U,
            { OperationT::<ProjectionOp>::OPCODE as u8 },
            TupleU16RegisterRepresentation,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<TruncateJSPrimitiveToUntaggedOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToUntaggedOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<
            TruncateJSPrimitiveToUntaggedOp,
            U,
            { OperationT::<TruncateJSPrimitiveToUntaggedOp>::OPCODE as u8 },
            TupleUntaggedKind_2,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<WordUnaryOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WordUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<
            WordUnaryOp,
            U,
            { OperationT::<WordUnaryOp>::OPCODE as u8 },
            TupleWordUnaryOpKind,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<ConvertOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const ConvertOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<ConvertOp, U, { OperationT::<ConvertOp>::OPCODE as u8 }, TupleConvertOpKind>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<ObjectIsNumericValueOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ObjectIsNumericValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<
            ObjectIsNumericValueOp,
            U,
            { OperationT::<ObjectIsNumericValueOp>::OPCODE as u8 },
            TupleNumericKind,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<OverflowCheckedUnaryOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const OverflowCheckedUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<
            OverflowCheckedUnaryOp,
            U,
            { OperationT::<OverflowCheckedUnaryOp>::OPCODE as u8 },
            TupleOverflowCheckedUnaryOpKind,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<Simd128ExtractLaneOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128ExtractLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<
            Simd128ExtractLaneOp,
            U,
            { OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 },
            TupleSimd128ExtractLaneOpKind,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<AnyConvertExternOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const AnyConvertExternOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_2::<
            AnyConvertExternOp,
            U,
            { OperationT::<AnyConvertExternOp>::OPCODE as u8 },
            TupleSharedFlag,
        >(this, op, hash_ret)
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

impl<T: Copy, U: Copy> Find<AssumeMapOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const AssumeMapOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<AssumeMapOp, U, { OperationT::<AssumeMapOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<BigIntBinopOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const BigIntBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<BigIntBinopOp, U, { OperationT::<BigIntBinopOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<BigIntComparisonOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const BigIntComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<BigIntComparisonOp, U, { OperationT::<BigIntComparisonOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<BigIntUnaryOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const BigIntUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<BigIntUnaryOp, U, { OperationT::<BigIntUnaryOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<CheckMaglevTypeOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const CheckMaglevTypeOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<CheckMaglevTypeOp, U, { OperationT::<CheckMaglevTypeOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<LoadDataViewElementOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const LoadDataViewElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<
            LoadDataViewElementOp,
            U,
            { OperationT::<LoadDataViewElementOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<LoadExternalPointerOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const LoadExternalPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<
            LoadExternalPointerOp,
            U,
            { OperationT::<LoadExternalPointerOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<LoadTypedElementOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const LoadTypedElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<LoadTypedElementOp, U, { OperationT::<LoadTypedElementOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<RttCanonOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const RttCanonOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<RttCanonOp, U, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<RuntimeAbortOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const RuntimeAbortOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<RuntimeAbortOp, U, { OperationT::<RuntimeAbortOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<StoreDataViewElementOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StoreDataViewElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<
            StoreDataViewElementOp,
            U,
            { OperationT::<StoreDataViewElementOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<StoreTypedElementOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StoreTypedElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<StoreTypedElementOp, U, { OperationT::<StoreTypedElementOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<StringAtOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const StringAtOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<StringAtOp, U, { OperationT::<StringAtOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<StringComparisonOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StringComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<StringComparisonOp, U, { OperationT::<StringComparisonOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<ConvertJSPrimitiveToObjectOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToObjectOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<
            ConvertJSPrimitiveToObjectOp,
            U,
            { OperationT::<ConvertJSPrimitiveToObjectOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<DoubleArrayMinMaxOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const DoubleArrayMinMaxOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<DoubleArrayMinMaxOp, U, { OperationT::<DoubleArrayMinMaxOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<FrameConstantOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const FrameConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<FrameConstantOp, U, { OperationT::<FrameConstantOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<MemoryBarrierOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const MemoryBarrierOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<MemoryBarrierOp, U, { OperationT::<MemoryBarrierOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<SameValueOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const SameValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<SameValueOp, U, { OperationT::<SameValueOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd128BinopOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd128BinopOp, U, { OperationT::<Simd128BinopOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd128ShiftOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128ShiftOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd128ShiftOp, U, { OperationT::<Simd128ShiftOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd128SplatOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128SplatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd128SplatOp, U, { OperationT::<Simd128SplatOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd128TernaryOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128TernaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd128TernaryOp, U, { OperationT::<Simd128TernaryOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd128TestOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128TestOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd128TestOp, U, { OperationT::<Simd128TestOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd128UnaryOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128UnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd128UnaryOp, U, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<StackPointerGreaterThanOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StackPointerGreaterThanOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<
            StackPointerGreaterThanOp,
            U,
            { OperationT::<StackPointerGreaterThanOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<TypedArrayLengthOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const TypedArrayLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<TypedArrayLengthOp, U, { OperationT::<TypedArrayLengthOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Word32PairBinopOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Word32PairBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Word32PairBinopOp, U, { OperationT::<Word32PairBinopOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<ExternConvertAnyOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ExternConvertAnyOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<ExternConvertAnyOp, U, { OperationT::<ExternConvertAnyOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<IsNullOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const IsNullOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<IsNullOp, U, { OperationT::<IsNullOp>::OPCODE as u8 }>(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<IsRootConstantOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const IsRootConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<IsRootConstantOp, U, { OperationT::<IsRootConstantOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<NullOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const NullOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<NullOp, U, { OperationT::<NullOp>::OPCODE as u8 }>(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<RootConstantOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const RootConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<RootConstantOp, U, { OperationT::<RootConstantOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd128ReduceOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128ReduceOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd128ReduceOp, U, { OperationT::<Simd128ReduceOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd256BinopOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd256BinopOp, U, { OperationT::<Simd256BinopOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd256Extract128LaneOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256Extract128LaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<
            Simd256Extract128LaneOp,
            U,
            { OperationT::<Simd256Extract128LaneOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<Simd256ShiftOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256ShiftOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd256ShiftOp, U, { OperationT::<Simd256ShiftOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd256ShufdOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256ShufdOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd256ShufdOp, U, { OperationT::<Simd256ShufdOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd256ShufpsOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256ShufpsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd256ShufpsOp, U, { OperationT::<Simd256ShufpsOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd256SplatOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256SplatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd256SplatOp, U, { OperationT::<Simd256SplatOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd256TernaryOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256TernaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd256TernaryOp, U, { OperationT::<Simd256TernaryOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd256UnaryOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256UnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd256UnaryOp, U, { OperationT::<Simd256UnaryOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd256UnpackOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256UnpackOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Simd256UnpackOp, U, { OperationT::<Simd256UnpackOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<WasmIncCoverageCounterOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WasmIncCoverageCounterOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<
            WasmIncCoverageCounterOp,
            U,
            { OperationT::<WasmIncCoverageCounterOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<WasmTypeAnnotationOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WasmTypeAnnotationOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<WasmTypeAnnotationOp, U, { OperationT::<WasmTypeAnnotationOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Word64AddSub128BinopOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Word64AddSub128BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<
            Word64AddSub128BinopOp,
            U,
            { OperationT::<Word64AddSub128BinopOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<Word64MulWideOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Word64MulWideOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find::<Word64MulWideOp, U, { OperationT::<Word64MulWideOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<ChangeOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const ChangeOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_5::<
            ChangeOp,
            U,
            { OperationT::<ChangeOp>::OPCODE as u8 },
            ChangeOpKind,
            ChangeOpAssumption,
            RegisterRepresentation,
            RegisterRepresentation,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<ConvertUntaggedToJSPrimitiveOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ConvertUntaggedToJSPrimitiveOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_5::<
            ConvertUntaggedToJSPrimitiveOp,
            U,
            { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 },
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
            RegisterRepresentation,
            ConvertUntaggedToJSPrimitiveOpInputInterpretation,
            CheckForMinusZeroMode,
        >(this, op, hash_ret)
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

impl<T: Copy, U: Copy> Find<ComparisonOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const ComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_3::<
            ComparisonOp,
            U,
            { OperationT::<ComparisonOp>::OPCODE as u8 },
            TupleComparisonOpKind,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<FloatBinopOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const FloatBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_3::<
            FloatBinopOp,
            U,
            { OperationT::<FloatBinopOp>::OPCODE as u8 },
            TupleFloatBinopOpKind,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<OverflowCheckedBinopOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const OverflowCheckedBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_3::<
            OverflowCheckedBinopOp,
            U,
            { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 },
            TupleOverflowCheckedBinopOpKind,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<ShiftOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const ShiftOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_3::<ShiftOp, U, { OperationT::<ShiftOp>::OPCODE as u8 }, TupleShiftOpKind>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<WordBinopOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WordBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_3::<
            WordBinopOp,
            U,
            { OperationT::<WordBinopOp>::OPCODE as u8 },
            TupleWordBinopOpKind,
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<Simd128ReplaceLaneOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128ReplaceLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_3::<
            Simd128ReplaceLaneOp,
            U,
            { OperationT::<Simd128ReplaceLaneOp>::OPCODE as u8 },
            TupleSimd128ReplaceLaneOpKind,
        >(this, op, hash_ret)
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

impl<T: Copy, U: Copy> FindLoadTrustedPointerOp<FindOrderedHashEntryOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const FindOrderedHashEntryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_6::<
            FindOrderedHashEntryOp,
            U,
            { OperationT::<FindOrderedHashEntryOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> FindLoadTrustedPointerOp<WasmStackCheckOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WasmStackCheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_6::<WasmStackCheckOp, U, { OperationT::<WasmStackCheckOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<Next: Copy, T: Copy> FindLoadTrustedPointerOp<JSStackCheckOp, Next, T> for ValueNumberingReducer<Next>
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

impl<Next: Copy, T: Copy> Find<PhiOp, Next, T> for ValueNumberingReducer<Next>
where
    T: CurrentBlock + OutputGraph,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const PhiOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_phi_op::<T>(this, op, hash_ret)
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

impl<T: Copy, U: Copy> Find<StaticAssertOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const StaticAssertOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_7::<StaticAssertOp, i8, U, { OperationT::<StaticAssertOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<GlobalGetOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const GlobalGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_7::<GlobalGetOp, WasmGlobal, U, { OperationT::<GlobalGetOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<Next: Copy, T: Copy> FindLoadTrustedPointerOp<StoreOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, op: *const StoreOp, hash_ret: *mut usize) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_store_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> FindLoadTrustedPointerOp<TaggedBitcastOp, Next, T> for ValueNumberingReducer<Next>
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

impl<Next: Copy, T: Copy> FindLoadTrustedPointerOp<AtomicRMWOp, Next, T> for ValueNumberingReducer<Next>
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

impl<Next: Copy, T: Copy> FindLoadTrustedPointerOp<AtomicWord32PairOp, Next, T> for ValueNumberingReducer<Next>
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

impl<Next: Copy, T: Copy> Find<CompareMapsOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const CompareMapsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_compare_maps_op::<T>(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> FindLoadTrustedPointerOp<LoadTrustedPointerOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const LoadTrustedPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_4::<
            LoadTrustedPointerOp,
            CppHeapPointerTagRange,
            U,
            { OperationT::<LoadTrustedPointerOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> FindLoadTrustedPointerOp<Simd128LoadTransformOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128LoadTransformOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_4::<
            Simd128LoadTransformOp,
            Simd128LoadTransformOpTransformKind,
            U,
            { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> FindLoadTrustedPointerOp<Simd256LoadTransformOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256LoadTransformOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_4::<
            Simd256LoadTransformOp,
            Simd256LoadTransformOpTransformKind,
            U,
            { OperationT::<Simd256LoadTransformOp>::OPCODE as u8 },
        >(this, op, hash_ret)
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

impl<Next: Copy, T: Copy> Find<TrapIfOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const TrapIfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_trap_if_op::<T>(this, op, hash_ret)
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

impl<Next: Copy, T: Copy> FindLoadTrustedPointerOp<ArrayAtomicRMWOp, Next, T> for ValueNumberingReducer<Next>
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

impl<Next: Copy, T: Copy> FindLoadTrustedPointerOp<ArrayGetOp, Next, T> for ValueNumberingReducer<Next>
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

impl<Next: Copy, T: Copy> FindLoadTrustedPointerOp<ArrayLengthOp, Next, T> for ValueNumberingReducer<Next>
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

impl<Next: Copy, T: Copy> FindLoadTrustedPointerOp<ArraySetOp, Next, T> for ValueNumberingReducer<Next>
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

impl<Next: Copy, T: Copy> Find<AssertNotNullOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const AssertNotNullOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_assert_not_null_op::<T>(this, op, hash_ret)
    }
}

impl<Next: Copy, T: Copy> Find<DebugPrintOp, Next, T> for ValueNumberingReducer<Next>
where
    T: OutputGraph + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const DebugPrintOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<Next> {
        ValueNumberingReducer::<Next>::find_debug_print_op::<T>(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<GlobalSetOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const GlobalSetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_9::<GlobalSetOp, WasmGlobal, U, { OperationT::<GlobalSetOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<WasmAllocateArrayOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const WasmAllocateArrayOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_9::<
            WasmAllocateArrayOp,
            ArrayType,
            U,
            { OperationT::<WasmAllocateArrayOp>::OPCODE as u8 },
        >(this, op, hash_ret)
    }
}

impl<T: Copy, U: Copy> Find<Simd128ConstantOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd128ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_8::<Simd128ConstantOp, 16, U, { OperationT::<Simd128ConstantOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<T: Copy, U: Copy> Find<Simd256ConstantOp, T, U> for ValueNumberingReducer<T>
where
    U: OutputGraph + CurrentBlock,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        op: *const Simd256ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducerEntry<T> {
        ValueNumberingReducer::<T>::find_8::<Simd256ConstantOp, 32, U, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}

impl<Next: Copy, T: Copy> FindLoadTrustedPointerOp<Simd128LaneMemoryOp, Next, T> for ValueNumberingReducer<Next>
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

impl<Next: Copy, T: Copy> FindLoadTrustedPointerOp<Simd128LoadPairDeinterleaveOp, Next, T>
    for ValueNumberingReducer<Next>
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

impl<T: Copy, U: Copy> FindLoadTrustedPointerOp<StructAtomicRMWOp, T, U> for ValueNumberingReducer<T>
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
        ValueNumberingReducer::<T>::find_10::<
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

impl<T: Copy, U: Copy> FindLoadTrustedPointerOp<StructGetOp, T, U> for ValueNumberingReducer<T>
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
        ValueNumberingReducer::<T>::find_10::<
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

impl<Next: Copy, T: Copy> FindLoadTrustedPointerOp<StructSetOp, Next, T> for ValueNumberingReducer<Next>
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
        ValueNumberingReducer::<T>::find_11::<WasmTypeCastOp, U, { OperationT::<WasmTypeCastOp>::OPCODE as u8 }>(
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
        ValueNumberingReducer::<T>::find_11::<WasmTypeCheckOp, U, { OperationT::<WasmTypeCheckOp>::OPCODE as u8 }>(
            this, op, hash_ret,
        )
    }
}
