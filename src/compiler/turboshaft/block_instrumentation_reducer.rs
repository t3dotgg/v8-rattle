// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/block-instrumentation-reducer.cc, src/compiler/turboshaft/block-instrumentation-reducer.h

use crate::include::v8_internal::TagRange;
use crate::lib::array::array;
use crate::lib::optional::optional;
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::StrongAlias;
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
    CheckMapsFlag, ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerBlockInstrumentationReducer, AssemblerData, AssemblerOpInterface, Construct, Destroy,
    EmitProjectionReducer, GraphEmitterBlockInstrumentationReducer, ReduceComparison, ReduceFrameState,
    ReduceMakeTuple, ReduceOperation, ReduceOperation_10, ReduceOperation_100, ReduceOperation_101,
    ReduceOperation_102, ReduceOperation_103, ReduceOperation_104, ReduceOperation_105, ReduceOperation_106,
    ReduceOperation_107, ReduceOperation_108, ReduceOperation_109, ReduceOperation_11, ReduceOperation_110,
    ReduceOperation_111, ReduceOperation_112, ReduceOperation_113, ReduceOperation_114, ReduceOperation_115,
    ReduceOperation_116, ReduceOperation_117, ReduceOperation_118, ReduceOperation_119, ReduceOperation_12,
    ReduceOperation_120, ReduceOperation_121, ReduceOperation_123, ReduceOperation_124, ReduceOperation_125,
    ReduceOperation_126, ReduceOperation_127, ReduceOperation_128, ReduceOperation_129, ReduceOperation_13,
    ReduceOperation_130, ReduceOperation_131, ReduceOperation_132, ReduceOperation_133, ReduceOperation_134,
    ReduceOperation_135, ReduceOperation_136, ReduceOperation_137, ReduceOperation_138, ReduceOperation_139,
    ReduceOperation_14, ReduceOperation_140, ReduceOperation_141, ReduceOperation_142, ReduceOperation_143,
    ReduceOperation_144, ReduceOperation_145, ReduceOperation_146, ReduceOperation_147, ReduceOperation_148,
    ReduceOperation_149, ReduceOperation_15, ReduceOperation_150, ReduceOperation_151, ReduceOperation_152,
    ReduceOperation_153, ReduceOperation_154, ReduceOperation_155, ReduceOperation_156, ReduceOperation_157,
    ReduceOperation_158, ReduceOperation_159, ReduceOperation_16, ReduceOperation_160, ReduceOperation_161,
    ReduceOperation_162, ReduceOperation_163, ReduceOperation_164, ReduceOperation_165, ReduceOperation_166,
    ReduceOperation_167, ReduceOperation_168, ReduceOperation_169, ReduceOperation_17, ReduceOperation_170,
    ReduceOperation_171, ReduceOperation_172, ReduceOperation_173, ReduceOperation_174, ReduceOperation_175,
    ReduceOperation_176, ReduceOperation_177, ReduceOperation_178, ReduceOperation_179, ReduceOperation_18,
    ReduceOperation_180, ReduceOperation_181, ReduceOperation_182, ReduceOperation_183, ReduceOperation_187,
    ReduceOperation_188, ReduceOperation_19, ReduceOperation_2, ReduceOperation_20, ReduceOperation_21,
    ReduceOperation_22, ReduceOperation_23, ReduceOperation_24, ReduceOperation_25, ReduceOperation_26,
    ReduceOperation_27, ReduceOperation_28, ReduceOperation_29, ReduceOperation_3, ReduceOperation_30,
    ReduceOperation_31, ReduceOperation_32, ReduceOperation_33, ReduceOperation_34, ReduceOperation_35,
    ReduceOperation_36, ReduceOperation_37, ReduceOperation_38, ReduceOperation_39, ReduceOperation_4,
    ReduceOperation_40, ReduceOperation_41, ReduceOperation_42, ReduceOperation_43, ReduceOperation_44,
    ReduceOperation_45, ReduceOperation_46, ReduceOperation_47, ReduceOperation_48, ReduceOperation_49,
    ReduceOperation_5, ReduceOperation_50, ReduceOperation_51, ReduceOperation_52, ReduceOperation_53,
    ReduceOperation_54, ReduceOperation_55, ReduceOperation_56, ReduceOperation_57, ReduceOperation_58,
    ReduceOperation_59, ReduceOperation_6, ReduceOperation_60, ReduceOperation_61, ReduceOperation_62,
    ReduceOperation_63, ReduceOperation_64, ReduceOperation_65, ReduceOperation_66, ReduceOperation_67,
    ReduceOperation_68, ReduceOperation_69, ReduceOperation_7, ReduceOperation_70, ReduceOperation_71,
    ReduceOperation_72, ReduceOperation_73, ReduceOperation_74, ReduceOperation_75, ReduceOperation_76,
    ReduceOperation_77, ReduceOperation_78, ReduceOperation_79, ReduceOperation_8, ReduceOperation_80,
    ReduceOperation_81, ReduceOperation_82, ReduceOperation_83, ReduceOperation_84, ReduceOperation_85,
    ReduceOperation_86, ReduceOperation_87, ReduceOperation_88, ReduceOperation_89, ReduceOperation_9,
    ReduceOperation_90, ReduceOperation_91, ReduceOperation_92, ReduceOperation_93, ReduceOperation_94,
    ReduceOperation_95, ReduceOperation_96, ReduceOperation_97, ReduceOperation_98, ReduceOperation_99, ReduceRttCanon,
    ReduceShift, ReduceWordBinop, ReducerBase,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Add, Block, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVWord32, LazyFrameState, None_, OpIndex, OptionalOpIndex, OptionalV, UntaggedUnionWord64, V,
    WordWithBits,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOpKind, ArraySetOpKind, AtomicRMWOp, AtomicRMWOpBinOp, AtomicWord32PairOpKind, BigIntBinopOpKind,
    BigIntComparisonOpKind, BigIntUnaryOpKind, BranchOp, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOpKind,
    ComparisonOpKind, ConstantOp, ConstantOpKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOpKind,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DoubleArrayMinMaxOpKind, FastApiCallParameters,
    FindOrderedHashEntryOpKind, FloatBinopOpKind, FloatUnaryOpKind, FrameConstantOpKind, GenericBinopOpKind,
    GenericUnopOpKind, JSStackCheckOpKind, LaneKind, LoadOpKind, NewArrayOpKind, NumericKind,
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
    UniformReducerAdapter, UniformReducerAdapterAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceAbortCSADcheckContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceAllocateContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceAnyConvertExternContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceArgumentsLengthContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceArrayAtomicRMWContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceArrayGetContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceArrayLengthContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceArraySetContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceAssertNotNullContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceAssumeMapContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceAtomicRMWContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceAtomicWord32PairContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceBigIntBinopContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceBigIntComparisonContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceBigIntUnaryContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceBitcastWord32PairToFloat64ContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceBranchContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceCallContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceChangeContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceChangeOrDeoptContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceCheckHomomorphicContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceCheckMaglevTypeContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceCheckMapsContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceCheckTurboshaftTypeOfContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceCheckedClosureContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceCommentContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceCompareMapsContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceComparisonContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceConstantContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceConvertContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceDeadContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceDebugBreakContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceDebugPrintContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceDeoptimizeContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceDeoptimizeIfContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceDoubleArrayMinMaxContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceEnsureWritableFastElementsContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceExternConvertAnyContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceFastApiCallContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceFindOrderedHashEntryContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceFloat64SameValueContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceFloatBinopContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceFloatIsContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceFloatUnaryContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceFrameConstantContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceFrameStateContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceGenericBinopContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceGenericUnopContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceGlobalGetContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceGlobalSetContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceGotoContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceIsNullContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceIsRootConstantContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceJSStackCheckContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceLoadContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceLoadDataViewElementContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceLoadDictionaryFieldContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceLoadExternalPointerContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceLoadFieldByIndexContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceLoadMessageContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceLoadRootRegisterContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceLoadStackArgumentContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceLoadStackPointerContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceLoadTrustedPointerContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceLoadTypedElementContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceMajorGCForCompilerTestingContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceMakeTupleContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceMaybeGrowFastElementsContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceMemoryBarrierContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceMemoryCopyContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceMemoryFillContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceNewArgumentsElementsContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceNewArrayContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceNewConsStringContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceNullContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceObjectIsContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceObjectIsNumericValueContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceOsrValueContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceOverflowCheckedBinopContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceOverflowCheckedUnaryContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReducePauseContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReducePendingLoopPhiContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReducePhiContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReducePrepareForLoopContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceProcessWasmArgumentContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceProjectionContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceRetainContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceReturnContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceRootConstantContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceRttCanonContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceRuntimeAbortContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSameValueContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSelectContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSetStackPointerContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceShiftContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128BinopContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128ConstantContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128ExtractLaneContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128LaneMemoryContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128LoadPairDeinterleaveContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128LoadTransformContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128MoveLaneContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128ReduceContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128ReplaceLaneContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128ShiftContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128ShuffleContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128SplatContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128TernaryContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128TestContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd128UnaryContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd256BinopContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd256ConstantContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd256Extract128LaneContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd256LoadTransformContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd256ShiftContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd256ShufdContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd256ShufpsContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd256SplatContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd256TernaryContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd256UnaryContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimd256UnpackContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSimdPack128To256ContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStackPointerGreaterThanContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStackSlotContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStaticAssertContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStoreContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStoreDataViewElementContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStoreMessageContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStoreTypedElementContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStringAsWtf16ContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStringAtContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStringComparisonContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStringConcatContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStringFromCodePointAtContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStringIndexOfContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStringLengthContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStringLocaleCompareIntlContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStringOrOddballStrictEqualContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStringPrepareForGetCodeUnitContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStringSliceContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStringSubstringContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStringToCaseIntlContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStructAtomicRMWContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStructGetContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceStructSetContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceSwitchContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceTaggedBitcastContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceTailCallContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceToNumberOrNumericContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceTransitionElementsKindContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceTrapIfContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceTryChangeContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceTypedArrayLengthContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceUnreachableContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWasmAllocateArrayContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWasmAllocateStructContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWasmFXArgBufferContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWasmIncCoverageCounterContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWasmRefFuncContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWasmStackCheckContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWasmTrapContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWasmTypeAnnotationContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWasmTypeCastContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWasmTypeCheckContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWeakCollectionGetContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWord32PairBinopContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWord64Add3ContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWord64AddSub128BinopContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWord64MulWideContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWordBinopContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuationAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterReduceWordUnaryContinuationAssemblerBlockInstrumentationReducer,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerBlockInstrumentationReducer;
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
    pub base: UniformReducerAdapterAssemblerBlockInstrumentationReducer,
    pub isolate: *mut Isolate,
    pub data: *mut BasicBlockProfilerData,
    pub on_heap_counters: bool,
    pub operations_emitted_in_current_block: usize,
    pub counters_array_handle: Handle<HeapObject>,
}

impl BlockInstrumentationReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniformReducerAdapterAssemblerBlockInstrumentationReducer::destroy(
            this as *mut UniformReducerAdapterAssemblerBlockInstrumentationReducer,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBlockInstrumentationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBlockInstrumentationReducer
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UniformReducerAdapterAssemblerBlockInstrumentationReducer::construct::<
            AssemblerBlockInstrumentationReducer,
            AssemblerBlockInstrumentationReducer,
            (),
            AssemblerBlockInstrumentationReducer,
            AssemblerBlockInstrumentationReducer,
        >(this as *mut UniformReducerAdapterAssemblerBlockInstrumentationReducer);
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
        ValueNumberingReducerBlockInstrumentationReducer::bind(
            this as *mut ValueNumberingReducerBlockInstrumentationReducer,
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
        UniformReducerAdapterReduceAbortCSADcheckContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        UniformReducerAdapterReduceAllocateContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_any_convert_extern(
        this: *mut Self,
        args: OpIndex,
        args_2: StrongAlias<SharedFlagTag, bool>,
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
        UniformReducerAdapterReduceAnyConvertExternContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceArgumentsLengthContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        args_7: StrongAlias<SharedFlagTag, bool>,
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
        UniformReducerAdapterReduceArrayAtomicRMWContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_get(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional<u8>,
        args_6: StrongAlias<SharedFlagTag, bool>,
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
        UniformReducerAdapterReduceArrayGetContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_length(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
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
        UniformReducerAdapterReduceArrayLengthContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_array_set(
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
        UniformReducerAdapterReduceArraySetContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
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
        UniformReducerAdapterReduceAssertNotNullContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceAssumeMapContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceAtomicRMWContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, 0, { OperationT::<AtomicRMWOp>::OPCODE as u8 }, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), (), { OperationT::<AtomicRMWOp>::OPCODE as u8 }>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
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
        UniformReducerAdapterReduceAtomicWord32PairContinuationAssemblerBlockInstrumentationReducer::new(
            this as *mut LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>,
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
        UniformReducerAdapterReduceBigIntBinopContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceBigIntComparisonContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceBigIntUnaryContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceBitcastWord32PairToFloat64ContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_branch(
        this: *mut Self,
        args: V<WordWithBits<32>>,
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
        UniformReducerAdapterReduceBranchContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<V<WordWithBits<32>>, ValueNumberingReducerBlockInstrumentationReducer, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_call(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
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
        UniformReducerAdapterReduceCallContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<Vector<OpIndex>, ValueNumberingReducerBlockInstrumentationReducer, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5)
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
        UniformReducerAdapterReduceChangeContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, RegisterRepresentation, RegisterRepresentation, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5)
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
        UniformReducerAdapterReduceChangeOrDeoptContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5)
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
        UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceCheckHomomorphicContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5, args_6, args_7)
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
        UniformReducerAdapterReduceCheckMaglevTypeContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maps(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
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
        UniformReducerAdapterReduceCheckMapsContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5, args_6)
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
        UniformReducerAdapterReduceCheckTurboshaftTypeOfContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceCheckedClosureContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceCommentContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), ()>(args)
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
        UniformReducerAdapterReduceCompareMapsContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        GraphEmitterBlockInstrumentationReducer: ReduceComparison<Args0, Args3, (), ()>,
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
        UniformReducerAdapterReduceComparisonContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<Args0, Args3, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_constant<Args1: Copy>(
        this: *mut Self,
        args: ConstantOpKind,
        args_2: Args1,
    ) -> OpIndex
    where
        Graph: Add<ConstantOpKind, Args1, ConstantOp>,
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
        UniformReducerAdapterReduceConstantContinuationAssemblerBlockInstrumentationReducer::new(
            this as *mut LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>,
            >,
        )
        .reduce::<Args1, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceConvertContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5, args_6)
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
        UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5)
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
        UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5)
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
        UniformReducerAdapterReduceDeadContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>()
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
        UniformReducerAdapterReduceDebugBreakContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>()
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
        UniformReducerAdapterReduceDebugPrintContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceDeoptimizeContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), ()>(args, args_2)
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
        UniformReducerAdapterReduceDeoptimizeIfContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceDoubleArrayMinMaxContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceEnsureWritableFastElementsContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceExternConvertAnyContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceFastApiCallContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, Vector<OpIndex>, ValueNumberingReducerBlockInstrumentationReducer, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5, args_6)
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
        UniformReducerAdapterReduceFindOrderedHashEntryContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3)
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
        UniformReducerAdapterReduceFloat64SameValueContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceFloatBinopContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceFloatIsContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceFloatUnaryContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceFrameConstantContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_state<Args0: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        GraphEmitterBlockInstrumentationReducer: ReduceFrameState<Args0, (), (), (), (), (), (), ()>,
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
        UniformReducerAdapterReduceFrameStateContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<Args0, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: StrongAlias<LazyDeoptOnThrowTag, bool>,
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
        UniformReducerAdapterReduceGenericBinopContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_unop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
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
        UniformReducerAdapterReduceGenericUnopContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5)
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
        UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>()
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
        UniformReducerAdapterReduceGlobalGetContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceGlobalSetContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceGotoContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce_2::<ValueNumberingReducerBlockInstrumentationReducer, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2)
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
        UniformReducerAdapterReduceIsNullContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceIsRootConstantContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceJSStackCheckContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3)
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
        UniformReducerAdapterReduceLoadContinuationAssemblerBlockInstrumentationReducer::new(
            this as *mut LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>,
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
        UniformReducerAdapterReduceLoadDataViewElementContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5)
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
        args_9: StrongAlias<LazyDeoptOnThrowTag, bool>,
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
        UniformReducerAdapterReduceLoadDictionaryFieldContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, 0, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer(this: *mut Self, args: OpIndex, args_2: TagRange) -> OpIndex {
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
        UniformReducerAdapterReduceLoadExternalPointerContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, TagRange, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceLoadFieldByIndexContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceLoadMessageContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        UniformReducerAdapterReduceLoadRootRegisterContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>()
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
        UniformReducerAdapterReduceLoadStackArgumentContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceLoadStackPointerContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>()
    }

    #[inline]
    pub unsafe fn reduce_operation_load_trusted_pointer(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: TagRange,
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
        UniformReducerAdapterReduceLoadTrustedPointerContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5)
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
        UniformReducerAdapterReduceLoadTypedElementContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5)
    }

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
        UniformReducerAdapterReduceMajorGCForCompilerTestingContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>()
    }

    #[inline]
    pub unsafe fn reduce_operation_make_tuple<Args0: Copy>(this: *mut Self, args: Args0) -> OpIndex
    where
        GraphEmitterBlockInstrumentationReducer: ReduceMakeTuple<Args0, (), (), (), (), (), (), (), ()>,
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
        UniformReducerAdapterReduceMakeTupleContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<Args0, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args)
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
        UniformReducerAdapterReduceMaybeGrowFastElementsContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5, args_6, args_7)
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
        UniformReducerAdapterReduceMemoryBarrierContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        UniformReducerAdapterReduceMemoryCopyContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceMemoryFillContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceNewArgumentsElementsContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceNewArrayContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceNewConsStringContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceNullContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        UniformReducerAdapterReduceObjectIsContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceObjectIsNumericValueContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceOsrValueContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        UniformReducerAdapterReduceOverflowCheckedBinopContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceOverflowCheckedUnaryContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReducePauseContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>()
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
        UniformReducerAdapterReducePendingLoopPhiContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<ValueNumberingReducerBlockInstrumentationReducer, AssemblerBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReducePhiContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce_op_index::<ValueNumberingReducerBlockInstrumentationReducer, AssemblerBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReducePrepareForLoopContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceProcessWasmArgumentContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce_op_index::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceProjectionContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<V<Any>, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3)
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
        UniformReducerAdapterReduceRetainContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        UniformReducerAdapterReduceReturnContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, Vector<OpIndex>, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), ()>(args, args_2)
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
        UniformReducerAdapterReduceRootConstantContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
    }

    #[inline]
    pub unsafe fn reduce_operation_rtt_canon<Args0: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ModuleTypeIndex,
    ) -> OpIndex
    where
        GraphEmitterBlockInstrumentationReducer: ReduceRttCanon<Args0, (), (), (), (), (), ()>,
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
        UniformReducerAdapterReduceRttCanonContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<Args0, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceRuntimeAbortContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        UniformReducerAdapterReduceSameValueContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceSelectContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, 0, 0, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5, args_6)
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
        UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        UniformReducerAdapterReduceSetStackPointerContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        GraphEmitterBlockInstrumentationReducer: ReduceShift<Args0, Args1, (), (), (), (), (), (), ()>,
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
        UniformReducerAdapterReduceShiftContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<Args0, Args1, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceSimd128BinopContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceSimd128ConstantContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<array<u8, 16>, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        UniformReducerAdapterReduceSimd128ExtractLaneContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceSimd128LaneMemoryContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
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
        UniformReducerAdapterReduceSimd128LoadPairDeinterleaveContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3, args_4)
    }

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
        UniformReducerAdapterReduceSimd128LoadTransformContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5)
    }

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
        UniformReducerAdapterReduceSimd128MoveLaneContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5)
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
        UniformReducerAdapterReduceSimd128ReduceContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceSimd128ReplaceLaneContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceSimd128ShiftContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceSimd128ShuffleContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, array<u8, 16>, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceSimd128SplatContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceSimd128TernaryContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceSimd128TestContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceSimd128UnaryContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceSimd256BinopContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceSimd256ConstantContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<array<u8, 32>, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        UniformReducerAdapterReduceSimd256Extract128LaneContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
    }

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
        UniformReducerAdapterReduceSimd256LoadTransformContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ()>(args, args_2, args_3, args_4, args_5)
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
        UniformReducerAdapterReduceSimd256ShiftContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceSimd256ShufdContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceSimd256ShufpsContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceSimd256SplatContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceSimd256TernaryContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceSimd256UnaryContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceSimd256UnpackContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceSimdPack128To256ContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceStackPointerGreaterThanContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceStackSlotContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceStaticAssertContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceStoreContinuationAssemblerBlockInstrumentationReducer::new(
            this as *mut LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>,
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
        UniformReducerAdapterReduceStoreDataViewElementContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5, args_6)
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
        UniformReducerAdapterReduceStoreMessageContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceStoreTypedElementContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5, args_6)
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
        UniformReducerAdapterReduceStringAsWtf16ContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        UniformReducerAdapterReduceStringAtContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceStringComparisonContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceStringConcatContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceStringFromCodePointAtContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceStringIndexOfContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceStringLengthContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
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
        UniformReducerAdapterReduceStringLocaleCompareIntlContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7)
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
        UniformReducerAdapterReduceStringOrOddballStrictEqualContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceStringPrepareForGetCodeUnitContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), ()>(args)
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
        UniformReducerAdapterReduceStringSliceContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce_op_index::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceStringSubstringContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_string_to_case_intl(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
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
        UniformReducerAdapterReduceStringToCaseIntlContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5)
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
        UniformReducerAdapterReduceStructAtomicRMWContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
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
        UniformReducerAdapterReduceStructGetContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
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
        UniformReducerAdapterReduceStructSetContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }

    #[inline]
    pub unsafe fn reduce_operation_switch(
        this: *mut Self,
        args: V<WordWithBits<32>>,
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
        UniformReducerAdapterReduceSwitchContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<V<WordWithBits<32>>, ValueNumberingReducerBlockInstrumentationReducer, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
    }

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
        UniformReducerAdapterReduceTaggedBitcastContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceTailCallContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, Vector<OpIndex>, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_to_number_or_numeric(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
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
        UniformReducerAdapterReduceToNumberOrNumericContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4, args_5)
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
        UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5, args_6)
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
        UniformReducerAdapterReduceTransitionElementsKindContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceTrapIfContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceTryChangeContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceTypedArrayLengthContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceUnreachableContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), ()>()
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
        UniformReducerAdapterReduceWasmAllocateArrayContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceWasmAllocateStructContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceWasmFXArgBufferContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>()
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
        UniformReducerAdapterReduceWasmIncCoverageCounterContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args)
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
        UniformReducerAdapterReduceWasmRefFuncContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceWasmStackCheckContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, ReducerBase<GraphEmitterBlockInstrumentationReducer>, ReducerBase<GraphEmitterBlockInstrumentationReducer>, (), (), ()>(args)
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
        UniformReducerAdapterReduceWasmTrapContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), ()>(args, args_2)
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
        UniformReducerAdapterReduceWasmTypeAnnotationContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceWasmTypeCastContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OptionalOpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceWasmTypeCheckContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        UniformReducerAdapterReduceWeakCollectionGetContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2)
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
        UniformReducerAdapterReduceWord32PairBinopContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5)
    }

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
        UniformReducerAdapterReduceWord64Add3ContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
    }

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
        UniformReducerAdapterReduceWord64AddSub128BinopContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), GraphEmitterBlockInstrumentationReducer, (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5)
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
        UniformReducerAdapterReduceWord64MulWideContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        GraphEmitterBlockInstrumentationReducer: ReduceWordBinop<Args0, (), ()>,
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
        UniformReducerAdapterReduceWordBinopContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<Args0, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer>(args, args_2, args_3, args_4)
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
        UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3, args_4, args_5, args_6, args_7)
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
        UniformReducerAdapterReduceWordUnaryContinuationAssemblerBlockInstrumentationReducer::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>, EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>, AssemblerBlockInstrumentationReducer, GraphEmitterBlockInstrumentationReducer, (), (), (), ReducerBase<GraphEmitterBlockInstrumentationReducer>>(args, args_2, args_3)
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
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerBlockInstrumentationReducer>::reduce_parameter::<
            EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>,
            AssemblerBlockInstrumentationReducer,
            GraphEmitterBlockInstrumentationReducer,
            (),
            (),
            GraphEmitterBlockInstrumentationReducer,
            (),
            (),
            ReducerBase<GraphEmitterBlockInstrumentationReducer>,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>,
            parameter_index,
            rep,
            debug_name,
        ))
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin(this: *mut Self) -> V<Any> {
        // Skip generic callback as we don't want to emit instrumentation BEFORE
        // this operation.
        V::from_v_object(
            EmitProjectionReducer::<ValueNumberingReducerBlockInstrumentationReducer>::reduce_catch_block_begin_2(
                this as *mut EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_counter_value(this: *mut Self, block_number: i32) -> V<WordWithBits<32>> {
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
                AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::heap_constant_heap_object(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                    (*this).counters_array_handle,
                );
            V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterBlockInstrumentationReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                counter_array.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::uint32(),
                offset_to_counter_value,
            ))
        } else {
            let counter_array =
                AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::word_ptr_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                    BasicBlockProfilerData::counts((*this).data) as usize,
                );
            V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterBlockInstrumentationReducer>,
            >::load_off_heap_i32(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                counter_array.base,
                offset_to_counter_value,
                MemoryRepresentation::uint32(),
            ))
        }
    }

    #[inline]
    pub unsafe fn store_counter_value(this: *mut Self, block_number: i32, value: V<WordWithBits<32>>) {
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
                AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::heap_constant_heap_object(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                    (*this).counters_array_handle,
                );
            AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::store(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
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
                AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::word_ptr_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                    BasicBlockProfilerData::counts((*this).data) as usize,
                );
            AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::store_off_heap(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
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
        let incremented_value =
            AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::word32_add(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                ConstOrVWord32::from_v(value),
                ConstOrVWord32::new(1),
            );
        // Branchless saturation, because we don't want to introduce additional
        // control flow here.
        let overflow = AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::uint32_less_than(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
            ConstOrVWord32::from_v(incremented_value),
            ConstOrVWord32::from_v(value),
        );
        let overflow_mask = AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::word32_sub(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
            ConstOrVWord32::new(0),
            ConstOrVWord32::from_v(overflow),
        );
        let saturated_value =
            AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::word32_bitwise_or(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                ConstOrVWord32::from_v(incremented_value),
                ConstOrVWord32::from_v(overflow_mask),
            );
        // Store the incremented counter value back into the array.
        Self::store_counter_value(this, block_number, saturated_value);
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        let true_id = Block::index((*branch).if_true).id() as i32;
        let false_id = Block::index((*branch).if_false).id() as i32;
        BasicBlockProfilerData::add_branch((*this).data, true_id, false_id);
        V::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducerBlockInstrumentationReducer>::reduce_input_graph_branch(
                this as *mut UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>,
                ig_index.base,
                branch,
            ),
        )
    }
}

impl Destroy for BlockInstrumentationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BlockInstrumentationReducer::destroy(this) }
}

impl Construct<(), (), (), (), (), ()> for BlockInstrumentationReducer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { BlockInstrumentationReducer::construct(this) }
}

impl
    ReduceOperation_79<
        OpIndex,
        UniformReducerAdapterReduceAbortCSADcheckContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_abort_csa_dcheck(this, args)
    }
}

impl
    ReduceOperation_12<
        OpIndex,
        UniformReducerAdapterReduceAllocateContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_allocate(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_129<
        OpIndex,
        UniformReducerAdapterReduceAnyConvertExternContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: StrongAlias<SharedFlagTag, bool>,
        args_3: bool,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_any_convert_extern(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_13<
        UniformReducerAdapterReduceArgumentsLengthContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_arguments_length(this, args, args_2)
    }
}

impl
    ReduceOperation_130<
        OpIndex,
        OpIndex,
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceArrayAtomicRMWContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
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
        BlockInstrumentationReducer::reduce_operation_array_atomic_rmw(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl
    ReduceOperation_131<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceArrayGetContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional<u8>,
        args_6: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_array_get(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl
    ReduceOperation_132<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceArrayLengthContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_array_length(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_133<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceArraySetContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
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
        BlockInstrumentationReducer::reduce_operation_array_set(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl
    ReduceOperation_134<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceAssertNotNullContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_assert_not_null(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_117<
        OpIndex,
        UniformReducerAdapterReduceAssumeMapContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ZoneCompactSet<MapRef>) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_assume_map(this, args, args_2)
    }
}

impl
    ReduceOperation_80<
        OpIndex,
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceAtomicRMWContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
        0,
        0,
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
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
        BlockInstrumentationReducer::reduce_operation_atomic_rmw(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl
    ReduceOperation_81<
        OpIndex,
        OptionalOpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceAtomicWord32PairContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
        0,
        0,
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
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
        BlockInstrumentationReducer::reduce_operation_atomic_word32_pair(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl
    ReduceOperation_14<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceBigIntBinopContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_bigint_binop(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_15<
        OpIndex,
        UniformReducerAdapterReduceBigIntComparisonContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_bigint_comparison(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_16<
        OpIndex,
        UniformReducerAdapterReduceBigIntUnaryContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_bigint_unary(this, args, args_2)
    }
}

impl
    ReduceOperation_82<
        OpIndex,
        UniformReducerAdapterReduceBitcastWord32PairToFloat64ContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_bitcast_word32_pair_to_float64(this, args, args_2)
    }
}

impl
    ReduceOperation_3<
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceBranchContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_branch(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation<
        Vector<OpIndex>,
        UniformReducerAdapterReduceCallContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_call(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_17<
        OpIndex,
        RegisterRepresentation,
        RegisterRepresentation,
        UniformReducerAdapterReduceChangeContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_change(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_18<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceChangeOrDeoptContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_change_or_deopt(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_83<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_check_equals_internalized_string(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_19<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceCheckHomomorphicContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_check_homomorphic(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl
    ReduceOperation_118<
        OpIndex,
        UniformReducerAdapterReduceCheckMaglevTypeContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: NodeType) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_check_maglev_type(this, args, args_2)
    }
}

impl
    ReduceOperation_20<
        OpIndex,
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceCheckMapsContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_check_maps(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl
    ReduceOperation_128<
        UniformReducerAdapterReduceCheckTurboshaftTypeOfContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_check_turboshaft_type_of(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_84<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceCheckedClosureContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_checked_closure(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_85<
        UniformReducerAdapterReduceCommentContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: *const i8) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_comment(this, args)
    }
}

impl
    ReduceOperation_86<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceCompareMapsContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_compare_maps(this, args, args_2, args_3)
    }
}

impl<Args0: Copy, Args3: Copy>
    ReduceOperation_119<
        Args0,
        Args3,
        UniformReducerAdapterReduceComparisonContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
where
    GraphEmitterBlockInstrumentationReducer: ReduceComparison<Args0, Args3, (), ()>,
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
    ReduceOperation_188<Args1, UniformReducerAdapterReduceConstantContinuationAssemblerBlockInstrumentationReducer, ()>
    for BlockInstrumentationReducer
where
    Graph: Add<ConstantOpKind, Args1, ConstantOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ConstantOpKind, args_2: Args1) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_constant::<Args1>(this, args, args_2)
    }
}

impl
    ReduceOperation_87<
        OpIndex,
        UniformReducerAdapterReduceConvertContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_convert(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_88<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_convert_js_primitive_to_object(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_21<
        OpIndex,
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_convert_js_primitive_to_untagged(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_22<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_convert_js_primitive_to_untagged_or_deopt(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    ReduceOperation_23<
        OpIndex,
        UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_convert_untagged_to_js_primitive(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl
    ReduceOperation_24<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_convert_word_to_smi_or_deopt(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl
    ReduceOperation_135<
        UniformReducerAdapterReduceDeadContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex { BlockInstrumentationReducer::reduce_operation_dead(this) }
}

impl
    ReduceOperation_25<
        UniformReducerAdapterReduceDebugBreakContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_debug_break(this)
    }
}

impl
    ReduceOperation_136<
        UniformReducerAdapterReduceDebugPrintContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_debug_print(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_26<
        OpIndex,
        UniformReducerAdapterReduceDeoptimizeContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: *const DeoptimizeParameters) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_deoptimize(this, args, args_2)
    }
}

impl
    ReduceOperation_27<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceDeoptimizeIfContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_deoptimize_if(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_89<
        OpIndex,
        UniformReducerAdapterReduceDoubleArrayMinMaxContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: DoubleArrayMinMaxOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_double_array_min_max(this, args, args_2)
    }
}

impl
    ReduceOperation_28<
        OpIndex,
        UniformReducerAdapterReduceEnsureWritableFastElementsContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_ensure_writable_fast_elements(this, args, args_2)
    }
}

impl
    ReduceOperation_137<
        OpIndex,
        UniformReducerAdapterReduceExternConvertAnyContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: bool) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_extern_convert_any(this, args, args_2)
    }
}

impl
    ReduceOperation_10<
        OpIndex,
        Vector<OpIndex>,
        UniformReducerAdapterReduceFastApiCallContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_fast_api_call(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl
    ReduceOperation_29<
        OpIndex,
        UniformReducerAdapterReduceFindOrderedHashEntryContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_find_ordered_hash_entry(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_30<
        OpIndex,
        UniformReducerAdapterReduceFloat64SameValueContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_float64_same_value(this, args, args_2)
    }
}

impl
    ReduceOperation_120<
        OpIndex,
        UniformReducerAdapterReduceFloatBinopContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_float_binop(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_31<
        OpIndex,
        UniformReducerAdapterReduceFloatIsContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_float_is(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_32<
        OpIndex,
        UniformReducerAdapterReduceFloatUnaryContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_float_unary(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_90<
        UniformReducerAdapterReduceFrameConstantContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_frame_constant(this, args)
    }
}

impl<Args0: Copy>
    ReduceOperation_33<
        Args0,
        UniformReducerAdapterReduceFrameStateContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
where
    GraphEmitterBlockInstrumentationReducer: ReduceFrameState<Args0, (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0, args_2: bool, args_3: *const FrameStateData) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_frame_state::<Args0>(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_34<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceGenericBinopContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_generic_binop(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl
    ReduceOperation_35<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceGenericUnopContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_generic_unop(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_36<
        UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_get_continuation_preserved_embedder_data(this)
    }
}

impl
    ReduceOperation_138<
        OpIndex,
        UniformReducerAdapterReduceGlobalGetContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: *const WasmGlobal) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_global_get(this, args, args_2)
    }
}

impl
    ReduceOperation_139<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceGlobalSetContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: *const WasmGlobal) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_global_set(this, args, args_2, args_3)
    }
}

impl ReduceOperation_2<UniformReducerAdapterReduceGotoContinuationAssemblerBlockInstrumentationReducer, ()>
    for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_goto(this, args, args_2)
    }
}

impl
    ReduceOperation_140<
        OpIndex,
        UniformReducerAdapterReduceIsNullContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_is_null(this, args, args_2)
    }
}

impl
    ReduceOperation_141<
        OpIndex,
        UniformReducerAdapterReduceIsRootConstantContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: RootIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_is_root_constant(this, args, args_2)
    }
}

impl
    ReduceOperation_37<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceJSStackCheckContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_js_stack_check(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_38<
        UniformReducerAdapterReduceLoadContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        0,
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_load(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl
    ReduceOperation_39<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceLoadDataViewElementContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_load_data_view_element(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_4<
        OpIndex,
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceLoadDictionaryFieldContinuationAssemblerBlockInstrumentationReducer,
        0,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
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
        BlockInstrumentationReducer::reduce_operation_load_dictionary_field(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl
    ReduceOperation_40<
        OpIndex,
        TagRange,
        UniformReducerAdapterReduceLoadExternalPointerContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: TagRange) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_load_external_pointer(this, args, args_2)
    }
}

impl
    ReduceOperation_41<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceLoadFieldByIndexContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_load_field_by_index(this, args, args_2)
    }
}

impl
    ReduceOperation_42<
        OpIndex,
        UniformReducerAdapterReduceLoadMessageContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_load_message(this, args)
    }
}

impl
    ReduceOperation_43<
        UniformReducerAdapterReduceLoadRootRegisterContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_load_root_register(this)
    }
}

impl
    ReduceOperation_91<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceLoadStackArgumentContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_load_stack_argument(this, args, args_2)
    }
}

impl
    ReduceOperation_92<
        UniformReducerAdapterReduceLoadStackPointerContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_load_stack_pointer(this)
    }
}

impl
    ReduceOperation_93<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceLoadTrustedPointerContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: TagRange,
        args_5: i32,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_load_trusted_pointer(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_44<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceLoadTypedElementContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_load_typed_element(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_5<
        UniformReducerAdapterReduceMajorGCForCompilerTestingContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_major_gc_for_compiler_testing(this)
    }
}

impl<Args0: Copy>
    ReduceOperation_45<
        Args0,
        UniformReducerAdapterReduceMakeTupleContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
where
    GraphEmitterBlockInstrumentationReducer: ReduceMakeTuple<Args0, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_make_tuple::<Args0>(this, args)
    }
}

impl
    ReduceOperation_46<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceMaybeGrowFastElementsContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_maybe_grow_fast_elements(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl
    ReduceOperation_94<
        UniformReducerAdapterReduceMemoryBarrierContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_memory_barrier(this, args)
    }
}

impl
    ReduceOperation_142<
        UniformReducerAdapterReduceMemoryCopyContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_memory_copy(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_143<
        UniformReducerAdapterReduceMemoryFillContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_memory_fill(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_47<
        OpIndex,
        UniformReducerAdapterReduceNewArgumentsElementsContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: CreateArgumentsType, args_3: i32) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_new_arguments_elements(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_48<
        OpIndex,
        UniformReducerAdapterReduceNewArrayContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_new_array(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_49<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceNewConsStringContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_new_cons_string(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_144<
        UniformReducerAdapterReduceNullContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ValueType) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_null(this, args)
    }
}

impl
    ReduceOperation_50<
        OpIndex,
        UniformReducerAdapterReduceObjectIsContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_object_is(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_95<
        OpIndex,
        UniformReducerAdapterReduceObjectIsNumericValueContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_object_is_numeric_value(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_51<
        UniformReducerAdapterReduceOsrValueContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: i32) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_osr_value(this, args)
    }
}

impl
    ReduceOperation_121<
        OpIndex,
        UniformReducerAdapterReduceOverflowCheckedBinopContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_overflow_checked_binop(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_96<
        OpIndex,
        UniformReducerAdapterReduceOverflowCheckedUnaryContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_overflow_checked_unary(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_145<
        UniformReducerAdapterReducePauseContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex { BlockInstrumentationReducer::reduce_operation_pause(this) }
}

impl
    ReduceOperation_123<
        UniformReducerAdapterReducePendingLoopPhiContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_pending_loop_phi(this, args, args_2)
    }
}

impl ReduceOperation_52<UniformReducerAdapterReducePhiContinuationAssemblerBlockInstrumentationReducer, (), ()>
    for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ConstVector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_phi(this, args, args_2)
    }
}

impl
    ReduceOperation_97<
        OpIndex,
        UniformReducerAdapterReducePrepareForLoopContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_prepare_for_loop(this, args, args_2)
    }
}

impl
    ReduceOperation_124<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceProcessWasmArgumentContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_process_wasm_argument(this, args, args_2)
    }
}

impl
    ReduceOperation_125<
        V<Any>,
        UniformReducerAdapterReduceProjectionContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_projection(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_53<
        OpIndex,
        UniformReducerAdapterReduceRetainContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_retain(this, args)
    }
}

impl
    ReduceOperation_54<
        OpIndex,
        Vector<OpIndex>,
        UniformReducerAdapterReduceReturnContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_return(this, args, args_2)
    }
}

impl
    ReduceOperation_146<
        UniformReducerAdapterReduceRootConstantContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: RootIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_root_constant(this, args)
    }
}

impl<Args0: Copy>
    ReduceOperation_187<
        Args0,
        UniformReducerAdapterReduceRttCanonContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
where
    GraphEmitterBlockInstrumentationReducer: ReduceRttCanon<Args0, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0, args_2: ModuleTypeIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_rtt_canon::<Args0>(this, args, args_2)
    }
}

impl
    ReduceOperation_55<
        UniformReducerAdapterReduceRuntimeAbortContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: AbortReason) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_runtime_abort(this, args)
    }
}

impl
    ReduceOperation_98<
        OpIndex,
        UniformReducerAdapterReduceSameValueContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: SameValueOpMode) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_same_value(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_6<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceSelectContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        0,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_select(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl
    ReduceOperation_56<
        OpIndex,
        UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_set_continuation_preserved_embedder_data(this, args)
    }
}

impl
    ReduceOperation_99<
        OpIndex,
        UniformReducerAdapterReduceSetStackPointerContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_set_stack_pointer(this, args)
    }
}

impl<Args0: Copy, Args1: Copy>
    ReduceOperation_57<
        Args0,
        Args1,
        UniformReducerAdapterReduceShiftContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
where
    GraphEmitterBlockInstrumentationReducer: ReduceShift<Args0, Args1, (), (), (), (), (), (), ()>,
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

impl
    ReduceOperation_100<
        OpIndex,
        UniformReducerAdapterReduceSimd128BinopContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd128BinopOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_binop(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_147<
        array<u8, 16>,
        UniformReducerAdapterReduceSimd128ConstantContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: array<u8, 16>) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_constant(this, args)
    }
}

impl
    ReduceOperation_101<
        OpIndex,
        UniformReducerAdapterReduceSimd128ExtractLaneContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_extract_lane(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_148<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceSimd128LaneMemoryContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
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
        BlockInstrumentationReducer::reduce_operation_simd128_lane_memory(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl
    ReduceOperation_149<
        UniformReducerAdapterReduceSimd128LoadPairDeinterleaveContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_load_pair_deinterleave(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_150<
        OpIndex,
        UniformReducerAdapterReduceSimd128LoadTransformContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_load_transform(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_151<
        UniformReducerAdapterReduceSimd128MoveLaneContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_move_lane(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_152<
        UniformReducerAdapterReduceSimd128ReduceContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128ReduceOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_reduce(this, args, args_2)
    }
}

impl
    ReduceOperation_102<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceSimd128ReplaceLaneContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_replace_lane(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_103<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceSimd128ShiftContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd128ShiftOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_shift(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_153<
        OpIndex,
        array<u8, 16>,
        UniformReducerAdapterReduceSimd128ShuffleContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_shuffle(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_104<
        OpIndex,
        UniformReducerAdapterReduceSimd128SplatContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_splat(this, args, args_2)
    }
}

impl
    ReduceOperation_105<
        OpIndex,
        UniformReducerAdapterReduceSimd128TernaryContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_ternary(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_106<
        OpIndex,
        UniformReducerAdapterReduceSimd128TestContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_test(this, args, args_2)
    }
}

impl
    ReduceOperation_107<
        OpIndex,
        UniformReducerAdapterReduceSimd128UnaryContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd128_unary(this, args, args_2)
    }
}

impl
    ReduceOperation_154<
        OpIndex,
        UniformReducerAdapterReduceSimd256BinopContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd256BinopOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd256_binop(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_155<
        array<u8, 32>,
        UniformReducerAdapterReduceSimd256ConstantContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: array<u8, 32>) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd256_constant(this, args)
    }
}

impl
    ReduceOperation_156<
        OpIndex,
        UniformReducerAdapterReduceSimd256Extract128LaneContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd256_extract128_lane(this, args, args_2)
    }
}

impl
    ReduceOperation_157<
        OpIndex,
        UniformReducerAdapterReduceSimd256LoadTransformContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd256_load_transform(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_158<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceSimd256ShiftContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd256ShiftOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd256_shift(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_159<
        OpIndex,
        UniformReducerAdapterReduceSimd256ShufdContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd256_shufd(this, args, args_2)
    }
}

impl
    ReduceOperation_160<
        OpIndex,
        UniformReducerAdapterReduceSimd256ShufpsContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: u8) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd256_shufps(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_161<
        UniformReducerAdapterReduceSimd256SplatContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd256SplatOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd256_splat(this, args, args_2)
    }
}

impl
    ReduceOperation_162<
        OpIndex,
        UniformReducerAdapterReduceSimd256TernaryContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd256_ternary(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_163<
        OpIndex,
        UniformReducerAdapterReduceSimd256UnaryContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd256UnaryOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd256_unary(this, args, args_2)
    }
}

impl
    ReduceOperation_164<
        OpIndex,
        UniformReducerAdapterReduceSimd256UnpackContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd256_unpack(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_165<
        OpIndex,
        UniformReducerAdapterReduceSimdPack128To256ContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_simd_pack128_to256(this, args, args_2)
    }
}

impl
    ReduceOperation_108<
        OpIndex,
        UniformReducerAdapterReduceStackPointerGreaterThanContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_stack_pointer_greater_than(this, args, args_2)
    }
}

impl
    ReduceOperation_109<
        UniformReducerAdapterReduceStackSlotContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_stack_slot(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_7<
        OpIndex,
        UniformReducerAdapterReduceStaticAssertContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: *const i8) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_static_assert(this, args, args_2)
    }
}

impl
    ReduceOperation_58<
        UniformReducerAdapterReduceStoreContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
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
        BlockInstrumentationReducer::reduce_operation_store(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }
}

impl
    ReduceOperation_59<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStoreDataViewElementContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_store_data_view_element(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    ReduceOperation_60<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStoreMessageContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_store_message(this, args, args_2)
    }
}

impl
    ReduceOperation_61<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStoreTypedElementContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_store_typed_element(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    ReduceOperation_166<
        OpIndex,
        UniformReducerAdapterReduceStringAsWtf16ContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_string_as_wtf16(this, args)
    }
}

impl
    ReduceOperation_62<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringAtContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: StringAtOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_string_at(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_63<
        OpIndex,
        UniformReducerAdapterReduceStringComparisonContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_string_comparison(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_64<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringConcatContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_string_concat(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_110<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringFromCodePointAtContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_string_from_code_point_at(this, args, args_2)
    }
}

impl
    ReduceOperation_65<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringIndexOfContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_string_index_of(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_66<
        OpIndex,
        UniformReducerAdapterReduceStringLengthContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_string_length(this, args)
    }
}

impl
    ReduceOperation_8<
        OpIndex,
        OpIndex,
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringLocaleCompareIntlContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_string_locale_compare_intl(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl
    ReduceOperation_67<
        OpIndex,
        UniformReducerAdapterReduceStringOrOddballStrictEqualContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_string_or_oddball_strict_equal(this, args, args_2)
    }
}

impl
    ReduceOperation_167<
        OpIndex,
        UniformReducerAdapterReduceStringPrepareForGetCodeUnitContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_string_prepare_for_get_code_unit(this, args)
    }
}

impl
    ReduceOperation_126<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringSliceContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_string_slice(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_68<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringSubstringContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_string_substring(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_11<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringToCaseIntlContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_string_to_case_intl(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_168<
        OpIndex,
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceStructAtomicRMWContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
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
        BlockInstrumentationReducer::reduce_operation_struct_atomic_rmw(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl
    ReduceOperation_169<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceStructGetContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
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
        BlockInstrumentationReducer::reduce_operation_struct_get(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl
    ReduceOperation_170<
        OpIndex,
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceStructSetContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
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
        BlockInstrumentationReducer::reduce_operation_struct_set(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

impl
    ReduceOperation_9<
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceSwitchContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_switch(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_69<
        OpIndex,
        UniformReducerAdapterReduceTaggedBitcastContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_tagged_bitcast(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_111<
        OpIndex,
        Vector<OpIndex>,
        UniformReducerAdapterReduceTailCallContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_tail_call(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_70<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceToNumberOrNumericContinuationAssemblerBlockInstrumentationReducer,
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_to_number_or_numeric(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_71<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_transition_and_store_array_element(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    ReduceOperation_112<
        OpIndex,
        UniformReducerAdapterReduceTransitionElementsKindContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ElementsTransition) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_transition_elements_kind(this, args, args_2)
    }
}

impl
    ReduceOperation_72<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_transition_elements_kind_or_check_map(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl
    ReduceOperation_113<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceTrapIfContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_trap_if(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_73<
        OpIndex,
        UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_truncate_js_primitive_to_untagged(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_74<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_truncate_js_primitive_to_word32_or_deopt(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl
    ReduceOperation_114<
        OpIndex,
        UniformReducerAdapterReduceTryChangeContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_try_change(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_115<
        OpIndex,
        UniformReducerAdapterReduceTypedArrayLengthContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_typed_array_length(this, args, args_2)
    }
}

impl
    ReduceOperation_75<
        UniformReducerAdapterReduceUnreachableContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_unreachable(this)
    }
}

impl
    ReduceOperation_171<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceWasmAllocateArrayContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: *const ArrayType) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_wasm_allocate_array(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_172<
        OpIndex,
        UniformReducerAdapterReduceWasmAllocateStructContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_wasm_allocate_struct(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_173<
        UniformReducerAdapterReduceWasmFXArgBufferContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_wasm_fx_arg_buffer(this)
    }
}

impl
    ReduceOperation_174<
        UniformReducerAdapterReduceWasmIncCoverageCounterContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: usize) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_wasm_inc_coverage_counter(this, args)
    }
}

impl
    ReduceOperation_175<
        OpIndex,
        UniformReducerAdapterReduceWasmRefFuncContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: u32) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_wasm_ref_func(this, args, args_2)
    }
}

impl
    ReduceOperation_176<
        UniformReducerAdapterReduceWasmStackCheckContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: JSStackCheckOpKind) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_wasm_stack_check(this, args)
    }
}

impl
    ReduceOperation_177<
        OptionalOpIndex,
        UniformReducerAdapterReduceWasmTrapContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OptionalOpIndex, args_2: TrapId) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_wasm_trap(this, args, args_2)
    }
}

impl
    ReduceOperation_178<
        OpIndex,
        UniformReducerAdapterReduceWasmTypeAnnotationContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_wasm_type_annotation(this, args, args_2)
    }
}

impl
    ReduceOperation_179<
        OpIndex,
        OptionalOpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceWasmTypeCastContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_wasm_type_cast(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_180<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceWasmTypeCheckContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_wasm_type_check(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_76<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceWeakCollectionGetContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_weak_collection_get(this, args, args_2)
    }
}

impl
    ReduceOperation_116<
        OpIndex,
        UniformReducerAdapterReduceWord32PairBinopContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_word32_pair_binop(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_181<
        OpIndex,
        UniformReducerAdapterReduceWord64Add3ContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_word64_add3(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_182<
        OpIndex,
        UniformReducerAdapterReduceWord64AddSub128BinopContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_word64_add_sub128_binop(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl
    ReduceOperation_183<
        OpIndex,
        UniformReducerAdapterReduceWord64MulWideContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_word64_mul_wide(this, args, args_2, args_3)
    }
}

impl<Args0: Copy>
    ReduceOperation_127<Args0, UniformReducerAdapterReduceWordBinopContinuationAssemblerBlockInstrumentationReducer, ()>
    for BlockInstrumentationReducer
where
    GraphEmitterBlockInstrumentationReducer: ReduceWordBinop<Args0, (), ()>,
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

impl
    ReduceOperation_77<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_word_binop_deopt_on_overflow(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl
    ReduceOperation_78<
        OpIndex,
        UniformReducerAdapterReduceWordUnaryContinuationAssemblerBlockInstrumentationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_word_unary(this, args, args_2, args_3)
    }
}

pub unsafe fn create_counters_array(isolate: *mut Isolate) -> Handle<HeapObject> {
    Handle::<HeapObject>::make_heap_object(
        ReadOnlyRoots::from_isolate(isolate).basic_block_counters_marker().base.base,
        isolate,
    )
}
