// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/uniform-reducer-adapter.h

use crate::include::v8_internal::TagRange;
use crate::lib::array::array;
use crate::lib::optional::optional;
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::template_meta_programming::list::list1;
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
use crate::src::compiler::simplified_operator::{
    CheckMapsFlag, ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducerDeadCodeEliminationReducer,
    EmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    EmitProjectionReducerLoadStoreSimplificationReducerEmitProjectionReducer,
    EmitProjectionReducerMachineLoweringReducer, EmitProjectionReducerVariableReducer,
};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, EagerFrameState, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, UntaggedUnionWord64, V, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArgumentsLengthOpKind, ArrayAtomicRMWOp,
    ArrayGetOp, ArrayLengthOp, ArraySetOp, ArraySetOpKind, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicRMWOpBinOp,
    AtomicWord32PairOp, AtomicWord32PairOpKind, BigIntBinopOp, BigIntBinopOpKind, BigIntComparisonOp,
    BigIntComparisonOpKind, BigIntUnaryOp, BigIntUnaryOpKind, BitcastWord32PairToFloat64Op, CallOp, CatchBlockBeginOp,
    ChangeOp, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOp, ChangeOrDeoptOpKind, CheckEqualsInternalizedStringOp,
    CheckExceptionOp, CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp, CheckTurboshaftTypeOfOp, CheckedClosureOp,
    CommentOp, CompareMapsOp, ComparisonOp, ComparisonOpKind, ConstantOp, ConstantOpKind, ConstantOpStorage,
    ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOp,
    ConvertOpKind, ConvertUntaggedToJSPrimitiveOp, ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, ConvertWordToSmiOrDeoptOp,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DeadOp, DebugBreakOp, DebugPrintOp, DeoptimizeIfOp, DeoptimizeOp,
    DidntThrowOp, DoubleArrayMinMaxOp, DoubleArrayMinMaxOpKind, EnsureWritableFastElementsOp, ExternConvertAnyOp,
    FastApiCallOp, FastApiCallParameters, FindOrderedHashEntryOp, FindOrderedHashEntryOpKind, Float64SameValueOp,
    FloatBinopOp, FloatBinopOpKind, FloatIsOp, FloatUnaryOp, FloatUnaryOpKind, FrameConstantOp, FrameConstantOpKind,
    FrameStateOp, GenericBinopOp, GenericBinopOpKind, GenericUnopOp, GenericUnopOpKind,
    GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, IsNullOp, IsRootConstantOp, JSStackCheckOp,
    JSStackCheckOpKind, LaneKind, LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp,
    LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOpKind, LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp,
    LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp,
    MemoryBarrierOp, MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp, NewArrayOp, NewArrayOpKind, NewConsStringOp,
    NullOp, NumericKind, ObjectIsNumericValueOp, ObjectIsOp, ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects,
    OperationT, OsrValueOp, OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, OverflowCheckedUnaryOp,
    OverflowCheckedUnaryOpKind, ParameterOp, PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp,
    ProjectionOp, RetainOp, ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SameValueOpMode,
    SelectOp, SelectOpImplementation, SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, ShiftOpKind,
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
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, UniformReducerAdapterDeadCodeEliminationReducer,
    UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    UniformReducerAdapterLoadStoreSimplificationReducerEmitProjectionReducer,
    UniformReducerAdapterMachineLoweringReducer, UniformReducerAdapterReduceAbortCSADcheckContinuation_2,
    UniformReducerAdapterReduceAllocateContinuation_2, UniformReducerAdapterReduceAnyConvertExternContinuation_2,
    UniformReducerAdapterReduceArgumentsLengthContinuation_2, UniformReducerAdapterReduceArrayAtomicRMWContinuation_2,
    UniformReducerAdapterReduceArrayGetContinuation_2, UniformReducerAdapterReduceArrayLengthContinuation_2,
    UniformReducerAdapterReduceArraySetContinuation_2, UniformReducerAdapterReduceAssertNotNullContinuation_2,
    UniformReducerAdapterReduceAssumeMapContinuation_2, UniformReducerAdapterReduceAtomicRMWContinuation_2,
    UniformReducerAdapterReduceAtomicWord32PairContinuation_2, UniformReducerAdapterReduceBigIntBinopContinuation_2,
    UniformReducerAdapterReduceBigIntComparisonContinuation_2, UniformReducerAdapterReduceBigIntUnaryContinuation_2,
    UniformReducerAdapterReduceBitcastWord32PairToFloat64Continuation_2,
    UniformReducerAdapterReduceBranchContinuation_2, UniformReducerAdapterReduceCallContinuation_2,
    UniformReducerAdapterReduceCatchBlockBeginContinuation_2, UniformReducerAdapterReduceChangeContinuation_2,
    UniformReducerAdapterReduceChangeOrDeoptContinuation_2,
    UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuation_2,
    UniformReducerAdapterReduceCheckExceptionContinuation_2, UniformReducerAdapterReduceCheckHomomorphicContinuation_2,
    UniformReducerAdapterReduceCheckMaglevTypeContinuation_2, UniformReducerAdapterReduceCheckMapsContinuation_2,
    UniformReducerAdapterReduceCheckTurboshaftTypeOfContinuation_2,
    UniformReducerAdapterReduceCheckedClosureContinuation_2, UniformReducerAdapterReduceCommentContinuation_2,
    UniformReducerAdapterReduceCompareMapsContinuation_2, UniformReducerAdapterReduceComparisonContinuation_2,
    UniformReducerAdapterReduceConstantContinuation_2, UniformReducerAdapterReduceConvertContinuation_2,
    UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuation_2,
    UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuation_2,
    UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2,
    UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuation_2,
    UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuation_2, UniformReducerAdapterReduceDeadContinuation_2,
    UniformReducerAdapterReduceDebugBreakContinuation_2, UniformReducerAdapterReduceDebugPrintContinuation_2,
    UniformReducerAdapterReduceDeoptimizeContinuation_2, UniformReducerAdapterReduceDeoptimizeIfContinuation_2,
    UniformReducerAdapterReduceDidntThrowContinuation_2, UniformReducerAdapterReduceDoubleArrayMinMaxContinuation_2,
    UniformReducerAdapterReduceEnsureWritableFastElementsContinuation_2,
    UniformReducerAdapterReduceExternConvertAnyContinuation_2, UniformReducerAdapterReduceFastApiCallContinuation_2,
    UniformReducerAdapterReduceFindOrderedHashEntryContinuation_2,
    UniformReducerAdapterReduceFloat64SameValueContinuation_2, UniformReducerAdapterReduceFloatBinopContinuation_2,
    UniformReducerAdapterReduceFloatIsContinuation_2, UniformReducerAdapterReduceFloatUnaryContinuation_2,
    UniformReducerAdapterReduceFrameConstantContinuation_2, UniformReducerAdapterReduceFrameStateContinuation_2,
    UniformReducerAdapterReduceGenericBinopContinuation_2, UniformReducerAdapterReduceGenericUnopContinuation_2,
    UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuation_2,
    UniformReducerAdapterReduceGlobalGetContinuation_2, UniformReducerAdapterReduceGlobalSetContinuation_2,
    UniformReducerAdapterReduceGotoContinuation_2, UniformReducerAdapterReduceIsNullContinuation_2,
    UniformReducerAdapterReduceIsRootConstantContinuation_2, UniformReducerAdapterReduceJSStackCheckContinuation_2,
    UniformReducerAdapterReduceLoadContinuation_2, UniformReducerAdapterReduceLoadDataViewElementContinuation_2,
    UniformReducerAdapterReduceLoadDictionaryFieldContinuation_2,
    UniformReducerAdapterReduceLoadExternalPointerContinuation_2,
    UniformReducerAdapterReduceLoadFieldByIndexContinuation_2, UniformReducerAdapterReduceLoadMessageContinuation_2,
    UniformReducerAdapterReduceLoadRootRegisterContinuation_2,
    UniformReducerAdapterReduceLoadStackArgumentContinuation_2,
    UniformReducerAdapterReduceLoadStackPointerContinuation_2,
    UniformReducerAdapterReduceLoadTrustedPointerContinuation_2,
    UniformReducerAdapterReduceLoadTypedElementContinuation_2,
    UniformReducerAdapterReduceMajorGCForCompilerTestingContinuation_2,
    UniformReducerAdapterReduceMakeTupleContinuation_2, UniformReducerAdapterReduceMaybeGrowFastElementsContinuation_2,
    UniformReducerAdapterReduceMemoryBarrierContinuation_2, UniformReducerAdapterReduceMemoryCopyContinuation_2,
    UniformReducerAdapterReduceMemoryFillContinuation_2, UniformReducerAdapterReduceNewArgumentsElementsContinuation_2,
    UniformReducerAdapterReduceNewArrayContinuation_2, UniformReducerAdapterReduceNewConsStringContinuation_2,
    UniformReducerAdapterReduceNullContinuation_2, UniformReducerAdapterReduceObjectIsContinuation_2,
    UniformReducerAdapterReduceObjectIsNumericValueContinuation_2, UniformReducerAdapterReduceOsrValueContinuation_2,
    UniformReducerAdapterReduceOverflowCheckedBinopContinuation_2,
    UniformReducerAdapterReduceOverflowCheckedUnaryContinuation_2, UniformReducerAdapterReduceParameterContinuation_2,
    UniformReducerAdapterReducePauseContinuation_2, UniformReducerAdapterReducePendingLoopPhiContinuation_2,
    UniformReducerAdapterReducePhiContinuation_2, UniformReducerAdapterReducePrepareForLoopContinuation_2,
    UniformReducerAdapterReduceProcessWasmArgumentContinuation_2, UniformReducerAdapterReduceProjectionContinuation_2,
    UniformReducerAdapterReduceRetainContinuation_2, UniformReducerAdapterReduceReturnContinuation_2,
    UniformReducerAdapterReduceRootConstantContinuation_2, UniformReducerAdapterReduceRttCanonContinuation_2,
    UniformReducerAdapterReduceRuntimeAbortContinuation_2, UniformReducerAdapterReduceSameValueContinuation_2,
    UniformReducerAdapterReduceSelectContinuation_2,
    UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuation_2,
    UniformReducerAdapterReduceSetStackPointerContinuation_2, UniformReducerAdapterReduceShiftContinuation_2,
    UniformReducerAdapterReduceSimd128BinopContinuation_2, UniformReducerAdapterReduceSimd128ConstantContinuation_2,
    UniformReducerAdapterReduceSimd128ExtractLaneContinuation_2,
    UniformReducerAdapterReduceSimd128LaneMemoryContinuation_2,
    UniformReducerAdapterReduceSimd128LoadPairDeinterleaveContinuation_2,
    UniformReducerAdapterReduceSimd128LoadTransformContinuation_2,
    UniformReducerAdapterReduceSimd128MoveLaneContinuation_2, UniformReducerAdapterReduceSimd128ReduceContinuation_2,
    UniformReducerAdapterReduceSimd128ReplaceLaneContinuation_2, UniformReducerAdapterReduceSimd128ShiftContinuation_2,
    UniformReducerAdapterReduceSimd128ShuffleContinuation_2, UniformReducerAdapterReduceSimd128SplatContinuation_2,
    UniformReducerAdapterReduceSimd128TernaryContinuation_2, UniformReducerAdapterReduceSimd128TestContinuation_2,
    UniformReducerAdapterReduceSimd128UnaryContinuation_2, UniformReducerAdapterReduceSimd256BinopContinuation_2,
    UniformReducerAdapterReduceSimd256ConstantContinuation_2,
    UniformReducerAdapterReduceSimd256Extract128LaneContinuation_2,
    UniformReducerAdapterReduceSimd256LoadTransformContinuation_2,
    UniformReducerAdapterReduceSimd256ShiftContinuation_2, UniformReducerAdapterReduceSimd256ShufdContinuation_2,
    UniformReducerAdapterReduceSimd256ShufpsContinuation_2, UniformReducerAdapterReduceSimd256SplatContinuation_2,
    UniformReducerAdapterReduceSimd256TernaryContinuation_2, UniformReducerAdapterReduceSimd256UnaryContinuation_2,
    UniformReducerAdapterReduceSimd256UnpackContinuation_2, UniformReducerAdapterReduceSimdPack128To256Continuation_2,
    UniformReducerAdapterReduceStackPointerGreaterThanContinuation_2,
    UniformReducerAdapterReduceStackSlotContinuation_2, UniformReducerAdapterReduceStaticAssertContinuation_2,
    UniformReducerAdapterReduceStoreContinuation_2, UniformReducerAdapterReduceStoreDataViewElementContinuation_2,
    UniformReducerAdapterReduceStoreMessageContinuation_2, UniformReducerAdapterReduceStoreTypedElementContinuation_2,
    UniformReducerAdapterReduceStringAsWtf16Continuation_2, UniformReducerAdapterReduceStringAtContinuation_2,
    UniformReducerAdapterReduceStringComparisonContinuation_2, UniformReducerAdapterReduceStringConcatContinuation_2,
    UniformReducerAdapterReduceStringFromCodePointAtContinuation_2,
    UniformReducerAdapterReduceStringIndexOfContinuation_2, UniformReducerAdapterReduceStringLengthContinuation_2,
    UniformReducerAdapterReduceStringLocaleCompareIntlContinuation_2,
    UniformReducerAdapterReduceStringOrOddballStrictEqualContinuation_2,
    UniformReducerAdapterReduceStringPrepareForGetCodeUnitContinuation_2,
    UniformReducerAdapterReduceStringSliceContinuation_2, UniformReducerAdapterReduceStringSubstringContinuation_2,
    UniformReducerAdapterReduceStringToCaseIntlContinuation_2,
    UniformReducerAdapterReduceStructAtomicRMWContinuation_2, UniformReducerAdapterReduceStructGetContinuation_2,
    UniformReducerAdapterReduceStructSetContinuation_2, UniformReducerAdapterReduceSwitchContinuation_2,
    UniformReducerAdapterReduceTaggedBitcastContinuation_2, UniformReducerAdapterReduceTailCallContinuation_2,
    UniformReducerAdapterReduceToNumberOrNumericContinuation_2,
    UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuation_2,
    UniformReducerAdapterReduceTransitionElementsKindContinuation_2,
    UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuation_2,
    UniformReducerAdapterReduceTrapIfContinuation_2,
    UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuation_2,
    UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2,
    UniformReducerAdapterReduceTryChangeContinuation_2, UniformReducerAdapterReduceTypedArrayLengthContinuation_2,
    UniformReducerAdapterReduceUnreachableContinuation_2, UniformReducerAdapterReduceWasmAllocateArrayContinuation_2,
    UniformReducerAdapterReduceWasmAllocateStructContinuation_2,
    UniformReducerAdapterReduceWasmFXArgBufferContinuation_2,
    UniformReducerAdapterReduceWasmIncCoverageCounterContinuation_2,
    UniformReducerAdapterReduceWasmRefFuncContinuation_2, UniformReducerAdapterReduceWasmStackCheckContinuation_2,
    UniformReducerAdapterReduceWasmTrapContinuation_2, UniformReducerAdapterReduceWasmTypeAnnotationContinuation_2,
    UniformReducerAdapterReduceWasmTypeCastContinuation_2, UniformReducerAdapterReduceWasmTypeCheckContinuation_2,
    UniformReducerAdapterReduceWeakCollectionGetContinuation_2,
    UniformReducerAdapterReduceWord32PairBinopContinuation_2, UniformReducerAdapterReduceWord64Add3Continuation_2,
    UniformReducerAdapterReduceWord64AddSub128BinopContinuation_2,
    UniformReducerAdapterReduceWord64MulWideContinuation_2, UniformReducerAdapterReduceWordBinopContinuation_2,
    UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuation_2,
    UniformReducerAdapterReduceWordUnaryContinuation_2, UniformReducerAdapterVariableReducer,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerValueNumberingReducer;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::objects::string::String;
use crate::src::objects::union::UnionHeapNumberBigInt_2;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerDeadCodeEliminationReducer;

impl UniformReducerAdapterReduceBranchContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_dead_code_elimination_reducer(
        self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        UniformReducerAdapterDeadCodeEliminationReducer::reduce_branch_2(
            self.this_ as *mut UniformReducerAdapterDeadCodeEliminationReducer,
            args,
            args_2,
            args_3,
            args_4,
        )
    }
}

impl UniformReducerAdapterReduceCallContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_dead_code_elimination_reducer(
        self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        UniformReducerAdapterDeadCodeEliminationReducer::reduce_call_3::<Vector<OpIndex>>(
            self.this_ as *mut UniformReducerAdapterDeadCodeEliminationReducer,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }
}

impl UniformReducerAdapterReduceCatchBlockBeginContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer> {
    #[inline]
    pub unsafe fn reduce(self) -> V<Object> {
        EmitProjectionReducerDeadCodeEliminationReducer::reduce_catch_block_begin(self.this_)
    }
}

impl UniformReducerAdapterReduceFastApiCallContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_dead_code_elimination_reducer(
        self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        UniformReducerAdapterDeadCodeEliminationReducer::reduce_fast_api_call_op_index_2(
            self.this_ as *mut UniformReducerAdapterDeadCodeEliminationReducer,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
    }
}

impl UniformReducerAdapterReduceGotoContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_dead_code_elimination_reducer(self, args: *mut Block, args_2: bool) -> OpIndex {
        UniformReducerAdapterDeadCodeEliminationReducer::reduce_goto_3(
            self.this_ as *mut UniformReducerAdapterDeadCodeEliminationReducer,
            args,
            args_2,
        )
    }
}

impl UniformReducerAdapterReducePendingLoopPhiContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_dead_code_elimination_reducer(self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        UniformReducerAdapterDeadCodeEliminationReducer::reduce_pending_loop_phi_2(
            self.this_ as *mut UniformReducerAdapterDeadCodeEliminationReducer,
            args,
            args_2,
        )
    }
}

impl UniformReducerAdapterReducePhiContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_dead_code_elimination_reducer(
        self,
        args: ConstVector<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterDeadCodeEliminationReducer::reduce_phi_2(
            self.this_ as *mut UniformReducerAdapterDeadCodeEliminationReducer,
            args,
            args_2,
        )
    }
}

impl UniformReducerAdapterReduceSwitchContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_dead_code_elimination_reducer(
        self,
        args: V<WordWithBits<32>>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        UniformReducerAdapterDeadCodeEliminationReducer::reduce_switch_word32_2(
            self.this_ as *mut UniformReducerAdapterDeadCodeEliminationReducer,
            args,
            args_2,
            args_3,
            args_4,
        )
    }
}

impl UniformReducerAdapterReduceAbortCSADcheckContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_abort_csa_dcheck_op_index(self.this_, args)
    }
}

impl UniformReducerAdapterReduceAllocateContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: AllocationType, args_3: AllocationAlignment) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_allocate_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceAnyConvertExternContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: StrongAlias<SharedFlagTag, bool>,
        args_3: bool,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_any_convert_extern_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceArgumentsLengthContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_arguments_length_2(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceArrayAtomicRMWContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: StrongAlias<SharedFlagTag, bool>,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_array_atomic_rmw_2(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl UniformReducerAdapterReduceArrayGetContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional<u8>,
        args_6: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_array_get_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl UniformReducerAdapterReduceArrayLengthContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_array_length_op_index(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceArraySetContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: StrongAlias<SharedFlagTag, bool>,
        args_6: optional<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOpKind,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_array_set_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl UniformReducerAdapterReduceAssertNotNullContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_assert_not_null_op_index(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceAssumeMapContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: ZoneCompactSet<MapRef>) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_assume_map_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceAtomicRMWContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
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
        ValueNumberingReducerValueNumberingReducer::reduce_atomic_rmw_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl UniformReducerAdapterReduceAtomicWord32PairContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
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
        ValueNumberingReducerValueNumberingReducer::reduce_atomic_word32_pair_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl UniformReducerAdapterReduceBigIntBinopContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_bigint_binop_op_index(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceBigIntComparisonContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: OpIndex, args_3: BigIntComparisonOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_bigint_comparison_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceBigIntUnaryContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_bigint_unary_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceBitcastWord32PairToFloat64Continuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_bitcast_word32_pair_to_float64_op_index(
            self.this_, args, args_2,
        )
    }
}

impl UniformReducerAdapterReduceBranchContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_branch_word32_2(self.this_, args, args_2, args_3, args_4)
    }
}

impl UniformReducerAdapterReduceCallContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_call_3(self.this_, args, args_2, args_3, args_4, args_5)
    }
}

impl UniformReducerAdapterReduceChangeContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_change_op_index(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl UniformReducerAdapterReduceChangeOrDeoptContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_change_or_deopt_op_index(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl
    UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuation_2<ValueNumberingReducerValueNumberingReducer>
{
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_check_equals_internalized_string_op_index(
            self.this_, args, args_2, args_3,
        )
    }
}

impl UniformReducerAdapterReduceCheckHomomorphicContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_check_homomorphic_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl UniformReducerAdapterReduceCheckMaglevTypeContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: NodeType) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_check_maglev_type_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceCheckMapsContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_check_maps_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl UniformReducerAdapterReduceCheckTurboshaftTypeOfContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_check_turboshaft_type_of_2(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceCheckedClosureContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_checked_closure_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceCommentContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: *const i8) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_comment_2(self.this_, args)
    }
}

impl UniformReducerAdapterReduceCompareMapsContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_compare_maps_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceComparisonContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_comparison_op_index(self.this_, args, args_2, args_3, args_4)
    }
}

impl UniformReducerAdapterReduceConstantContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_constant_op_storage(self, args: ConstantOpKind, args_2: ConstantOpStorage) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_constant_constant_op_storage(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceConvertContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_convert_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_convert_js_primitive_to_object_op_index(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_convert_js_primitive_to_untagged_op_index(
            self.this_, args, args_2, args_3,
        )
    }
}

impl
    UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2<
        ValueNumberingReducerValueNumberingReducer,
    >
{
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_convert_js_primitive_to_untagged_or_deopt_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_convert_untagged_to_js_primitive_op_index(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_convert_word_to_smi_or_deopt_op_index(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl UniformReducerAdapterReduceDeadContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_dead_2(self.this_)
    }
}

impl UniformReducerAdapterReduceDebugBreakContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_debug_break_2(self.this_)
    }
}

impl UniformReducerAdapterReduceDebugPrintContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_debug_print_2(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceDeoptimizeContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: *const DeoptimizeParameters) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_deoptimize_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceDeoptimizeIfContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_deoptimize_if_op_index(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceDoubleArrayMinMaxContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: DoubleArrayMinMaxOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_double_array_min_max_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceEnsureWritableFastElementsContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_ensure_writable_fast_elements_op_index(
            self.this_, args, args_2,
        )
    }
}

impl UniformReducerAdapterReduceExternConvertAnyContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: bool) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_extern_convert_any_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceFastApiCallContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_fast_api_call_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl UniformReducerAdapterReduceFindOrderedHashEntryContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: OpIndex, args_3: FindOrderedHashEntryOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_find_ordered_hash_entry_op_index(
            self.this_, args, args_2, args_3,
        )
    }
}

impl UniformReducerAdapterReduceFloat64SameValueContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_float64_same_value_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceFloatBinopContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_float_binop_op_index(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceFloatIsContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_float_is_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceFloatUnaryContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_float_unary_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceFrameConstantContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: FrameConstantOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_frame_constant_2(self.this_, args)
    }
}

impl UniformReducerAdapterReduceGenericBinopContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_generic_binop_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl UniformReducerAdapterReduceGenericUnopContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_generic_unop_op_index(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl
    UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuation_2<
        ValueNumberingReducerValueNumberingReducer,
    >
{
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_get_continuation_preserved_embedder_data_2(self.this_)
    }
}

impl UniformReducerAdapterReduceGlobalGetContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: *const WasmGlobal) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_global_get_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceGlobalSetContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: OpIndex, args_3: *const WasmGlobal) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_global_set_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceGotoContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: *mut Block, args_2: bool) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_goto_2(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceIsNullContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: ValueType) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_is_null_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceIsRootConstantContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: RootIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_is_root_constant_2(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceJSStackCheckContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: OptionalOpIndex, args_3: JSStackCheckOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_js_stack_check_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceLoadContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_load_2(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl UniformReducerAdapterReduceLoadDataViewElementContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_load_data_view_element_op_index(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl UniformReducerAdapterReduceLoadDictionaryFieldContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_load_dictionary_field_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl UniformReducerAdapterReduceLoadExternalPointerContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: TagRange) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_load_external_pointer_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceLoadFieldByIndexContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_load_field_by_index_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceLoadMessageContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_load_message_op_index(self.this_, args)
    }
}

impl UniformReducerAdapterReduceLoadRootRegisterContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_load_root_register_2(self.this_)
    }
}

impl UniformReducerAdapterReduceLoadStackArgumentContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_load_stack_argument_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceLoadStackPointerContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_load_stack_pointer_2(self.this_)
    }
}

impl UniformReducerAdapterReduceLoadTrustedPointerContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: TagRange,
        args_5: i32,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_load_trusted_pointer_op_index(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl UniformReducerAdapterReduceLoadTypedElementContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_load_typed_element_op_index(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl UniformReducerAdapterReduceMajorGCForCompilerTestingContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_major_gc_for_compiler_testing_2(self.this_)
    }
}

impl UniformReducerAdapterReduceMaybeGrowFastElementsContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_maybe_grow_fast_elements_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl UniformReducerAdapterReduceMemoryBarrierContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: AtomicMemoryOrder) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_memory_barrier_2(self.this_, args)
    }
}

impl UniformReducerAdapterReduceMemoryCopyContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_memory_copy_2(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceMemoryFillContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_memory_fill_2(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceNewArgumentsElementsContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_new_arguments_elements_op_index(
            self.this_, args, args_2, args_3,
        )
    }
}

impl UniformReducerAdapterReduceNewArrayContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_new_array_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceNewConsStringContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_new_cons_string_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceNullContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: ValueType) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_null_2(self.this_, args)
    }
}

impl UniformReducerAdapterReduceObjectIsContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_object_is_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceObjectIsNumericValueContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_object_is_numeric_value_op_index(
            self.this_, args, args_2, args_3,
        )
    }
}

impl UniformReducerAdapterReduceOsrValueContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: i32) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_osr_value_2(self.this_, args)
    }
}

impl UniformReducerAdapterReduceOverflowCheckedBinopContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_overflow_checked_binop_op_index(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceOverflowCheckedUnaryContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_overflow_checked_unary_op_index(
            self.this_, args, args_2, args_3,
        )
    }
}

impl UniformReducerAdapterReduceParameterContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_parameter_2(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReducePauseContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_pause_2(self.this_)
    }
}

impl UniformReducerAdapterReducePendingLoopPhiContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_pending_loop_phi_2(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReducePhiContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: ConstVector<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_phi_2(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReducePrepareForLoopContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_prepare_for_loop_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceProcessWasmArgumentContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_process_wasm_argument_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceProjectionContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_projection_any(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceRetainContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_retain_op_index(self.this_, args)
    }
}

impl UniformReducerAdapterReduceReturnContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_return_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceRootConstantContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: RootIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_root_constant_2(self.this_, args)
    }
}

impl UniformReducerAdapterReduceRuntimeAbortContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: AbortReason) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_runtime_abort_2(self.this_, args)
    }
}

impl UniformReducerAdapterReduceSameValueContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_same_value_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceSelectContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_select_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuation_2<
        ValueNumberingReducerValueNumberingReducer,
    >
{
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_set_continuation_preserved_embedder_data_op_index(
            self.this_, args,
        )
    }
}

impl UniformReducerAdapterReduceSetStackPointerContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_set_stack_pointer_op_index(self.this_, args)
    }
}

impl UniformReducerAdapterReduceShiftContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_shift_op_index(self.this_, args, args_2, args_3, args_4)
    }
}

impl UniformReducerAdapterReduceSimd128BinopContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: OpIndex, args_3: Simd128BinopOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_binop_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceSimd128ConstantContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_u8(self, args: array<u8, 16>) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_constant_u8(self.this_, args)
    }
}

impl UniformReducerAdapterReduceSimd128ExtractLaneContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: Simd128ExtractLaneOpKind, args_3: u8) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_extract_lane_op_index(
            self.this_, args, args_2, args_3,
        )
    }
}

impl UniformReducerAdapterReduceSimd128LaneMemoryContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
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
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_lane_memory_2(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl UniformReducerAdapterReduceSimd128LoadPairDeinterleaveContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_load_pair_deinterleave_2(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceSimd128LoadTransformContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_load_transform_2(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl UniformReducerAdapterReduceSimd128MoveLaneContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_move_lane_2(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl UniformReducerAdapterReduceSimd128ReduceContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: Simd128ReduceOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_reduce_2(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceSimd128ReplaceLaneContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_replace_lane_op_index(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceSimd128ShiftContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: OpIndex, args_3: Simd128ShiftOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_shift_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceSimd128ShuffleContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_shuffle_2(self.this_, args, args_2, args_3, args_4)
    }
}

impl UniformReducerAdapterReduceSimd128SplatContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_splat_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceSimd128TernaryContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_ternary_op_index(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceSimd128TestContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_test_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceSimd128UnaryContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd128_unary_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceSimd256BinopContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: OpIndex, args_3: Simd256BinopOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd256_binop_2(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceSimd256ConstantContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_u8(self, args: array<u8, 32>) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd256_constant_2(self.this_, args)
    }
}

impl UniformReducerAdapterReduceSimd256Extract128LaneContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: u8) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd256_extract128_lane_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceSimd256LoadTransformContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd256_load_transform_2(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl UniformReducerAdapterReduceSimd256ShiftContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOpKind,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd256_shift_2(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceSimd256ShufdContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: u8) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd256_shufd_2(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceSimd256ShufpsContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex, args_3: u8) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd256_shufps_2(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceSimd256SplatContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: Simd256SplatOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd256_splat_2(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceSimd256TernaryContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd256_ternary_2(self.this_, args, args_2, args_3, args_4)
    }
}

impl UniformReducerAdapterReduceSimd256UnaryContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: Simd256UnaryOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd256_unary_2(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceSimd256UnpackContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd256_unpack_2(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceSimdPack128To256Continuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_simd_pack128_to256_2(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceStackPointerGreaterThanContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_stack_pointer_greater_than_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceStackSlotContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_stack_slot_2(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceStaticAssertContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: *const i8) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_static_assert_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceStoreContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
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
        ValueNumberingReducerValueNumberingReducer::reduce_store_2(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }
}

impl UniformReducerAdapterReduceStoreDataViewElementContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_store_data_view_element_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl UniformReducerAdapterReduceStoreMessageContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_store_message_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceStoreTypedElementContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_store_typed_element_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl UniformReducerAdapterReduceStringAsWtf16Continuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_string_as_wtf16_2(self.this_, args)
    }
}

impl UniformReducerAdapterReduceStringAtContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_string_at_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceStringComparisonContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_string_comparison_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceStringConcatContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_string_concat_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceStringFromCodePointAtContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_string_from_code_point_at_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceStringIndexOfContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_string_index_of_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceStringLengthContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_string_length_op_index(self.this_, args)
    }
}

impl UniformReducerAdapterReduceStringLocaleCompareIntlContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_string_locale_compare_intl_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl UniformReducerAdapterReduceStringOrOddballStrictEqualContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_string_or_oddball_strict_equal_op_index(
            self.this_, args, args_2,
        )
    }
}

impl UniformReducerAdapterReduceStringPrepareForGetCodeUnitContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_string_prepare_for_get_code_unit_2(self.this_, args)
    }
}

impl UniformReducerAdapterReduceStringSliceContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_string_slice_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceStringSubstringContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_string_substring_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceStringToCaseIntlContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_string_to_case_intl_op_index(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl UniformReducerAdapterReduceStructAtomicRMWContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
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
        ValueNumberingReducerValueNumberingReducer::reduce_struct_atomic_rmw_2(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl UniformReducerAdapterReduceStructGetContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional<u8>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_struct_get_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl UniformReducerAdapterReduceStructSetContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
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
        ValueNumberingReducerValueNumberingReducer::reduce_struct_set_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

impl UniformReducerAdapterReduceSwitchContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: V<WordWithBits<32>>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_switch_word32(self.this_, args, args_2, args_3, args_4)
    }
}

impl UniformReducerAdapterReduceTaggedBitcastContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_tagged_bitcast_op_index(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceTailCallContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_tail_call_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceToNumberOrNumericContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_to_number_or_numeric_op_index(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl
    UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuation_2<ValueNumberingReducerValueNumberingReducer>
{
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_transition_and_store_array_element_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl UniformReducerAdapterReduceTransitionElementsKindContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: ElementsTransition) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_transition_elements_kind_op_index(self.this_, args, args_2)
    }
}

impl
    UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuation_2<
        ValueNumberingReducerValueNumberingReducer,
    >
{
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_transition_elements_kind_or_check_map_op_index(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceTrapIfContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_trap_if_op_index(self.this_, args, args_2, args_3, args_4)
    }
}

impl
    UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuation_2<ValueNumberingReducerValueNumberingReducer>
{
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_truncate_js_primitive_to_untagged_op_index(
            self.this_, args, args_2, args_3,
        )
    }
}

impl
    UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2<
        ValueNumberingReducerValueNumberingReducer,
    >
{
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_truncate_js_primitive_to_word32_or_deopt_op_index(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceTryChangeContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_try_change_op_index(self.this_, args, args_2, args_3, args_4)
    }
}

impl UniformReducerAdapterReduceTypedArrayLengthContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_typed_array_length_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceUnreachableContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_unreachable_2(self.this_)
    }
}

impl UniformReducerAdapterReduceWasmAllocateArrayContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_wasm_allocate_array_2(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceWasmAllocateStructContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: *const StructType, args_3: ModuleTypeIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_wasm_allocate_struct_2(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceWasmFXArgBufferContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_wasm_fx_arg_buffer_2(self.this_)
    }
}

impl UniformReducerAdapterReduceWasmIncCoverageCounterContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: usize) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_wasm_inc_coverage_counter_2(self.this_, args)
    }
}

impl UniformReducerAdapterReduceWasmRefFuncContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: u32) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_wasm_ref_func_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceWasmStackCheckContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: JSStackCheckOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_wasm_stack_check_2(self.this_, args)
    }
}

impl UniformReducerAdapterReduceWasmTrapContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_optional_op_index(self, args: OptionalOpIndex, args_2: TrapId) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_wasm_trap_optional_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceWasmTypeAnnotationContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: ValueType) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_wasm_type_annotation_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceWasmTypeCastContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_wasm_type_cast_op_index(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl UniformReducerAdapterReduceWasmTypeCheckContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_wasm_type_check_2(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceWeakCollectionGetContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_weak_collection_get_op_index(self.this_, args, args_2)
    }
}

impl UniformReducerAdapterReduceWord32PairBinopContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_word32_pair_binop_op_index(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl UniformReducerAdapterReduceWord64Add3Continuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_word64_add3_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceWord64AddSub128BinopContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_word64_add_sub128_binop_op_index(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl UniformReducerAdapterReduceWord64MulWideContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: OpIndex, args_3: Word64MulWideOpKind) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_word64_mul_wide_2(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapterReduceWordBinopContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_word_binop_op_index(self.this_, args, args_2, args_3, args_4)
    }
}

impl UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_emit_projection_reducer(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_word_binop_deopt_on_overflow_op_index(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl UniformReducerAdapterReduceWordUnaryContinuation_2<ValueNumberingReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn reduce_op_index(self, args: OpIndex, args_2: WordUnaryOpKind, args_3: WordRepresentation) -> OpIndex {
        ValueNumberingReducerValueNumberingReducer::reduce_word_unary_op_index(self.this_, args, args_2, args_3)
    }
}

impl UniformReducerAdapter<EmitProjectionReducerDeadCodeEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_operation_abort_csa_dcheck_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceAbortCSADcheckContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_allocate_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        UniformReducerAdapterReduceAllocateContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_any_convert_extern_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: StrongAlias<SharedFlagTag, bool>,
        args_3: bool,
    ) -> OpIndex {
        UniformReducerAdapterReduceAnyConvertExternContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_arguments_length_dead_code_elimination_reducer(
        this: *mut Self,
        args: ArgumentsLengthOpKind,
        args_2: i32,
    ) -> OpIndex {
        UniformReducerAdapterReduceArgumentsLengthContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_atomic_rmw_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: StrongAlias<SharedFlagTag, bool>,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex {
        UniformReducerAdapterReduceArrayAtomicRMWContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_array_get_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional<u8>,
        args_6: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex {
        UniformReducerAdapterReduceArrayGetContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_length_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex {
        UniformReducerAdapterReduceArrayLengthContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_set_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: StrongAlias<SharedFlagTag, bool>,
        args_6: optional<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceArraySetContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_assert_not_null_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        UniformReducerAdapterReduceAssertNotNullContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_assume_map_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        UniformReducerAdapterReduceAssumeMapContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_rmw_dead_code_elimination_reducer(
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
        UniformReducerAdapterReduceAtomicRMWContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_word32_pair_dead_code_elimination_reducer(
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
        UniformReducerAdapterReduceAtomicWord32PairContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, OptionalOpIndex, OptionalOpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_binop_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceBigIntBinopContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_comparison_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceBigIntComparisonContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_unary_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: BigIntUnaryOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceBigIntUnaryContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_bitcast_word32_pair_to_float64_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceBitcastWord32PairToFloat64Continuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_branch_dead_code_elimination_reducer(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        UniformReducerAdapterReduceBranchContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_call_dead_code_elimination_reducer(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        UniformReducerAdapterReduceCallContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_catch_block_begin_dead_code_elimination_reducer(this: *mut Self) -> V<Object> {
        UniformReducerAdapterReduceCatchBlockBeginContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce()
    }

    #[inline]
    pub unsafe fn reduce_operation_change_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceChangeContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, RegisterRepresentation, RegisterRepresentation, UniformReducerAdapterDeadCodeEliminationReducer, 0>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_change_or_deopt_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceChangeOrDeoptContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_equals_internalized_string_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_homomorphic_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceCheckHomomorphicContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maglev_type_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: NodeType,
    ) -> OpIndex {
        UniformReducerAdapterReduceCheckMaglevTypeContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maps_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceCheckMapsContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_turboshaft_type_of_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        UniformReducerAdapterReduceCheckTurboshaftTypeOfContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_checked_closure_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        UniformReducerAdapterReduceCheckedClosureContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_comment_dead_code_elimination_reducer(this: *mut Self, args: *const i8) -> OpIndex {
        UniformReducerAdapterReduceCommentContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_compare_maps_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        UniformReducerAdapterReduceCompareMapsContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_comparison_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceComparisonContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, RegisterRepresentation, UniformReducerAdapterDeadCodeEliminationReducer>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_constant_dead_code_elimination_reducer(
        this: *mut Self,
        args: ConstantOpKind,
        args_2: ConstantOpStorage,
    ) -> OpIndex {
        UniformReducerAdapterReduceConstantContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<ConstantOpStorage, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceConvertContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_object_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged_or_deopt_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_word_to_smi_or_deopt_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_dead_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        UniformReducerAdapterReduceDeadContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>()
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_break_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        UniformReducerAdapterReduceDebugBreakContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>()
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_print_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceDebugPrintContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        UniformReducerAdapterReduceDeoptimizeContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize_if_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        UniformReducerAdapterReduceDeoptimizeIfContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_double_array_min_max_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceDoubleArrayMinMaxContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_ensure_writable_fast_elements_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceEnsureWritableFastElementsContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_extern_convert_any_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: bool,
    ) -> OpIndex {
        UniformReducerAdapterReduceExternConvertAnyContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_fast_api_call_dead_code_elimination_reducer(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        UniformReducerAdapterReduceFastApiCallContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce_dead_code_elimination_reducer(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_find_ordered_hash_entry_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceFindOrderedHashEntryContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_float64_same_value_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceFloat64SameValueContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_float_binop_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceFloatBinopContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_float_is_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceFloatIsContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_float_unary_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceFloatUnaryContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_constant_dead_code_elimination_reducer(
        this: *mut Self,
        args: FrameConstantOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceFrameConstantContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_binop_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        UniformReducerAdapterReduceGenericBinopContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_unop_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        UniformReducerAdapterReduceGenericUnopContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_get_continuation_preserved_embedder_data_dead_code_elimination_reducer(
        this: *mut Self,
    ) -> OpIndex {
        UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>()
    }

    #[inline]
    pub unsafe fn reduce_operation_global_get_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: *const WasmGlobal,
    ) -> OpIndex {
        UniformReducerAdapterReduceGlobalGetContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_global_set_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const WasmGlobal,
    ) -> OpIndex {
        UniformReducerAdapterReduceGlobalSetContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_goto_dead_code_elimination_reducer(
        this: *mut Self,
        args: *mut Block,
        args_2: bool,
    ) -> OpIndex {
        UniformReducerAdapterReduceGotoContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_is_null_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex {
        UniformReducerAdapterReduceIsNullContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_is_root_constant_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: RootIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceIsRootConstantContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_js_stack_check_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceJSStackCheckContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer, { OperationT::<LoadOp>::OPCODE as u8 }>(
            args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_data_view_element_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadDataViewElementContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_dictionary_field_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadDictionaryFieldContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: TagRange,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadExternalPointerContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, TagRange, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_field_by_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadFieldByIndexContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_message_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadMessageContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_root_register_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        UniformReducerAdapterReduceLoadRootRegisterContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>()
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_argument_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadStackArgumentContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_pointer_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        UniformReducerAdapterReduceLoadStackPointerContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>()
    }

    #[inline]
    pub unsafe fn reduce_operation_load_trusted_pointer_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: TagRange,
        args_5: i32,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadTrustedPointerContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_typed_element_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadTypedElementContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing_dead_code_elimination_reducer(
        this: *mut Self,
    ) -> OpIndex {
        UniformReducerAdapterReduceMajorGCForCompilerTestingContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>()
    }

    #[inline]
    pub unsafe fn reduce_operation_maybe_grow_fast_elements_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceMaybeGrowFastElementsContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_barrier_dead_code_elimination_reducer(
        this: *mut Self,
        args: AtomicMemoryOrder,
    ) -> OpIndex {
        UniformReducerAdapterReduceMemoryBarrierContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_copy_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceMemoryCopyContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_fill_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceMemoryFillContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_new_arguments_elements_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        UniformReducerAdapterReduceNewArgumentsElementsContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_new_array_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        UniformReducerAdapterReduceNewArrayContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_new_cons_string_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceNewConsStringContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_null_dead_code_elimination_reducer(this: *mut Self, args: ValueType) -> OpIndex {
        UniformReducerAdapterReduceNullContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        UniformReducerAdapterReduceObjectIsContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is_numeric_value_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceObjectIsNumericValueContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_osr_value_dead_code_elimination_reducer(this: *mut Self, args: i32) -> OpIndex {
        UniformReducerAdapterReduceOsrValueContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_binop_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceOverflowCheckedBinopContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_unary_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceOverflowCheckedUnaryContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_parameter_dead_code_elimination_reducer(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        UniformReducerAdapterReduceParameterContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_pause_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        UniformReducerAdapterReducePauseContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>()
    }

    #[inline]
    pub unsafe fn reduce_operation_pending_loop_phi_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReducePendingLoopPhiContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_phi_dead_code_elimination_reducer(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReducePhiContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce_dead_code_elimination_reducer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_prepare_for_loop_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReducePrepareForLoopContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_process_wasm_argument_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceProcessWasmArgumentContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_projection_dead_code_elimination_reducer(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceProjectionContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_retain_dead_code_elimination_reducer(this: *mut Self, args: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceRetainContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_return_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
    ) -> OpIndex {
        UniformReducerAdapterReduceReturnContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, Vector<OpIndex>, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_root_constant_dead_code_elimination_reducer(
        this: *mut Self,
        args: RootIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceRootConstantContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_runtime_abort_dead_code_elimination_reducer(
        this: *mut Self,
        args: AbortReason,
    ) -> OpIndex {
        UniformReducerAdapterReduceRuntimeAbortContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_same_value_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        UniformReducerAdapterReduceSameValueContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_select_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        UniformReducerAdapterReduceSelectContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, OpIndex, UniformReducerAdapterDeadCodeEliminationReducer, 0>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_set_continuation_preserved_embedder_data_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_set_stack_pointer_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceSetStackPointerContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_shift_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceShiftContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_binop_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128BinopContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_constant_dead_code_elimination_reducer(
        this: *mut Self,
        args: array<u8, 16>,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128ConstantContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<array<u8, 16>, UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_extract_lane_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128ExtractLaneContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_lane_memory_dead_code_elimination_reducer(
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
        UniformReducerAdapterReduceSimd128LaneMemoryContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_pair_deinterleave_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128LoadPairDeinterleaveContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_transform_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128LoadTransformContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_move_lane_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128MoveLaneContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_reduce_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ReduceOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128ReduceContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_replace_lane_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128ReplaceLaneContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shift_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128ShiftContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shuffle_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128ShuffleContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, array<u8, 16>, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_splat_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128SplatOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128SplatContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_ternary_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128TernaryContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_test_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128TestOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128TestContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_unary_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128UnaryOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128UnaryContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_binop_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd256BinopContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_constant_u8(this: *mut Self, args: array<u8, 32>) -> OpIndex {
        UniformReducerAdapterReduceSimd256ConstantContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<array<u8, 32>, UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_extract128_lane_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd256Extract128LaneContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_load_transform_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd256LoadTransformContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shift_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd256ShiftContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shufd_op_index(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        UniformReducerAdapterReduceSimd256ShufdContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shufps_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: u8,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd256ShufpsContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_splat_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256SplatOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd256SplatContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_ternary_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd256TernaryContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_unary_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256UnaryOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd256UnaryContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_unpack_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd256UnpackContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd_pack128_to256_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimdPack128To256Continuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_pointer_greater_than_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: StackCheckKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceStackPointerGreaterThanContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_slot_dead_code_elimination_reducer(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: bool,
    ) -> OpIndex {
        UniformReducerAdapterReduceStackSlotContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_static_assert_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: *const i8,
    ) -> OpIndex {
        UniformReducerAdapterReduceStaticAssertContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_store_dead_code_elimination_reducer(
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
        UniformReducerAdapterReduceStoreContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_store_data_view_element_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        UniformReducerAdapterReduceStoreDataViewElementContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_store_message_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceStoreMessageContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_store_typed_element_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        UniformReducerAdapterReduceStoreTypedElementContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_as_wtf16_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringAsWtf16Continuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_at_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringAtContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_comparison_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringComparisonContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_concat_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringConcatContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_from_code_point_at_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringFromCodePointAtContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_index_of_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringIndexOfContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_length_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringLengthContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_locale_compare_intl_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringLocaleCompareIntlContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(
            args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_or_oddball_strict_equal_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringOrOddballStrictEqualContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_prepare_for_get_code_unit_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringPrepareForGetCodeUnitContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_slice_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringSliceContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_substring_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringSubstringContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_to_case_intl_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringToCaseIntlContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_atomic_rmw_dead_code_elimination_reducer(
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
        UniformReducerAdapterReduceStructAtomicRMWContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_get_dead_code_elimination_reducer(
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
        UniformReducerAdapterReduceStructGetContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_set_dead_code_elimination_reducer(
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
        UniformReducerAdapterReduceStructSetContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_switch_dead_code_elimination_reducer(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        UniformReducerAdapterReduceSwitchContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce_dead_code_elimination_reducer(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceTaggedBitcastContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_tail_call_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        UniformReducerAdapterReduceTailCallContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_to_number_or_numeric_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        UniformReducerAdapterReduceToNumberOrNumericContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_and_store_array_element_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        UniformReducerAdapterReduceTransitionElementsKindContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind_or_check_map_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_trap_if_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        UniformReducerAdapterReduceTrapIfContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_untagged_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_word32_or_deopt_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_try_change_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceTryChangeContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_typed_array_length_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceTypedArrayLengthContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_unreachable_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        UniformReducerAdapterReduceUnreachableContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>()
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_allocate_array_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
    ) -> OpIndex {
        UniformReducerAdapterReduceWasmAllocateArrayContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_allocate_struct_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceWasmAllocateStructContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_fx_arg_buffer_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        UniformReducerAdapterReduceWasmFXArgBufferContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>()
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_inc_coverage_counter_dead_code_elimination_reducer(
        this: *mut Self,
        args: usize,
    ) -> OpIndex {
        UniformReducerAdapterReduceWasmIncCoverageCounterContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_ref_func_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: u32,
    ) -> OpIndex {
        UniformReducerAdapterReduceWasmRefFuncContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_stack_check_dead_code_elimination_reducer(
        this: *mut Self,
        args: JSStackCheckOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceWasmStackCheckContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_trap_assembler(
        this: *mut Self,
        args: OptionalOpIndex,
        args_2: TrapId,
    ) -> OpIndex {
        UniformReducerAdapterReduceWasmTrapContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OptionalOpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_annotation_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex {
        UniformReducerAdapterReduceWasmTypeAnnotationContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_cast_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        UniformReducerAdapterReduceWasmTypeCastContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, OptionalOpIndex, OptionalOpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(
            args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_check_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        UniformReducerAdapterReduceWasmTypeCheckContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_weak_collection_get_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceWeakCollectionGetContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_word32_pair_binop_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceWord32PairBinopContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add3_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceWord64Add3Continuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add_sub128_binop_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceWord64AddSub128BinopContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer).reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_mul_wide_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceWord64MulWideContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceWordBinopContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop_deopt_on_overflow_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuation_2::<
            EmitProjectionReducerDeadCodeEliminationReducer,
        >::new(this as *mut EmitProjectionReducerDeadCodeEliminationReducer)
        .reduce::<UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_operation_word_unary_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceWordUnaryContinuation_2::<EmitProjectionReducerDeadCodeEliminationReducer>::new(
            this as *mut EmitProjectionReducerDeadCodeEliminationReducer,
        )
        .reduce::<OpIndex, UniformReducerAdapterDeadCodeEliminationReducer>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_abort_csa_dcheck_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_abort_csa_dcheck_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_allocate_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        Self::reduce_operation_allocate_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_any_convert_extern_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: StrongAlias<SharedFlagTag, bool>,
        args_3: bool,
    ) -> OpIndex {
        Self::reduce_operation_any_convert_extern_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_arguments_length_dead_code_elimination_reducer(
        this: *mut Self,
        args: ArgumentsLengthOpKind,
        args_2: i32,
    ) -> OpIndex {
        Self::reduce_operation_arguments_length_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_array_atomic_rmw_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: StrongAlias<SharedFlagTag, bool>,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex {
        Self::reduce_operation_array_atomic_rmw_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_array_get_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional<u8>,
        args_6: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex {
        Self::reduce_operation_array_get_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_array_length_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex {
        Self::reduce_operation_array_length_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_array_set_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: StrongAlias<SharedFlagTag, bool>,
        args_6: optional<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOpKind,
    ) -> OpIndex {
        Self::reduce_operation_array_set_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_assert_not_null_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        Self::reduce_operation_assert_not_null_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_assume_map_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        Self::reduce_operation_assume_map_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_atomic_rmw_op_index_dead_code_elimination_reducer(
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
        Self::reduce_operation_atomic_rmw_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }

    #[inline]
    pub unsafe fn reduce_atomic_word32_pair_op_index_3(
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
        Self::reduce_operation_atomic_word32_pair_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_bigint_binop_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        Self::reduce_operation_bigint_binop_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_bigint_comparison_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        Self::reduce_operation_bigint_comparison_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_bigint_unary_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: BigIntUnaryOpKind,
    ) -> OpIndex {
        Self::reduce_operation_bigint_unary_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_bitcast_word32_pair_to_float64_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_bitcast_word32_pair_to_float64_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_branch_dead_code_elimination_reducer(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        Self::reduce_operation_branch_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_call_dead_code_elimination_reducer(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        Self::reduce_operation_call_dead_code_elimination_reducer(this, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin_4(this: *mut Self) -> V<Object> {
        Self::reduce_operation_catch_block_begin_dead_code_elimination_reducer(this)
    }

    #[inline]
    pub unsafe fn reduce_change_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_change_op_index(this, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        Self::reduce_operation_change_or_deopt_dead_code_elimination_reducer(this, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_check_equals_internalized_string_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_check_equals_internalized_string_dead_code_elimination_reducer(
            this, args, args_2, args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_check_homomorphic_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        Self::reduce_operation_check_homomorphic_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_check_maglev_type_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: NodeType,
    ) -> OpIndex {
        Self::reduce_operation_check_maglev_type_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_check_maps_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> OpIndex {
        Self::reduce_operation_check_maps_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_check_turboshaft_type_of_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        Self::reduce_operation_check_turboshaft_type_of_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_checked_closure_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        Self::reduce_operation_checked_closure_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_comment_dead_code_elimination_reducer(this: *mut Self, args: *const i8) -> OpIndex {
        Self::reduce_operation_comment_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_compare_maps_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        Self::reduce_operation_compare_maps_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_comparison_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_comparison_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_constant_constant_op_storage(
        this: *mut Self,
        args: ConstantOpKind,
        args_2: ConstantOpStorage,
    ) -> OpIndex {
        Self::reduce_operation_constant_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_convert_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        Self::reduce_operation_convert_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_object_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        Self::reduce_operation_convert_js_primitive_to_object_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        Self::reduce_operation_convert_js_primitive_to_untagged_dead_code_elimination_reducer(
            this, args, args_2, args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_or_deopt_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        Self::reduce_operation_convert_js_primitive_to_untagged_or_deopt_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_convert_untagged_to_js_primitive_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        Self::reduce_operation_convert_untagged_to_js_primitive_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_convert_word_to_smi_or_deopt_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        Self::reduce_operation_convert_word_to_smi_or_deopt_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_dead_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        Self::reduce_operation_dead_dead_code_elimination_reducer(this)
    }

    #[inline]
    pub unsafe fn reduce_debug_break_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        Self::reduce_operation_debug_break_dead_code_elimination_reducer(this)
    }

    #[inline]
    pub unsafe fn reduce_debug_print_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_debug_print_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        Self::reduce_operation_deoptimize_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        Self::reduce_operation_deoptimize_if_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_double_array_min_max_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        Self::reduce_operation_double_array_min_max_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_ensure_writable_fast_elements_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_ensure_writable_fast_elements_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_extern_convert_any_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: bool,
    ) -> OpIndex {
        Self::reduce_operation_extern_convert_any_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_fast_api_call_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        Self::reduce_operation_fast_api_call_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_find_ordered_hash_entry_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        Self::reduce_operation_find_ordered_hash_entry_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_float64_same_value_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_float64_same_value_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_float_binop_op_index_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_float_binop_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_float_is_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_float_is_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_float_unary_op_index_2(
        this: *mut Self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_float_unary_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_frame_constant_dead_code_elimination_reducer(
        this: *mut Self,
        args: FrameConstantOpKind,
    ) -> OpIndex {
        Self::reduce_operation_frame_constant_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_generic_binop_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        Self::reduce_operation_generic_binop_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_generic_unop_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        Self::reduce_operation_generic_unop_dead_code_elimination_reducer(this, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_get_continuation_preserved_embedder_data_dead_code_elimination_reducer(
        this: *mut Self,
    ) -> OpIndex {
        Self::reduce_operation_get_continuation_preserved_embedder_data_dead_code_elimination_reducer(this)
    }

    #[inline]
    pub unsafe fn reduce_global_get_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: *const WasmGlobal,
    ) -> OpIndex {
        Self::reduce_operation_global_get_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_global_set_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const WasmGlobal,
    ) -> OpIndex {
        Self::reduce_operation_global_set_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_goto_dead_code_elimination_reducer(
        this: *mut Self,
        args: *mut Block,
        args_2: bool,
    ) -> OpIndex {
        Self::reduce_operation_goto_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_abort_csa_dcheck_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AbortCSADcheckOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            AbortCSADcheckOp,
            UniformReducerAdapterReduceAbortCSADcheckContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_allocate_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AllocateOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            AllocateOp,
            UniformReducerAdapterReduceAllocateContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_any_convert_extern_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AnyConvertExternOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            AnyConvertExternOp,
            UniformReducerAdapterReduceAnyConvertExternContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_arguments_length_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArgumentsLengthOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ArgumentsLengthOp,
            UniformReducerAdapterReduceArgumentsLengthContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_atomic_rmw_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayAtomicRMWOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ArrayAtomicRMWOp,
            UniformReducerAdapterReduceArrayAtomicRMWContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_get_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayGetOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ArrayGetOp,
            UniformReducerAdapterReduceArrayGetContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_length_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayLengthOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ArrayLengthOp,
            UniformReducerAdapterReduceArrayLengthContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_set_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArraySetOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ArraySetOp,
            UniformReducerAdapterReduceArraySetContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_assert_not_null_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssertNotNullOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            AssertNotNullOp,
            UniformReducerAdapterReduceAssertNotNullContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_assume_map_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssumeMapOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            AssumeMapOp,
            UniformReducerAdapterReduceAssumeMapContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_atomic_rmw_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicRMWOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            AtomicRMWOp,
            UniformReducerAdapterReduceAtomicRMWContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_atomic_word32_pair_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicWord32PairOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            AtomicWord32PairOp,
            UniformReducerAdapterReduceAtomicWord32PairContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_binop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntBinopOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            BigIntBinopOp,
            UniformReducerAdapterReduceBigIntBinopContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_comparison_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntComparisonOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            BigIntComparisonOp,
            UniformReducerAdapterReduceBigIntComparisonContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_unary_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntUnaryOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            BigIntUnaryOp,
            UniformReducerAdapterReduceBigIntUnaryContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bitcast_word32_pair_to_float64_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            BitcastWord32PairToFloat64Op,
            UniformReducerAdapterReduceBitcastWord32PairToFloat64Continuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_call_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CallOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            CallOp,
            UniformReducerAdapterReduceCallContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_catch_block_begin_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CatchBlockBeginOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            CatchBlockBeginOp,
            UniformReducerAdapterReduceCatchBlockBeginContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ChangeOp,
            UniformReducerAdapterReduceChangeContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_or_deopt_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ChangeOrDeoptOp,
            UniformReducerAdapterReduceChangeOrDeoptContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_equals_internalized_string_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            CheckEqualsInternalizedStringOp,
            UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_exception_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckExceptionOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            CheckExceptionOp,
            UniformReducerAdapterReduceCheckExceptionContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_homomorphic_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckHomomorphicOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            CheckHomomorphicOp,
            UniformReducerAdapterReduceCheckHomomorphicContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_maglev_type_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMaglevTypeOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            CheckMaglevTypeOp,
            UniformReducerAdapterReduceCheckMaglevTypeContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_maps_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMapsOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            CheckMapsOp,
            UniformReducerAdapterReduceCheckMapsContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_turboshaft_type_of_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckTurboshaftTypeOfOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            CheckTurboshaftTypeOfOp,
            UniformReducerAdapterReduceCheckTurboshaftTypeOfContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_checked_closure_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckedClosureOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            CheckedClosureOp,
            UniformReducerAdapterReduceCheckedClosureContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_comment_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CommentOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            CommentOp,
            UniformReducerAdapterReduceCommentContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_compare_maps_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CompareMapsOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            CompareMapsOp,
            UniformReducerAdapterReduceCompareMapsContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_comparison_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ComparisonOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ComparisonOp,
            UniformReducerAdapterReduceComparisonContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_constant_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConstantOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ConstantOp,
            UniformReducerAdapterReduceConstantContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ConvertOp,
            UniformReducerAdapterReduceConvertContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_object_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ConvertJSPrimitiveToObjectOp,
            UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ConvertJSPrimitiveToUntaggedOp,
            UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_or_deopt_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ConvertJSPrimitiveToUntaggedOrDeoptOp,
            UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_untagged_to_js_primitive_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ConvertUntaggedToJSPrimitiveOp,
            UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_word_to_smi_or_deopt_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ConvertWordToSmiOrDeoptOp,
            UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeadOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            DeadOp,
            UniformReducerAdapterReduceDeadContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_debug_break_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugBreakOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            DebugBreakOp,
            UniformReducerAdapterReduceDebugBreakContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_debug_print_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugPrintOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            DebugPrintOp,
            UniformReducerAdapterReduceDebugPrintContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_deoptimize_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            DeoptimizeOp,
            UniformReducerAdapterReduceDeoptimizeContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_deoptimize_if_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeIfOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            DeoptimizeIfOp,
            UniformReducerAdapterReduceDeoptimizeIfContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_didnt_throw_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DidntThrowOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            DidntThrowOp,
            UniformReducerAdapterReduceDidntThrowContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_double_array_min_max_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            DoubleArrayMinMaxOp,
            UniformReducerAdapterReduceDoubleArrayMinMaxContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_ensure_writable_fast_elements_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            EnsureWritableFastElementsOp,
            UniformReducerAdapterReduceEnsureWritableFastElementsContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_extern_convert_any_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ExternConvertAnyOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ExternConvertAnyOp,
            UniformReducerAdapterReduceExternConvertAnyContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_fast_api_call_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FastApiCallOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            FastApiCallOp,
            UniformReducerAdapterReduceFastApiCallContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_find_ordered_hash_entry_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            FindOrderedHashEntryOp,
            UniformReducerAdapterReduceFindOrderedHashEntryContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float64_same_value_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Float64SameValueOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Float64SameValueOp,
            UniformReducerAdapterReduceFloat64SameValueContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_binop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatBinopOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            FloatBinopOp,
            UniformReducerAdapterReduceFloatBinopContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_is_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatIsOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            FloatIsOp,
            UniformReducerAdapterReduceFloatIsContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_unary_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatUnaryOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            FloatUnaryOp,
            UniformReducerAdapterReduceFloatUnaryContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_constant_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameConstantOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            FrameConstantOp,
            UniformReducerAdapterReduceFrameConstantContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_state_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameStateOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            FrameStateOp,
            UniformReducerAdapterReduceFrameStateContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_generic_binop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GenericBinopOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            GenericBinopOp,
            UniformReducerAdapterReduceGenericBinopContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_generic_unop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GenericUnopOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            GenericUnopOp,
            UniformReducerAdapterReduceGenericUnopContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_get_continuation_preserved_embedder_data_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            GetContinuationPreservedEmbedderDataOp,
            UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_global_get_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalGetOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            GlobalGetOp,
            UniformReducerAdapterReduceGlobalGetContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_global_set_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalSetOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            GlobalSetOp,
            UniformReducerAdapterReduceGlobalSetContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_is_null_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsNullOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            IsNullOp,
            UniformReducerAdapterReduceIsNullContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_is_root_constant_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsRootConstantOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            IsRootConstantOp,
            UniformReducerAdapterReduceIsRootConstantContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_js_stack_check_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const JSStackCheckOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            JSStackCheckOp,
            UniformReducerAdapterReduceJSStackCheckContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            LoadOp,
            UniformReducerAdapterReduceLoadContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_data_view_element_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadDataViewElementOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            LoadDataViewElementOp,
            UniformReducerAdapterReduceLoadDataViewElementContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_dictionary_field_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadDictionaryFieldOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            LoadDictionaryFieldOp,
            UniformReducerAdapterReduceLoadDictionaryFieldContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_external_pointer_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadExternalPointerOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            LoadExternalPointerOp,
            UniformReducerAdapterReduceLoadExternalPointerContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_field_by_index_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            LoadFieldByIndexOp,
            UniformReducerAdapterReduceLoadFieldByIndexContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_message_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadMessageOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            LoadMessageOp,
            UniformReducerAdapterReduceLoadMessageContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_root_register_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadRootRegisterOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            LoadRootRegisterOp,
            UniformReducerAdapterReduceLoadRootRegisterContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_stack_argument_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackArgumentOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            LoadStackArgumentOp,
            UniformReducerAdapterReduceLoadStackArgumentContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_stack_pointer_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackPointerOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            LoadStackPointerOp,
            UniformReducerAdapterReduceLoadStackPointerContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_trusted_pointer_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            LoadTrustedPointerOp,
            UniformReducerAdapterReduceLoadTrustedPointerContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_typed_element_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTypedElementOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            LoadTypedElementOp,
            UniformReducerAdapterReduceLoadTypedElementContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_major_gc_for_compiler_testing_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            MajorGCForCompilerTestingOp,
            UniformReducerAdapterReduceMajorGCForCompilerTestingContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_make_tuple_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MakeTupleOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            MakeTupleOp,
            UniformReducerAdapterReduceMakeTupleContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_maybe_grow_fast_elements_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            MaybeGrowFastElementsOp,
            UniformReducerAdapterReduceMaybeGrowFastElementsContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_barrier_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryBarrierOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            MemoryBarrierOp,
            UniformReducerAdapterReduceMemoryBarrierContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_copy_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryCopyOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            MemoryCopyOp,
            UniformReducerAdapterReduceMemoryCopyContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_fill_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryFillOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            MemoryFillOp,
            UniformReducerAdapterReduceMemoryFillContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_arguments_elements_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            NewArgumentsElementsOp,
            UniformReducerAdapterReduceNewArgumentsElementsContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_array_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArrayOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            NewArrayOp,
            UniformReducerAdapterReduceNewArrayContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_cons_string_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewConsStringOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            NewConsStringOp,
            UniformReducerAdapterReduceNewConsStringContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_null_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NullOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            NullOp,
            UniformReducerAdapterReduceNullContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ObjectIsOp,
            UniformReducerAdapterReduceObjectIsContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_numeric_value_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsNumericValueOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ObjectIsNumericValueOp,
            UniformReducerAdapterReduceObjectIsNumericValueContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_osr_value_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OsrValueOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            OsrValueOp,
            UniformReducerAdapterReduceOsrValueContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_overflow_checked_binop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedBinopOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            OverflowCheckedBinopOp,
            UniformReducerAdapterReduceOverflowCheckedBinopContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_overflow_checked_unary_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedUnaryOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            OverflowCheckedUnaryOp,
            UniformReducerAdapterReduceOverflowCheckedUnaryContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_parameter_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ParameterOp,
            UniformReducerAdapterReduceParameterContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_pause_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PauseOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            PauseOp,
            UniformReducerAdapterReducePauseContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_pending_loop_phi_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PendingLoopPhiOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            PendingLoopPhiOp,
            UniformReducerAdapterReducePendingLoopPhiContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_phi_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PhiOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            PhiOp,
            UniformReducerAdapterReducePhiContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_prepare_for_loop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PrepareForLoopOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            PrepareForLoopOp,
            UniformReducerAdapterReducePrepareForLoopContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_process_wasm_argument_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ProcessWasmArgumentOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ProcessWasmArgumentOp,
            UniformReducerAdapterReduceProcessWasmArgumentContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_projection_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ProjectionOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ProjectionOp,
            UniformReducerAdapterReduceProjectionContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_retain_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RetainOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            RetainOp,
            UniformReducerAdapterReduceRetainContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_return_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ReturnOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ReturnOp,
            UniformReducerAdapterReduceReturnContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_root_constant_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RootConstantOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            RootConstantOp,
            UniformReducerAdapterReduceRootConstantContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_rtt_canon_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RttCanonOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            RttCanonOp,
            UniformReducerAdapterReduceRttCanonContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_runtime_abort_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RuntimeAbortOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            RuntimeAbortOp,
            UniformReducerAdapterReduceRuntimeAbortContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_same_value_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SameValueOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            SameValueOp,
            UniformReducerAdapterReduceSameValueContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SelectOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            SelectOp,
            UniformReducerAdapterReduceSelectContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_set_continuation_preserved_embedder_data_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            SetContinuationPreservedEmbedderDataOp,
            UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_set_stack_pointer_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetStackPointerOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            SetStackPointerOp,
            UniformReducerAdapterReduceSetStackPointerContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_shift_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ShiftOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ShiftOp,
            UniformReducerAdapterReduceShiftContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_binop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128BinopOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128BinopOp,
            UniformReducerAdapterReduceSimd128BinopContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_constant_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ConstantOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128ConstantOp,
            UniformReducerAdapterReduceSimd128ConstantContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_extract_lane_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ExtractLaneOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128ExtractLaneOp,
            UniformReducerAdapterReduceSimd128ExtractLaneContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_lane_memory_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LaneMemoryOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128LaneMemoryOp,
            UniformReducerAdapterReduceSimd128LaneMemoryContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_pair_deinterleave_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128LoadPairDeinterleaveOp,
            UniformReducerAdapterReduceSimd128LoadPairDeinterleaveContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_transform_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128LoadTransformOp,
            UniformReducerAdapterReduceSimd128LoadTransformContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_move_lane_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128MoveLaneOp,
            UniformReducerAdapterReduceSimd128MoveLaneContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_reduce_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReduceOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128ReduceOp,
            UniformReducerAdapterReduceSimd128ReduceContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_replace_lane_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128ReplaceLaneOp,
            UniformReducerAdapterReduceSimd128ReplaceLaneContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shift_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShiftOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128ShiftOp,
            UniformReducerAdapterReduceSimd128ShiftContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shuffle_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShuffleOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128ShuffleOp,
            UniformReducerAdapterReduceSimd128ShuffleContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_splat_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128SplatOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128SplatOp,
            UniformReducerAdapterReduceSimd128SplatContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_ternary_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TernaryOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128TernaryOp,
            UniformReducerAdapterReduceSimd128TernaryContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_test_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TestOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128TestOp,
            UniformReducerAdapterReduceSimd128TestContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_unary_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128UnaryOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd128UnaryOp,
            UniformReducerAdapterReduceSimd128UnaryContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_binop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256BinopOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd256BinopOp,
            UniformReducerAdapterReduceSimd256BinopContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_constant_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ConstantOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd256ConstantOp,
            UniformReducerAdapterReduceSimd256ConstantContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_extract128_lane_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256Extract128LaneOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd256Extract128LaneOp,
            UniformReducerAdapterReduceSimd256Extract128LaneContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_load_transform_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd256LoadTransformOp,
            UniformReducerAdapterReduceSimd256LoadTransformContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shift_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShiftOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd256ShiftOp,
            UniformReducerAdapterReduceSimd256ShiftContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shufd_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufdOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd256ShufdOp,
            UniformReducerAdapterReduceSimd256ShufdContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shufps_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufpsOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd256ShufpsOp,
            UniformReducerAdapterReduceSimd256ShufpsContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_splat_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256SplatOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd256SplatOp,
            UniformReducerAdapterReduceSimd256SplatContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_ternary_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256TernaryOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd256TernaryOp,
            UniformReducerAdapterReduceSimd256TernaryContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_unary_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnaryOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd256UnaryOp,
            UniformReducerAdapterReduceSimd256UnaryContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_unpack_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnpackOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Simd256UnpackOp,
            UniformReducerAdapterReduceSimd256UnpackContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd_pack128_to256_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SimdPack128To256Op,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            SimdPack128To256Op,
            UniformReducerAdapterReduceSimdPack128To256Continuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_stack_pointer_greater_than_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackPointerGreaterThanOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StackPointerGreaterThanOp,
            UniformReducerAdapterReduceStackPointerGreaterThanContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_stack_slot_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackSlotOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StackSlotOp,
            UniformReducerAdapterReduceStackSlotContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_static_assert_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StaticAssertOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StaticAssertOp,
            UniformReducerAdapterReduceStaticAssertContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StoreOp,
            UniformReducerAdapterReduceStoreContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_data_view_element_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreDataViewElementOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StoreDataViewElementOp,
            UniformReducerAdapterReduceStoreDataViewElementContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_message_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreMessageOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StoreMessageOp,
            UniformReducerAdapterReduceStoreMessageContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_typed_element_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreTypedElementOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StoreTypedElementOp,
            UniformReducerAdapterReduceStoreTypedElementContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_as_wtf16_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAsWtf16Op,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StringAsWtf16Op,
            UniformReducerAdapterReduceStringAsWtf16Continuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_at_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAtOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StringAtOp,
            UniformReducerAdapterReduceStringAtContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_comparison_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringComparisonOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StringComparisonOp,
            UniformReducerAdapterReduceStringComparisonContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_concat_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringConcatOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StringConcatOp,
            UniformReducerAdapterReduceStringConcatContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_from_code_point_at_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StringFromCodePointAtOp,
            UniformReducerAdapterReduceStringFromCodePointAtContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_index_of_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringIndexOfOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StringIndexOfOp,
            UniformReducerAdapterReduceStringIndexOfContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_length_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringLengthOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StringLengthOp,
            UniformReducerAdapterReduceStringLengthContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_locale_compare_intl_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringLocaleCompareIntlOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StringLocaleCompareIntlOp,
            UniformReducerAdapterReduceStringLocaleCompareIntlContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_or_oddball_strict_equal_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StringOrOddballStrictEqualOp,
            UniformReducerAdapterReduceStringOrOddballStrictEqualContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_prepare_for_get_code_unit_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StringPrepareForGetCodeUnitOp,
            UniformReducerAdapterReduceStringPrepareForGetCodeUnitContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_slice_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSliceOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StringSliceOp,
            UniformReducerAdapterReduceStringSliceContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_substring_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSubstringOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StringSubstringOp,
            UniformReducerAdapterReduceStringSubstringContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_to_case_intl_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringToCaseIntlOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StringToCaseIntlOp,
            UniformReducerAdapterReduceStringToCaseIntlContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_atomic_rmw_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructAtomicRMWOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StructAtomicRMWOp,
            UniformReducerAdapterReduceStructAtomicRMWContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_get_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructGetOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StructGetOp,
            UniformReducerAdapterReduceStructGetContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_set_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructSetOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            StructSetOp,
            UniformReducerAdapterReduceStructSetContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_switch_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SwitchOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            SwitchOp,
            UniformReducerAdapterReduceSwitchContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TaggedBitcastOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            TaggedBitcastOp,
            UniformReducerAdapterReduceTaggedBitcastContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tail_call_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TailCallOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            TailCallOp,
            UniformReducerAdapterReduceTailCallContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_to_number_or_numeric_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ToNumberOrNumericOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            ToNumberOrNumericOp,
            UniformReducerAdapterReduceToNumberOrNumericContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_and_store_array_element_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            TransitionAndStoreArrayElementOp,
            UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            TransitionElementsKindOp,
            UniformReducerAdapterReduceTransitionElementsKindContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_or_check_map_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            TransitionElementsKindOrCheckMapOp,
            UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_trap_if_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TrapIfOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            TrapIfOp,
            UniformReducerAdapterReduceTrapIfContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_untagged_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            TruncateJSPrimitiveToUntaggedOp,
            UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_word32_or_deopt_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            TruncateJSPrimitiveToWord32OrDeoptOp,
            UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_try_change_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TryChangeOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            TryChangeOp,
            UniformReducerAdapterReduceTryChangeContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_typed_array_length_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TypedArrayLengthOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            TypedArrayLengthOp,
            UniformReducerAdapterReduceTypedArrayLengthContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_unreachable_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const UnreachableOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            UnreachableOp,
            UniformReducerAdapterReduceUnreachableContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_allocate_array_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateArrayOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WasmAllocateArrayOp,
            UniformReducerAdapterReduceWasmAllocateArrayContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_allocate_struct_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateStructOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WasmAllocateStructOp,
            UniformReducerAdapterReduceWasmAllocateStructContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_fx_arg_buffer_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmFXArgBufferOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WasmFXArgBufferOp,
            UniformReducerAdapterReduceWasmFXArgBufferContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_inc_coverage_counter_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmIncCoverageCounterOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WasmIncCoverageCounterOp,
            UniformReducerAdapterReduceWasmIncCoverageCounterContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_ref_func_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmRefFuncOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WasmRefFuncOp,
            UniformReducerAdapterReduceWasmRefFuncContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_stack_check_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmStackCheckOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WasmStackCheckOp,
            UniformReducerAdapterReduceWasmStackCheckContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_trap_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTrapOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WasmTrapOp,
            UniformReducerAdapterReduceWasmTrapContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_annotation_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeAnnotationOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WasmTypeAnnotationOp,
            UniformReducerAdapterReduceWasmTypeAnnotationContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_cast_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCastOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WasmTypeCastOp,
            UniformReducerAdapterReduceWasmTypeCastContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_check_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCheckOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WasmTypeCheckOp,
            UniformReducerAdapterReduceWasmTypeCheckContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_weak_collection_get_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WeakCollectionGetOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WeakCollectionGetOp,
            UniformReducerAdapterReduceWeakCollectionGetContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word32_pair_binop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word32PairBinopOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Word32PairBinopOp,
            UniformReducerAdapterReduceWord32PairBinopContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add3_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Word64Add3Op,
            UniformReducerAdapterReduceWord64Add3Continuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add_sub128_binop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Word64AddSub128BinopOp,
            UniformReducerAdapterReduceWord64AddSub128BinopContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_mul_wide_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64MulWideOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            Word64MulWideOp,
            UniformReducerAdapterReduceWord64MulWideContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WordBinopOp,
            UniformReducerAdapterReduceWordBinopContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_deopt_on_overflow_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WordBinopDeoptOnOverflowOp,
            UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuation_2<
                EmitProjectionReducerDeadCodeEliminationReducer,
            >,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_unary_dead_code_elimination_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordUnaryOp,
    ) -> OpIndex {
        DeadCodeEliminationReducer::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_input_graph_operation::<
            WordUnaryOp,
            UniformReducerAdapterReduceWordUnaryContinuation_2<EmitProjectionReducerDeadCodeEliminationReducer>,
            UniformReducerAdapterDeadCodeEliminationReducer,
            (),
            AssemblerDeadCodeEliminationReducer,
            list1,
            (),
            (),
            list1,
            (),
            (),
            (),
        >(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>, ig_index, operation
        )
    }

    #[inline]
    pub unsafe fn reduce_is_null_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex {
        Self::reduce_operation_is_null_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_is_root_constant_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: RootIndex,
    ) -> OpIndex {
        Self::reduce_operation_is_root_constant_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_js_stack_check_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        Self::reduce_operation_js_stack_check_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_load_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        Self::reduce_operation_load_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_data_view_element_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        Self::reduce_operation_load_data_view_element_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_dictionary_field_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        Self::reduce_operation_load_dictionary_field_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: TagRange,
    ) -> OpIndex {
        Self::reduce_operation_load_external_pointer_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_load_field_by_index_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_load_field_by_index_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_load_message_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_load_message_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_load_root_register_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        Self::reduce_operation_load_root_register_dead_code_elimination_reducer(this)
    }

    #[inline]
    pub unsafe fn reduce_load_stack_argument_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_load_stack_argument_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_load_stack_pointer_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        Self::reduce_operation_load_stack_pointer_dead_code_elimination_reducer(this)
    }

    #[inline]
    pub unsafe fn reduce_load_trusted_pointer_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: TagRange,
        args_5: i32,
    ) -> OpIndex {
        Self::reduce_operation_load_trusted_pointer_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_typed_element_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        Self::reduce_operation_load_typed_element_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        Self::reduce_operation_major_gc_for_compiler_testing_dead_code_elimination_reducer(this)
    }

    #[inline]
    pub unsafe fn reduce_maybe_grow_fast_elements_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        Self::reduce_operation_maybe_grow_fast_elements_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_memory_barrier_dead_code_elimination_reducer(
        this: *mut Self,
        args: AtomicMemoryOrder,
    ) -> OpIndex {
        Self::reduce_operation_memory_barrier_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_memory_copy_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_memory_copy_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_memory_fill_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_memory_fill_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_new_arguments_elements_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        Self::reduce_operation_new_arguments_elements_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_new_array_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        Self::reduce_operation_new_array_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_new_cons_string_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_new_cons_string_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_null_dead_code_elimination_reducer(this: *mut Self, args: ValueType) -> OpIndex {
        Self::reduce_operation_null_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_object_is_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        Self::reduce_operation_object_is_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_object_is_numeric_value_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_object_is_numeric_value_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_osr_value_dead_code_elimination_reducer(this: *mut Self, args: i32) -> OpIndex {
        Self::reduce_operation_osr_value_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop_op_index_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_overflow_checked_binop_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_unary_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_overflow_checked_unary_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_parameter_dead_code_elimination_reducer(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        Self::reduce_operation_parameter_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_pause_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        Self::reduce_operation_pause_dead_code_elimination_reducer(this)
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_pending_loop_phi_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_phi_dead_code_elimination_reducer(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_phi_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_prepare_for_loop_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: FeedbackSource,
    ) -> OpIndex {
        Self::reduce_operation_prepare_for_loop_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_process_wasm_argument_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_process_wasm_argument_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_projection_any_dead_code_elimination_reducer(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_projection_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_retain_dead_code_elimination_reducer(this: *mut Self, args: OpIndex) -> OpIndex {
        Self::reduce_operation_retain_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_return_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
    ) -> OpIndex {
        Self::reduce_operation_return_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_root_constant_dead_code_elimination_reducer(this: *mut Self, args: RootIndex) -> OpIndex {
        Self::reduce_operation_root_constant_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_runtime_abort_dead_code_elimination_reducer(this: *mut Self, args: AbortReason) -> OpIndex {
        Self::reduce_operation_runtime_abort_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_same_value_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        Self::reduce_operation_same_value_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_select_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        Self::reduce_operation_select_op_index(this, args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_set_continuation_preserved_embedder_data_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_set_continuation_preserved_embedder_data_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_set_stack_pointer_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_set_stack_pointer_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_shift_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_shift_op_index(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_simd128_binop_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd128_binop_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd128_constant_dead_code_elimination_reducer(
        this: *mut Self,
        args: array<u8, 16>,
    ) -> OpIndex {
        Self::reduce_operation_simd128_constant_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_simd128_extract_lane_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        Self::reduce_operation_simd128_extract_lane_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd128_lane_memory_op_index_dead_code_elimination_reducer(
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
        Self::reduce_operation_simd128_lane_memory_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd128_load_pair_deinterleave_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd128_load_pair_deinterleave_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd128_load_transform_op_index_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        Self::reduce_operation_simd128_load_transform_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd128_move_lane_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        Self::reduce_operation_simd128_move_lane_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd128_reduce_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ReduceOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd128_reduce_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd128_replace_lane_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        Self::reduce_operation_simd128_replace_lane_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_simd128_shift_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd128_shift_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd128_shuffle_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        Self::reduce_operation_simd128_shuffle_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_simd128_splat_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128SplatOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd128_splat_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd128_ternary_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd128_ternary_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_simd128_test_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128TestOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd128_test_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd128_unary_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128UnaryOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd128_unary_op_index(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd256_binop_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd256_binop_op_index(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd256_constant_dead_code_elimination_reducer(
        this: *mut Self,
        args: array<u8, 32>,
    ) -> OpIndex {
        Self::reduce_operation_simd256_constant_u8(this, args)
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex {
        Self::reduce_operation_simd256_extract128_lane_op_index(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd256_load_transform_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        Self::reduce_operation_simd256_load_transform_op_index(this, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shift_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd256_shift_op_index(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shufd_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex {
        Self::reduce_operation_simd256_shufd_op_index(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shufps_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: u8,
    ) -> OpIndex {
        Self::reduce_operation_simd256_shufps_op_index(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd256_splat_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256SplatOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd256_splat_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd256_ternary_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd256_ternary_op_index(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_simd256_unary_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256UnaryOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd256_unary_op_index(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_simd256_unpack_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex {
        Self::reduce_operation_simd256_unpack_op_index(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_simd_pack128_to256_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_simd_pack128_to256_op_index(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_stack_pointer_greater_than_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: StackCheckKind,
    ) -> OpIndex {
        Self::reduce_operation_stack_pointer_greater_than_op_index(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_stack_slot_dead_code_elimination_reducer(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: bool,
    ) -> OpIndex {
        Self::reduce_operation_stack_slot_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_static_assert_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: *const i8,
    ) -> OpIndex {
        Self::reduce_operation_static_assert_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_store_dead_code_elimination_reducer(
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
        Self::reduce_operation_store_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }

    #[inline]
    pub unsafe fn reduce_store_data_view_element_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        Self::reduce_operation_store_data_view_element_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_store_message_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_store_message_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_store_typed_element_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        Self::reduce_operation_store_typed_element_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_string_as_wtf16_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_string_as_wtf16_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_string_at_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        Self::reduce_operation_string_at_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_string_comparison_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        Self::reduce_operation_string_comparison_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_string_concat_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_string_concat_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_string_from_code_point_at_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_string_from_code_point_at_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_string_index_of_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_string_index_of_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_string_length_dead_code_elimination_reducer(this: *mut Self, args: OpIndex) -> OpIndex {
        Self::reduce_operation_string_length_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_string_locale_compare_intl_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        Self::reduce_operation_string_locale_compare_intl_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_string_or_oddball_strict_equal_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_string_or_oddball_strict_equal_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_string_prepare_for_get_code_unit_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_string_slice_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_string_slice_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_string_substring_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_string_substring_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_string_to_case_intl_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        Self::reduce_operation_string_to_case_intl_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_struct_atomic_rmw_op_index_dead_code_elimination_reducer(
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
        Self::reduce_operation_struct_atomic_rmw_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }

    #[inline]
    pub unsafe fn reduce_struct_get_op_index_2(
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
        Self::reduce_operation_struct_get_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_struct_set_op_index_2(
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
        Self::reduce_operation_struct_set_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }

    #[inline]
    pub unsafe fn reduce_switch_word32_dead_code_elimination_reducer(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        Self::reduce_operation_switch_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        Self::reduce_operation_tagged_bitcast_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_tail_call_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        Self::reduce_operation_tail_call_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_to_number_or_numeric_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        Self::reduce_operation_to_number_or_numeric_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_transition_and_store_array_element_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        Self::reduce_operation_transition_and_store_array_element_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        Self::reduce_operation_transition_elements_kind_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind_or_check_map_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        Self::reduce_operation_transition_elements_kind_or_check_map_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_trap_if_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        Self::reduce_operation_trap_if_assembler(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        Self::reduce_operation_truncate_js_primitive_to_untagged_dead_code_elimination_reducer(
            this, args, args_2, args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        Self::reduce_operation_truncate_js_primitive_to_word32_or_deopt_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_try_change_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_try_change_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_typed_array_length_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsKind,
    ) -> OpIndex {
        Self::reduce_operation_typed_array_length_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_unreachable_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        Self::reduce_operation_unreachable_dead_code_elimination_reducer(this)
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_array_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
    ) -> OpIndex {
        Self::reduce_operation_wasm_allocate_array_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_struct_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        Self::reduce_operation_wasm_allocate_struct_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_wasm_fx_arg_buffer_dead_code_elimination_reducer(this: *mut Self) -> OpIndex {
        Self::reduce_operation_wasm_fx_arg_buffer_dead_code_elimination_reducer(this)
    }

    #[inline]
    pub unsafe fn reduce_wasm_inc_coverage_counter_dead_code_elimination_reducer(
        this: *mut Self,
        args: usize,
    ) -> OpIndex {
        Self::reduce_operation_wasm_inc_coverage_counter_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_wasm_ref_func_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: u32,
    ) -> OpIndex {
        Self::reduce_operation_wasm_ref_func_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_wasm_stack_check_dead_code_elimination_reducer(
        this: *mut Self,
        args: JSStackCheckOpKind,
    ) -> OpIndex {
        Self::reduce_operation_wasm_stack_check_dead_code_elimination_reducer(this, args)
    }

    #[inline]
    pub unsafe fn reduce_wasm_trap_dead_code_elimination_reducer(
        this: *mut Self,
        args: OptionalOpIndex,
        args_2: TrapId,
    ) -> OpIndex {
        Self::reduce_operation_wasm_trap_assembler(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_annotation_op_index_2(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        Self::reduce_operation_wasm_type_annotation_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        Self::reduce_operation_wasm_type_cast_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        Self::reduce_operation_wasm_type_check_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_weak_collection_get_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_weak_collection_get_dead_code_elimination_reducer(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_word32_pair_binop_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        Self::reduce_operation_word32_pair_binop_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_word64_add3_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        Self::reduce_operation_word64_add3_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop_op_index_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        Self::reduce_operation_word64_add_sub128_binop_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_word64_mul_wide_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        Self::reduce_operation_word64_mul_wide_dead_code_elimination_reducer(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_word_binop_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_word_binop_dead_code_elimination_reducer(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow_op_index_dead_code_elimination_reducer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        Self::reduce_operation_word_binop_deopt_on_overflow_dead_code_elimination_reducer(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_word_unary_op_index_2(
        this: *mut Self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        Self::reduce_operation_word_unary_dead_code_elimination_reducer(this, args, args_2, args_3)
    }
}

impl UniformReducerAdapterMachineLoweringReducer {
    #[inline]
    pub unsafe fn reduce_assume_map_emit_projection_reducer(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        EmitProjectionReducerMachineLoweringReducer::reduce_operation_assume_map::<V<HeapObject>>(
            this as *mut EmitProjectionReducerMachineLoweringReducer,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn reduce_retain_emit_projection_reducer(this: *mut Self, args: V<Object>) -> OpIndex {
        EmitProjectionReducerMachineLoweringReducer::reduce_operation_retain::<V<Object>>(
            this as *mut EmitProjectionReducerMachineLoweringReducer,
            args,
        )
    }
}

impl UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer {
    #[inline]
    pub unsafe fn reduce_simd128_ternary_emit_projection_reducer(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: V<WordWithBits<128>>,
        args_3: V<WordWithBits<128>>,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        EmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::reduce_operation_simd128_ternary::<V<WordWithBits<128>>>(this as *mut EmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_word64_mul_wide_emit_projection_reducer(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: V<WordWithBits<64>>,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        EmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::reduce_operation_word64_mul_wide::<V<WordWithBits<64>>>(this as *mut EmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, args, args_2, args_3)
    }
}

impl UniformReducerAdapterLoadStoreSimplificationReducerEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce_make_tuple_emit_projection_reducer(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        EmitProjectionReducerLoadStoreSimplificationReducerEmitProjectionReducer::reduce_operation::<
            ConstVector<V<Any>>,
            0,
        >(this as *mut EmitProjectionReducerLoadStoreSimplificationReducerEmitProjectionReducer, args)
    }
}

impl UniformReducerAdapterVariableReducer {
    #[inline]
    pub unsafe fn reduce_assert_not_null_emit_projection_reducer(
        this: *mut Self,
        args: V<Object>,
        args_2: OptionalV<EagerFrameState>,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_assert_not_null::<V<Object>, OptionalV<EagerFrameState>>(
            this as *mut EmitProjectionReducerVariableReducer,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_bigint_comparison_emit_projection_reducer(
        this: *mut Self,
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_bigint_comparison::<V<BigInt>>(
            this as *mut EmitProjectionReducerVariableReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_emit_projection_reducer(
        this: *mut Self,
        args: V<UnionHeapNumberBigInt_2>,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_convert_js_primitive_to_untagged::<
            V<UnionHeapNumberBigInt_2>,
        >(this as *mut EmitProjectionReducerVariableReducer, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_find_ordered_hash_entry_emit_projection_reducer(
        this: *mut Self,
        args: V<Object>,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_find_ordered_hash_entry::<V<Object>>(
            this as *mut EmitProjectionReducerVariableReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_global_set_emit_projection_reducer(
        this: *mut Self,
        args: V<WasmTrustedInstanceData>,
        args_2: V<Any>,
        args_3: *const WasmGlobal,
    ) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_global_set::<V<WasmTrustedInstanceData>, V<Any>>(
            this as *mut EmitProjectionReducerVariableReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_is_null_emit_projection_reducer(
        this: *mut Self,
        args: V<Object>,
        args_2: ValueType,
    ) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_is_null::<V<Object>>(
            this as *mut EmitProjectionReducerVariableReducer,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn reduce_js_stack_check_emit_projection_reducer(
        this: *mut Self,
        args: V<Context>,
        args_2: OptionalV<LazyFrameState>,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_js_stack_check::<V<Context>, OptionalV<LazyFrameState>>(
            this as *mut EmitProjectionReducerVariableReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd128_extract_lane_emit_projection_reducer(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_simd128_extract_lane::<V<WordWithBits<128>>>(
            this as *mut EmitProjectionReducerVariableReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd256_binop_emit_projection_reducer(
        this: *mut Self,
        args: V<WordWithBits<256>>,
        args_2: V<WordWithBits<256>>,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_simd256_binop::<V<WordWithBits<256>>>(
            this as *mut EmitProjectionReducerVariableReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd256_constant_emit_projection_reducer(this: *mut Self, args: *const u8) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_simd256_constant::<*const u8>(
            this as *mut EmitProjectionReducerVariableReducer,
            args,
        )
    }

    #[inline]
    pub unsafe fn reduce_string_length_emit_projection_reducer(this: *mut Self, args: V<String>) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_string_length::<V<String>>(
            this as *mut EmitProjectionReducerVariableReducer,
            args,
        )
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_struct_emit_projection_reducer(
        this: *mut Self,
        args: V<Map>,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_wasm_allocate_struct::<V<Map>>(
            this as *mut EmitProjectionReducerVariableReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_emit_projection_reducer(
        this: *mut Self,
        args: V<Object>,
        args_2: OptionalV<Map>,
        args_3: OptionalV<EagerFrameState>,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_wasm_type_cast::<
            V<Object>,
            OptionalV<Map>,
            OptionalV<EagerFrameState>,
        >(this as *mut EmitProjectionReducerVariableReducer, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check_emit_projection_reducer(
        this: *mut Self,
        args: V<Object>,
        args_2: OptionalV<Map>,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        EmitProjectionReducerVariableReducer::reduce_operation_wasm_type_check::<V<Object>, OptionalV<Map>>(
            this as *mut EmitProjectionReducerVariableReducer,
            args,
            args_2,
            args_3,
        )
    }
}
