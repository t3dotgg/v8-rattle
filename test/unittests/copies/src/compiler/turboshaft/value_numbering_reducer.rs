// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/value-numbering-reducer.h

use std::marker::PhantomData;
use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::array::array;
use crate::lib::bit::bit_ceil;
use crate::lib::optional::optional_2;
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1;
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
    AssemblerData, AssemblerOpInterfaceDuplicationOptimizationReducer, AssemblerOpInterfaceValueNumberingReducer,
    EmitProjectionReducer, GraphEmitter, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, V, Word32,
};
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
    Float64SameValueOp, FloatBinopOp, FloatBinopOpKind, FloatIsOp, FloatUnaryOp, FloatUnaryOpKind, FrameConstantOp,
    FrameConstantOpKind, FrameStateOp, GenericBinopOp, GenericBinopOpKind, GenericUnopOp, GenericUnopOpKind,
    GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, GotoOp, IsNullOp, IsRootConstantOp,
    JSStackCheckOp, JSStackCheckOpKind, LaneKind, LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp,
    LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOpKind, LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp,
    LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp, MaybeGrowFastElementsOp, MemoryBarrierOp,
    MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp, NewArrayOp, NewArrayOpKind, NewConsStringOp, NullOp,
    NumericKind, OPERATION_TO_OPCODE_V_ABORT_CSA_DCHECK_OP, OPERATION_TO_OPCODE_V_ALLOCATE_OP,
    OPERATION_TO_OPCODE_V_ANY_CONVERT_EXTERN_OP, OPERATION_TO_OPCODE_V_ARGUMENTS_LENGTH_OP,
    OPERATION_TO_OPCODE_V_ARRAY_ATOMIC_RMW_OP, OPERATION_TO_OPCODE_V_ARRAY_GET_OP,
    OPERATION_TO_OPCODE_V_ARRAY_LENGTH_OP, OPERATION_TO_OPCODE_V_ARRAY_SET_OP,
    OPERATION_TO_OPCODE_V_ASSERT_NOT_NULL_OP, OPERATION_TO_OPCODE_V_ASSUME_MAP_OP, OPERATION_TO_OPCODE_V_ATOMIC_RMW_OP,
    OPERATION_TO_OPCODE_V_ATOMIC_WORD32_PAIR_OP, OPERATION_TO_OPCODE_V_BIGINT_BINOP_OP,
    OPERATION_TO_OPCODE_V_BIGINT_COMPARISON_OP, OPERATION_TO_OPCODE_V_BIGINT_UNARY_OP,
    OPERATION_TO_OPCODE_V_BITCAST_WORD32_PAIR_TO_FLOAT64_OP, OPERATION_TO_OPCODE_V_BRANCH_OP,
    OPERATION_TO_OPCODE_V_CALL_OP, OPERATION_TO_OPCODE_V_CATCH_BLOCK_BEGIN_OP, OPERATION_TO_OPCODE_V_CHANGE_OP,
    OPERATION_TO_OPCODE_V_CHANGE_OR_DEOPT_OP, OPERATION_TO_OPCODE_V_CHECKED_CLOSURE_OP,
    OPERATION_TO_OPCODE_V_CHECK_EQUALS_INTERNALIZED_STRING_OP, OPERATION_TO_OPCODE_V_CHECK_HOMOMORPHIC_OP,
    OPERATION_TO_OPCODE_V_CHECK_MAGLEV_TYPE_OP, OPERATION_TO_OPCODE_V_CHECK_MAPS_OP,
    OPERATION_TO_OPCODE_V_CHECK_TURBOSHAFT_TYPE_OF_OP, OPERATION_TO_OPCODE_V_COMMENT_OP,
    OPERATION_TO_OPCODE_V_COMPARE_MAPS_OP, OPERATION_TO_OPCODE_V_COMPARISON_OP, OPERATION_TO_OPCODE_V_CONSTANT_OP,
    OPERATION_TO_OPCODE_V_CONVERT_JS_PRIMITIVE_TO_OBJECT_OP, OPERATION_TO_OPCODE_V_CONVERT_JS_PRIMITIVE_TO_UNTAGGED_OP,
    OPERATION_TO_OPCODE_V_CONVERT_JS_PRIMITIVE_TO_UNTAGGED_OR_DEOPT_OP, OPERATION_TO_OPCODE_V_CONVERT_OP,
    OPERATION_TO_OPCODE_V_CONVERT_UNTAGGED_TO_JS_PRIMITIVE_OP, OPERATION_TO_OPCODE_V_CONVERT_WORD_TO_SMI_OR_DEOPT_OP,
    OPERATION_TO_OPCODE_V_DEAD_OP, OPERATION_TO_OPCODE_V_DEBUG_BREAK_OP, OPERATION_TO_OPCODE_V_DEBUG_PRINT_OP,
    OPERATION_TO_OPCODE_V_DEOPTIMIZE_IF_OP, OPERATION_TO_OPCODE_V_DEOPTIMIZE_OP,
    OPERATION_TO_OPCODE_V_DOUBLE_ARRAY_MIN_MAX_OP, OPERATION_TO_OPCODE_V_ENSURE_WRITABLE_FAST_ELEMENTS_OP,
    OPERATION_TO_OPCODE_V_EXTERN_CONVERT_ANY_OP, OPERATION_TO_OPCODE_V_FAST_API_CALL_OP,
    OPERATION_TO_OPCODE_V_FIND_ORDERED_HASH_ENTRY_OP, OPERATION_TO_OPCODE_V_FLOAT64_SAME_VALUE_OP,
    OPERATION_TO_OPCODE_V_FLOAT_BINOP_OP, OPERATION_TO_OPCODE_V_FLOAT_IS_OP, OPERATION_TO_OPCODE_V_FLOAT_UNARY_OP,
    OPERATION_TO_OPCODE_V_FRAME_CONSTANT_OP, OPERATION_TO_OPCODE_V_FRAME_STATE_OP,
    OPERATION_TO_OPCODE_V_GENERIC_BINOP_OP, OPERATION_TO_OPCODE_V_GENERIC_UNOP_OP,
    OPERATION_TO_OPCODE_V_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA_OP, OPERATION_TO_OPCODE_V_GLOBAL_GET_OP,
    OPERATION_TO_OPCODE_V_GLOBAL_SET_OP, OPERATION_TO_OPCODE_V_GOTO_OP, OPERATION_TO_OPCODE_V_IS_NULL_OP,
    OPERATION_TO_OPCODE_V_IS_ROOT_CONSTANT_OP, OPERATION_TO_OPCODE_V_JS_STACK_CHECK_OP,
    OPERATION_TO_OPCODE_V_LOAD_DATA_VIEW_ELEMENT_OP, OPERATION_TO_OPCODE_V_LOAD_DICTIONARY_FIELD_OP,
    OPERATION_TO_OPCODE_V_LOAD_EXTERNAL_POINTER_OP, OPERATION_TO_OPCODE_V_LOAD_FIELD_BY_INDEX_OP,
    OPERATION_TO_OPCODE_V_LOAD_MESSAGE_OP, OPERATION_TO_OPCODE_V_LOAD_OP, OPERATION_TO_OPCODE_V_LOAD_ROOT_REGISTER_OP,
    OPERATION_TO_OPCODE_V_LOAD_STACK_ARGUMENT_OP, OPERATION_TO_OPCODE_V_LOAD_STACK_POINTER_OP,
    OPERATION_TO_OPCODE_V_LOAD_TRUSTED_POINTER_OP, OPERATION_TO_OPCODE_V_LOAD_TYPED_ELEMENT_OP,
    OPERATION_TO_OPCODE_V_MAJOR_GC_FOR_COMPILER_TESTING_OP, OPERATION_TO_OPCODE_V_MAYBE_GROW_FAST_ELEMENTS_OP,
    OPERATION_TO_OPCODE_V_MEMORY_BARRIER_OP, OPERATION_TO_OPCODE_V_MEMORY_COPY_OP,
    OPERATION_TO_OPCODE_V_MEMORY_FILL_OP, OPERATION_TO_OPCODE_V_NEW_ARGUMENTS_ELEMENTS_OP,
    OPERATION_TO_OPCODE_V_NEW_ARRAY_OP, OPERATION_TO_OPCODE_V_NEW_CONS_STRING_OP, OPERATION_TO_OPCODE_V_NULL_OP,
    OPERATION_TO_OPCODE_V_OBJECT_IS_NUMERIC_VALUE_OP, OPERATION_TO_OPCODE_V_OBJECT_IS_OP,
    OPERATION_TO_OPCODE_V_OSR_VALUE_OP, OPERATION_TO_OPCODE_V_OVERFLOW_CHECKED_BINOP_OP,
    OPERATION_TO_OPCODE_V_OVERFLOW_CHECKED_UNARY_OP, OPERATION_TO_OPCODE_V_PARAMETER_OP,
    OPERATION_TO_OPCODE_V_PAUSE_OP, OPERATION_TO_OPCODE_V_PENDING_LOOP_PHI_OP, OPERATION_TO_OPCODE_V_PHI_OP,
    OPERATION_TO_OPCODE_V_PREPARE_FOR_LOOP_OP, OPERATION_TO_OPCODE_V_PROCESS_WASM_ARGUMENT_OP,
    OPERATION_TO_OPCODE_V_PROJECTION_OP, OPERATION_TO_OPCODE_V_RETURN_OP, OPERATION_TO_OPCODE_V_ROOT_CONSTANT_OP,
    OPERATION_TO_OPCODE_V_RUNTIME_ABORT_OP, OPERATION_TO_OPCODE_V_SAME_VALUE_OP, OPERATION_TO_OPCODE_V_SELECT_OP,
    OPERATION_TO_OPCODE_V_SET_CONTINUATION_PRESERVED_EMBEDDER_DATA_OP, OPERATION_TO_OPCODE_V_SET_STACK_POINTER_OP,
    OPERATION_TO_OPCODE_V_SHIFT_OP, OPERATION_TO_OPCODE_V_SIMD128_BINOP_OP, OPERATION_TO_OPCODE_V_SIMD128_CONSTANT_OP,
    OPERATION_TO_OPCODE_V_SIMD128_EXTRACT_LANE_OP, OPERATION_TO_OPCODE_V_SIMD128_LANE_MEMORY_OP,
    OPERATION_TO_OPCODE_V_SIMD128_LOAD_PAIR_DEINTERLEAVE_OP, OPERATION_TO_OPCODE_V_SIMD128_LOAD_TRANSFORM_OP,
    OPERATION_TO_OPCODE_V_SIMD128_MOVE_LANE_OP, OPERATION_TO_OPCODE_V_SIMD128_REDUCE_OP,
    OPERATION_TO_OPCODE_V_SIMD128_REPLACE_LANE_OP, OPERATION_TO_OPCODE_V_SIMD128_SHIFT_OP,
    OPERATION_TO_OPCODE_V_SIMD128_SHUFFLE_OP, OPERATION_TO_OPCODE_V_SIMD128_SPLAT_OP,
    OPERATION_TO_OPCODE_V_SIMD128_TERNARY_OP, OPERATION_TO_OPCODE_V_SIMD128_TEST_OP,
    OPERATION_TO_OPCODE_V_SIMD128_UNARY_OP, OPERATION_TO_OPCODE_V_SIMD256_BINOP_OP,
    OPERATION_TO_OPCODE_V_SIMD256_CONSTANT_OP, OPERATION_TO_OPCODE_V_SIMD256_EXTRACT128_LANE_OP,
    OPERATION_TO_OPCODE_V_SIMD256_LOAD_TRANSFORM_OP, OPERATION_TO_OPCODE_V_SIMD256_PERMQ_OP,
    OPERATION_TO_OPCODE_V_SIMD256_SHIFT_OP, OPERATION_TO_OPCODE_V_SIMD256_SHUFD_OP,
    OPERATION_TO_OPCODE_V_SIMD256_SHUFPS_OP, OPERATION_TO_OPCODE_V_SIMD256_SPLAT_OP,
    OPERATION_TO_OPCODE_V_SIMD256_TERNARY_OP, OPERATION_TO_OPCODE_V_SIMD256_UNARY_OP,
    OPERATION_TO_OPCODE_V_SIMD256_UNPACK_OP, OPERATION_TO_OPCODE_V_SIMD_PACK128_TO256_OP,
    OPERATION_TO_OPCODE_V_STACK_POINTER_GREATER_THAN_OP, OPERATION_TO_OPCODE_V_STACK_SLOT_OP,
    OPERATION_TO_OPCODE_V_STATIC_ASSERT_OP, OPERATION_TO_OPCODE_V_STORE_DATA_VIEW_ELEMENT_OP,
    OPERATION_TO_OPCODE_V_STORE_MESSAGE_OP, OPERATION_TO_OPCODE_V_STORE_OP,
    OPERATION_TO_OPCODE_V_STORE_TYPED_ELEMENT_OP, OPERATION_TO_OPCODE_V_STRING_AS_WTF16_OP,
    OPERATION_TO_OPCODE_V_STRING_AT_OP, OPERATION_TO_OPCODE_V_STRING_COMPARISON_OP,
    OPERATION_TO_OPCODE_V_STRING_CONCAT_OP, OPERATION_TO_OPCODE_V_STRING_FROM_CODE_POINT_AT_OP,
    OPERATION_TO_OPCODE_V_STRING_INDEX_OF_OP, OPERATION_TO_OPCODE_V_STRING_LENGTH_OP,
    OPERATION_TO_OPCODE_V_STRING_LOCALE_COMPARE_INTL_OP, OPERATION_TO_OPCODE_V_STRING_OR_ODDBALL_STRICT_EQUAL_OP,
    OPERATION_TO_OPCODE_V_STRING_PREPARE_FOR_GET_CODE_UNIT_OP, OPERATION_TO_OPCODE_V_STRING_SLICE_OP,
    OPERATION_TO_OPCODE_V_STRING_SUBSTRING_OP, OPERATION_TO_OPCODE_V_STRING_TO_CASE_INTL_OP,
    OPERATION_TO_OPCODE_V_STRUCT_ATOMIC_RMW_OP, OPERATION_TO_OPCODE_V_STRUCT_GET_OP,
    OPERATION_TO_OPCODE_V_STRUCT_SET_OP, OPERATION_TO_OPCODE_V_SWITCH_OP, OPERATION_TO_OPCODE_V_TAGGED_BITCAST_OP,
    OPERATION_TO_OPCODE_V_TAIL_CALL_OP, OPERATION_TO_OPCODE_V_TO_NUMBER_OR_NUMERIC_OP,
    OPERATION_TO_OPCODE_V_TRANSITION_AND_STORE_ARRAY_ELEMENT_OP, OPERATION_TO_OPCODE_V_TRANSITION_ELEMENTS_KIND_OP,
    OPERATION_TO_OPCODE_V_TRANSITION_ELEMENTS_KIND_OR_CHECK_MAP_OP, OPERATION_TO_OPCODE_V_TRAP_IF_OP,
    OPERATION_TO_OPCODE_V_TRUNCATE_JS_PRIMITIVE_TO_UNTAGGED_OP,
    OPERATION_TO_OPCODE_V_TRUNCATE_JS_PRIMITIVE_TO_WORD32_OR_DEOPT_OP, OPERATION_TO_OPCODE_V_TRY_CHANGE_OP,
    OPERATION_TO_OPCODE_V_TYPED_ARRAY_LENGTH_OP, OPERATION_TO_OPCODE_V_UNREACHABLE_OP,
    OPERATION_TO_OPCODE_V_WASM_ALLOCATE_ARRAY_OP, OPERATION_TO_OPCODE_V_WASM_ALLOCATE_STRUCT_OP,
    OPERATION_TO_OPCODE_V_WASM_FX_ARG_BUFFER_OP, OPERATION_TO_OPCODE_V_WASM_INC_COVERAGE_COUNTER_OP,
    OPERATION_TO_OPCODE_V_WASM_REF_FUNC_OP, OPERATION_TO_OPCODE_V_WASM_STACK_CHECK_OP,
    OPERATION_TO_OPCODE_V_WASM_TRAP_OP, OPERATION_TO_OPCODE_V_WASM_TYPE_ANNOTATION_OP,
    OPERATION_TO_OPCODE_V_WASM_TYPE_CAST_OP, OPERATION_TO_OPCODE_V_WASM_TYPE_CHECK_OP,
    OPERATION_TO_OPCODE_V_WEAK_COLLECTION_GET_OP, OPERATION_TO_OPCODE_V_WORD32_PAIR_BINOP_OP,
    OPERATION_TO_OPCODE_V_WORD64_ADD3_OP, OPERATION_TO_OPCODE_V_WORD64_ADD_SUB128_BINOP_OP,
    OPERATION_TO_OPCODE_V_WORD64_MUL_WIDE_OP, OPERATION_TO_OPCODE_V_WORD_BINOP_DEOPT_ON_OVERFLOW_OP,
    OPERATION_TO_OPCODE_V_WORD_BINOP_OP, OPERATION_TO_OPCODE_V_WORD_UNARY_OP, OPERATION_T_OPCODE,
    ObjectIsNumericValueOp, ObjectIsOp, ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, OperationT, OsrValueOp,
    OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, OverflowCheckedUnaryOp, OverflowCheckedUnaryOpKind,
    ParameterOp, PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp, ProjectionOp, RetainOp,
    ReturnOp, RootConstantOp, RuntimeAbortOp, SameValueOp, SameValueOpMode, SelectOp, SelectOpImplementation,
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
use crate::src::compiler::turboshaft::sidetable::GrowingBlockSidetable;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    DisableValueNumbering, MAX_EPOCH, ScopeCounter, ValueNumberingReducer, ValueNumberingReducerEntry,
};
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::compiler::turboshaft::fast_hash::{
    fast_hash_combine_block_index_usize, fast_hash_combine_i32_usize,
};
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::map::Map;
use crate::src::objects::objects::ObjectConversion;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerValueNumberingReducer;
use rt::{Place as _, Ptr, Text as _};

impl DisableValueNumbering {
    #[inline]
    pub unsafe fn from_assembler(
        reducer: Ptr<
            DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
        >,
    ) -> Self {
        Self { scopes: Ptr::null() }
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> {
    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerValueNumberingReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn construct(&self) {
        AssemblerOpInterfaceValueNumberingReducer::construct(self);
        self.m().dominator_path = ZoneVector::<Ptr<Block>>::new(self.asm().phase_zone());
        self.m().table = self
            .asm()
            .phase_zone()
            .new_vector::<ValueNumberingReducerEntry<AssemblerOpInterfaceValueNumberingReducer>>(bit_ceil(
                ((self.asm().input_graph().op_id_capacity() / 2) as usize).max(128),
            ));
        self.m().mask = self.table.size().wrapping_sub(1);
        self.m().entry_count = 0;
        self.m().depths_heads =
            ZoneVector::<Ptr<ValueNumberingReducerEntry<AssemblerOpInterfaceValueNumberingReducer>>>::new(
                self.asm().phase_zone(),
            );
        self.m().disabled_scope = ScopeCounter::new();
        self.m().current_epoch = 0;
        self.m().current_gc_epoch = 0;
        self.m().current_block = Ptr::null();
        self.m().block_end_epochs = GrowingBlockSidetable::<i32>::new(self.asm().phase_zone());
        self.m().block_end_gc_epochs = GrowingBlockSidetable::<i32>::new(self.asm().phase_zone());
    }

    #[inline]
    pub unsafe fn reduce_abort_csa_dcheck_op_index(&self, args: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_abort_csa_dcheck_op_index(
                self, args,
            );
        self.update_epoch::<AbortCSADcheckOp, { OPERATION_TO_OPCODE_V_ABORT_CSA_DCHECK_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<AbortCSADcheckOp, false, { OperationT::<AbortCSADcheckOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_allocate_op_index(
        &self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_allocate_args_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<AllocateOp, { OPERATION_TO_OPCODE_V_ALLOCATE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<AllocateOp, false, { OperationT::<AllocateOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_any_convert_extern_op_index(
        &self,
        args: OpIndex,
        args_2: SharedFlag,
        args_3: bool,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_any_convert_extern_op_index(
                self, args, args_2, args_3,
            );
        self.update_epoch::<AnyConvertExternOp, { OPERATION_TO_OPCODE_V_ANY_CONVERT_EXTERN_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<AnyConvertExternOp, false, { OperationT::<AnyConvertExternOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_arguments_length(&self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_arguments_length_2(
            self, args, args_2,
        );
        self.update_epoch::<ArgumentsLengthOp, { OPERATION_TO_OPCODE_V_ARGUMENTS_LENGTH_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ArgumentsLengthOp, false, { OperationT::<ArgumentsLengthOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_array_atomic_rmw(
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
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_array_atomic_rmw_op_index(
                self, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
            );
        self.update_epoch_array_atomic_rmw_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ArrayAtomicRMWOp, false, { OperationT::<ArrayAtomicRMWOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_array_get_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ptr<ArrayType>,
        args_4: bool,
        args_5: optional_2<u8>,
        args_6: SharedFlag,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_array_get_op_index(
            self, args, args_2, args_3, args_4, args_5, args_6,
        );
        self.update_epoch_array_get_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ArrayGetOp, false, { OperationT::<ArrayGetOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_array_length_op_index(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_array_length_op_index(
            self, args, args_2, args_3, args_4,
        );
        self.update_epoch_array_length_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ArrayLengthOp, false, { OperationT::<ArrayLengthOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_array_set_op_index(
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
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_array_set_op_index(
            self, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        );
        self.update_epoch_array_set_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ArraySetOp, false, { OperationT::<ArraySetOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_assert_not_null_op_index(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_assert_not_null_2(
            self, args, args_2, args_3, args_4,
        );
        self.update_epoch::<AssertNotNullOp, { OPERATION_TO_OPCODE_V_ASSERT_NOT_NULL_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<AssertNotNullOp, false, { OperationT::<AssertNotNullOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_assume_map_op_index(&self, args: OpIndex, args_2: ZoneCompactSet<MapRef>) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_assume_map_2(self, args, args_2);
        self.update_epoch::<AssumeMapOp, { OPERATION_TO_OPCODE_V_ASSUME_MAP_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<AssumeMapOp, false, { OperationT::<AssumeMapOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_atomic_rmw_op_index(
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
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_atomic_rmw_op_index(
            self, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        );
        self.update_epoch_atomic_rmw_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<AtomicRMWOp, false, { OperationT::<AtomicRMWOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_atomic_word32_pair_op_index(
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
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_atomic_word32_pair_2(
            self, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        );
        self.update_epoch_atomic_word32_pair_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<AtomicWord32PairOp, false, { OperationT::<AtomicWord32PairOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_bigint_binop_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_bigint_binop_op_index(
            self, args, args_2, args_3, args_4,
        );
        self.update_epoch::<BigIntBinopOp, { OPERATION_TO_OPCODE_V_BIGINT_BINOP_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<BigIntBinopOp, false, { OperationT::<BigIntBinopOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_bigint_comparison_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_bigint_comparison_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<BigIntComparisonOp, { OPERATION_TO_OPCODE_V_BIGINT_COMPARISON_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<BigIntComparisonOp, false, { OperationT::<BigIntComparisonOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_bigint_unary_op_index(&self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_bigint_unary_op_index(
            self, args, args_2,
        );
        self.update_epoch::<BigIntUnaryOp, { OPERATION_TO_OPCODE_V_BIGINT_UNARY_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<BigIntUnaryOp, false, { OperationT::<BigIntUnaryOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_bitcast_word32_pair_to_float64_op_index(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_bitcast_word32_pair_to_float64_2(
                self, args, args_2,
            );
        self.update_epoch::<BitcastWord32PairToFloat64Op, { OPERATION_TO_OPCODE_V_BITCAST_WORD32_PAIR_TO_FLOAT64_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<BitcastWord32PairToFloat64Op, false, { OperationT::<BitcastWord32PairToFloat64Op>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_branch_word32(
        &self,
        args: V<Word32>,
        args_2: Ptr<Block>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_branch(
            self, args, args_2, args_3, args_4,
        )
        .base;
        self.update_epoch::<BranchOp, { OPERATION_TO_OPCODE_V_BRANCH_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_call(
        &self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_call(
            self,
            args,
            args_2,
            args_3.to_vector(),
            args_4,
            args_5,
        )
        .base;
        self.update_epoch_call_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin(&self) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_catch_block_begin(
                self,
            )
            .base;
        self.update_epoch::<CatchBlockBeginOp, { OPERATION_TO_OPCODE_V_CATCH_BLOCK_BEGIN_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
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
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_change_args_2(
            self, args, args_2, args_3, args_4, args_5,
        );
        self.update_epoch::<ChangeOp, { OPERATION_TO_OPCODE_V_CHANGE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ChangeOp, false, { OperationT::<ChangeOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_change_or_deopt_op_index(
                self, args, args_2, args_3, args_4, args_5,
            );
        self.update_epoch::<ChangeOrDeoptOp, { OPERATION_TO_OPCODE_V_CHANGE_OR_DEOPT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ChangeOrDeoptOp, false, { OperationT::<ChangeOrDeoptOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_check_equals_internalized_string_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_check_equals_internalized_string_op_index(self, args, args_2, args_3);
        self.update_epoch::<CheckEqualsInternalizedStringOp, { OPERATION_TO_OPCODE_V_CHECK_EQUALS_INTERNALIZED_STRING_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<CheckEqualsInternalizedStringOp, false, { OperationT::<CheckEqualsInternalizedStringOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_check_homomorphic_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_check_homomorphic_op_index(
                self, args, args_2, args_3, args_4, args_5, args_6, args_7,
            );
        self.update_epoch::<CheckHomomorphicOp, { OPERATION_TO_OPCODE_V_CHECK_HOMOMORPHIC_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<CheckHomomorphicOp, false, { OperationT::<CheckHomomorphicOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_check_maglev_type_op_index(&self, args: OpIndex, args_2: NodeType) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_check_maglev_type_op_index(
                self, args, args_2,
            );
        self.update_epoch::<CheckMaglevTypeOp, { OPERATION_TO_OPCODE_V_CHECK_MAGLEV_TYPE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<CheckMaglevTypeOp, false, { OperationT::<CheckMaglevTypeOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_check_maps_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_check_maps_op_index(
            self, args, args_2, args_3, args_4, args_5, args_6,
        );
        self.update_epoch::<CheckMapsOp, { OPERATION_TO_OPCODE_V_CHECK_MAPS_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<CheckMapsOp, false, { OperationT::<CheckMapsOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_check_turboshaft_type_of(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_check_turboshaft_type_of_2(
                self, args, args_2, args_3, args_4,
            );
        self.update_epoch::<CheckTurboshaftTypeOfOp, { OPERATION_TO_OPCODE_V_CHECK_TURBOSHAFT_TYPE_OF_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<CheckTurboshaftTypeOfOp, false, { OperationT::<CheckTurboshaftTypeOfOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_checked_closure_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle_2<FeedbackCell>,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_checked_closure_op_index(
                self, args, args_2, args_3,
            );
        self.update_epoch::<CheckedClosureOp, { OPERATION_TO_OPCODE_V_CHECKED_CLOSURE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<CheckedClosureOp, false, { OperationT::<CheckedClosureOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_comment(&self, args: Ptr<i8>) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_comment_3(self, args);
        self.update_epoch::<CommentOp, { OPERATION_TO_OPCODE_V_COMMENT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_compare_maps_op_index(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_compare_maps_op_index(
            self, args, args_2, args_3,
        );
        self.update_epoch::<CompareMapsOp, { OPERATION_TO_OPCODE_V_COMPARE_MAPS_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<CompareMapsOp, false, { OperationT::<CompareMapsOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_comparison_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_comparison_3(
            self, args, args_2, args_3, args_4,
        );
        self.update_epoch::<ComparisonOp, { OPERATION_TO_OPCODE_V_COMPARISON_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ComparisonOp, false, { OperationT::<ComparisonOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_constant_constant_op_storage(
        &self,
        args: ConstantOpKind,
        args_2: ConstantOpStorage,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_constant_3::<
            ConstantOpStorage,
        >(self, args, args_2);
        self.update_epoch::<ConstantOp, { OPERATION_TO_OPCODE_V_CONSTANT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ConstantOp, false, { OPERATION_T_OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_convert_op_index(
        &self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_convert_op_index(
            self, args, args_2, args_3,
        );
        self.update_epoch::<ConvertOp, { OPERATION_TO_OPCODE_V_CONVERT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ConvertOp, false, { OperationT::<ConvertOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_object_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_convert_js_primitive_to_object_op_index(self, args, args_2, args_3, args_4);
        self.update_epoch::<ConvertJSPrimitiveToObjectOp, { OPERATION_TO_OPCODE_V_CONVERT_JS_PRIMITIVE_TO_OBJECT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ConvertJSPrimitiveToObjectOp, false, { OperationT::<ConvertJSPrimitiveToObjectOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_op_index(
        &self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_convert_js_primitive_to_untagged_2(self, args, args_2, args_3);
        self.update_epoch::<ConvertJSPrimitiveToUntaggedOp, { OPERATION_TO_OPCODE_V_CONVERT_JS_PRIMITIVE_TO_UNTAGGED_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ConvertJSPrimitiveToUntaggedOp, false, { OperationT::<ConvertJSPrimitiveToUntaggedOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_or_deopt_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_convert_js_primitive_to_untagged_or_deopt_op_index(self, args, args_2, args_3, args_4, args_5, args_6);
        self.update_epoch::<ConvertJSPrimitiveToUntaggedOrDeoptOp, { OPERATION_TO_OPCODE_V_CONVERT_JS_PRIMITIVE_TO_UNTAGGED_OR_DEOPT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ConvertJSPrimitiveToUntaggedOrDeoptOp, false, { OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_convert_untagged_to_js_primitive_op_index(
        &self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_convert_untagged_to_js_primitive_op_index(self, args, args_2, args_3, args_4, args_5);
        self.update_epoch::<ConvertUntaggedToJSPrimitiveOp, { OPERATION_TO_OPCODE_V_CONVERT_UNTAGGED_TO_JS_PRIMITIVE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ConvertUntaggedToJSPrimitiveOp, false, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_convert_word_to_smi_or_deopt_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_convert_word_to_smi_or_deopt_op_index(self, args, args_2, args_3, args_4, args_5);
        self.update_epoch::<ConvertWordToSmiOrDeoptOp, { OPERATION_TO_OPCODE_V_CONVERT_WORD_TO_SMI_OR_DEOPT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ConvertWordToSmiOrDeoptOp, false, { OperationT::<ConvertWordToSmiOrDeoptOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_dead(&self) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_dead_2(self);
        self.update_epoch::<DeadOp, { OPERATION_TO_OPCODE_V_DEAD_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<DeadOp, false, { OperationT::<DeadOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_debug_break(&self) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_debug_break_2(self);
        self.update_epoch::<DebugBreakOp, { OPERATION_TO_OPCODE_V_DEBUG_BREAK_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<DebugBreakOp, false, { OperationT::<DebugBreakOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_debug_print(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_debug_print_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<DebugPrintOp, { OPERATION_TO_OPCODE_V_DEBUG_PRINT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<DebugPrintOp, false, { OperationT::<DebugPrintOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_op_index(&self, args: OpIndex, args_2: Ptr<DeoptimizeParameters>) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_deoptimize_2(self, args, args_2);
        self.update_epoch::<DeoptimizeOp, { OPERATION_TO_OPCODE_V_DEOPTIMIZE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: Ptr<DeoptimizeParameters>,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_deoptimize_if_2(
            self, args, args_2, args_3, args_4,
        );
        self.update_epoch::<DeoptimizeIfOp, { OPERATION_TO_OPCODE_V_DEOPTIMIZE_IF_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find_value_numbering_reducer(result)
    }

    #[inline]
    pub unsafe fn reduce_double_array_min_max_op_index(
        &self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_double_array_min_max_op_index(
                self, args, args_2,
            );
        self.update_epoch::<DoubleArrayMinMaxOp, { OPERATION_TO_OPCODE_V_DOUBLE_ARRAY_MIN_MAX_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<DoubleArrayMinMaxOp, false, { OperationT::<DoubleArrayMinMaxOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_ensure_writable_fast_elements_op_index(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_ensure_writable_fast_elements_op_index(self, args, args_2);
        self.update_epoch::<EnsureWritableFastElementsOp, { OPERATION_TO_OPCODE_V_ENSURE_WRITABLE_FAST_ELEMENTS_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<EnsureWritableFastElementsOp, false, { OperationT::<EnsureWritableFastElementsOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_extern_convert_any_op_index(&self, args: OpIndex, args_2: bool) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_extern_convert_any_op_index(
                self, args, args_2,
            );
        self.update_epoch::<ExternConvertAnyOp, { OPERATION_TO_OPCODE_V_EXTERN_CONVERT_ANY_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ExternConvertAnyOp, false, { OperationT::<ExternConvertAnyOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_fast_api_call_op_index(
        &self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: Ptr<FastApiCallParameters>,
        args_6: Vector<RegisterRepresentation>,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_fast_api_call(
                self,
                args,
                V::from_op_index(args_2),
                args_3,
                args_4.to_vector(),
                args_5,
                args_6,
            );
        self.update_epoch::<FastApiCallOp, { OPERATION_TO_OPCODE_V_FAST_API_CALL_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_find_ordered_hash_entry_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_find_ordered_hash_entry_2(
                self, args, args_2, args_3,
            );
        self.update_epoch_find_ordered_hash_entry_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<FindOrderedHashEntryOp, false, { OperationT::<FindOrderedHashEntryOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_float64_same_value_op_index(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_float64_same_value_op_index(
                self, args, args_2,
            );
        self.update_epoch::<Float64SameValueOp, { OPERATION_TO_OPCODE_V_FLOAT64_SAME_VALUE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Float64SameValueOp, false, { OperationT::<Float64SameValueOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_float_binop_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_float_binop_args_2(
            self, args, args_2, args_3, args_4,
        );
        self.update_epoch::<FloatBinopOp, { OPERATION_TO_OPCODE_V_FLOAT_BINOP_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<FloatBinopOp, false, { OperationT::<FloatBinopOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_float_is_op_index(
        &self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_float_is_op_index(
            self, args, args_2, args_3,
        );
        self.update_epoch::<FloatIsOp, { OPERATION_TO_OPCODE_V_FLOAT_IS_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<FloatIsOp, false, { OperationT::<FloatIsOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_float_unary_op_index(
        &self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_float_unary_args_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<FloatUnaryOp, { OPERATION_TO_OPCODE_V_FLOAT_UNARY_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<FloatUnaryOp, false, { OperationT::<FloatUnaryOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_frame_constant(&self, args: FrameConstantOpKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_frame_constant_3(self, args);
        self.update_epoch::<FrameConstantOp, { OPERATION_TO_OPCODE_V_FRAME_CONSTANT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<FrameConstantOp, false, { OperationT::<FrameConstantOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_frame_state(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_frame_state_4(
            self, args, args_2, args_3,
        );
        self.update_epoch::<FrameStateOp, { OPERATION_TO_OPCODE_V_FRAME_STATE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<FrameStateOp, false, { OperationT::<FrameStateOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_2(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_frame_state_5(
            self, args, args_2, args_3,
        );
        self.update_epoch::<FrameStateOp, { OPERATION_TO_OPCODE_V_FRAME_STATE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<FrameStateOp, false, { OperationT::<FrameStateOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_generic_binop_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_generic_binop_op_index(self, args, args_2, args_3, args_4, args_5, args_6).base;
        self.update_epoch::<GenericBinopOp, { OPERATION_TO_OPCODE_V_GENERIC_BINOP_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_generic_unop_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_generic_unop_op_index(self, args, args_2, args_3, args_4, args_5).base;
        self.update_epoch::<GenericUnopOp, { OPERATION_TO_OPCODE_V_GENERIC_UNOP_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_get_continuation_preserved_embedder_data(&self) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_get_continuation_preserved_embedder_data_2(self);
        self.update_epoch::<GetContinuationPreservedEmbedderDataOp, { OPERATION_TO_OPCODE_V_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<GetContinuationPreservedEmbedderDataOp, false, { OperationT::<GetContinuationPreservedEmbedderDataOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_global_get_op_index(&self, args: OpIndex, args_2: Ptr<WasmGlobal>) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_global_get_op_index(
            self, args, args_2,
        );
        self.update_epoch::<GlobalGetOp, { OPERATION_TO_OPCODE_V_GLOBAL_GET_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<GlobalGetOp, false, { OperationT::<GlobalGetOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_global_set_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ptr<WasmGlobal>,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_global_set_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<GlobalSetOp, { OPERATION_TO_OPCODE_V_GLOBAL_SET_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<GlobalSetOp, false, { OperationT::<GlobalSetOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_goto(&self, args: Ptr<Block>, args_2: bool) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_goto(
            self, args, args_2,
        )
        .base;
        self.update_epoch::<GotoOp, { OPERATION_TO_OPCODE_V_GOTO_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_is_null_op_index(&self, args: OpIndex, args_2: ValueType) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_is_null_2(self, args, args_2);
        self.update_epoch::<IsNullOp, { OPERATION_TO_OPCODE_V_IS_NULL_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<IsNullOp, false, { OperationT::<IsNullOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_is_root_constant(&self, args: OpIndex, args_2: RootIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_is_root_constant_op_index(
                self, args, args_2,
            );
        self.update_epoch::<IsRootConstantOp, { OPERATION_TO_OPCODE_V_IS_ROOT_CONSTANT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<IsRootConstantOp, false, { OperationT::<IsRootConstantOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_js_stack_check_op_index(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_js_stack_check_2(
            self, args, args_2, args_3,
        );
        self.update_epoch_js_stack_check_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<JSStackCheckOp, false, { OperationT::<JSStackCheckOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_load(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_load_3::<
            { OperationT::<LoadOp>::OPCODE as u8 },
        >(self, args, args_2, args_3, args_4, args_5, args_6, args_7);
        self.update_epoch_load_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<LoadOp, false, { OperationT::<LoadOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_load_data_view_element_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_load_data_view_element_op_index(
                self, args, args_2, args_3, args_4, args_5,
            );
        self.update_epoch::<LoadDataViewElementOp, { OPERATION_TO_OPCODE_V_LOAD_DATA_VIEW_ELEMENT_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<LoadDataViewElementOp, false, { OperationT::<LoadDataViewElementOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_load_dictionary_field_op_index(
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
        let next_index = self.asm().output_graph().next_operation_index();
        let result = ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_load_dictionary_field_op_index(self, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9).base;
        self.update_epoch::<LoadDictionaryFieldOp, { OPERATION_TO_OPCODE_V_LOAD_DICTIONARY_FIELD_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer_op_index(
        &self,
        args: OpIndex,
        args_2: CppHeapPointerTagRange,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_load_external_pointer_args_2(
                self, args, args_2,
            );
        self.update_epoch::<LoadExternalPointerOp, { OPERATION_TO_OPCODE_V_LOAD_EXTERNAL_POINTER_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<LoadExternalPointerOp, false, { OperationT::<LoadExternalPointerOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_load_field_by_index_op_index(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_load_field_by_index_op_index(
                self, args, args_2,
            );
        self.update_epoch::<LoadFieldByIndexOp, { OPERATION_TO_OPCODE_V_LOAD_FIELD_BY_INDEX_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<LoadFieldByIndexOp, false, { OperationT::<LoadFieldByIndexOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_load_message_op_index(&self, args: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_load_message_op_index(
            self, args,
        );
        self.update_epoch::<LoadMessageOp, { OPERATION_TO_OPCODE_V_LOAD_MESSAGE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<LoadMessageOp, false, { OperationT::<LoadMessageOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_load_root_register(&self) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_load_root_register_3(self);
        self.update_epoch::<LoadRootRegisterOp, { OPERATION_TO_OPCODE_V_LOAD_ROOT_REGISTER_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<LoadRootRegisterOp, false, { OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_load_stack_argument_op_index(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_load_stack_argument_op_index(
                self, args, args_2,
            );
        self.update_epoch::<LoadStackArgumentOp, { OPERATION_TO_OPCODE_V_LOAD_STACK_ARGUMENT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<LoadStackArgumentOp, false, { OperationT::<LoadStackArgumentOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_load_stack_pointer(&self) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_load_stack_pointer_2(self);
        self.update_epoch::<LoadStackPointerOp, { OPERATION_TO_OPCODE_V_LOAD_STACK_POINTER_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<LoadStackPointerOp, false, { OperationT::<LoadStackPointerOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_load_trusted_pointer_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_load_trusted_pointer_op_index(
                self, args, args_2, args_3, args_4, args_5,
            );
        self.update_epoch_load_trusted_pointer_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<LoadTrustedPointerOp, false, { OperationT::<LoadTrustedPointerOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_load_typed_element_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_load_typed_element_op_index(
                self, args, args_2, args_3, args_4, args_5,
            );
        self.update_epoch::<LoadTypedElementOp, { OPERATION_TO_OPCODE_V_LOAD_TYPED_ELEMENT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<LoadTypedElementOp, false, { OperationT::<LoadTypedElementOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing(&self) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_major_gc_for_compiler_testing_2(
                self,
            );
        self.update_epoch::<MajorGCForCompilerTestingOp, { OPERATION_TO_OPCODE_V_MAJOR_GC_FOR_COMPILER_TESTING_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<MajorGCForCompilerTestingOp, false, { OperationT::<MajorGCForCompilerTestingOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_maybe_grow_fast_elements_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_maybe_grow_fast_elements_op_index(self, args, args_2, args_3, args_4, args_5, args_6, args_7);
        self.update_epoch::<MaybeGrowFastElementsOp, { OPERATION_TO_OPCODE_V_MAYBE_GROW_FAST_ELEMENTS_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<MaybeGrowFastElementsOp, false, { OperationT::<MaybeGrowFastElementsOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_memory_barrier(&self, args: AtomicMemoryOrder) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_memory_barrier_2(self, args);
        self.update_epoch::<MemoryBarrierOp, { OPERATION_TO_OPCODE_V_MEMORY_BARRIER_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<MemoryBarrierOp, false, { OperationT::<MemoryBarrierOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_memory_copy(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_memory_copy_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<MemoryCopyOp, { OPERATION_TO_OPCODE_V_MEMORY_COPY_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<MemoryCopyOp, false, { OperationT::<MemoryCopyOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_memory_fill(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_memory_fill_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<MemoryFillOp, { OPERATION_TO_OPCODE_V_MEMORY_FILL_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<MemoryFillOp, false, { OperationT::<MemoryFillOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_new_arguments_elements_op_index(
        &self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_new_arguments_elements_op_index(
                self, args, args_2, args_3,
            );
        self.update_epoch::<NewArgumentsElementsOp, { OPERATION_TO_OPCODE_V_NEW_ARGUMENTS_ELEMENTS_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<NewArgumentsElementsOp, false, { OperationT::<NewArgumentsElementsOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_new_array_op_index(
        &self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_new_array_op_index(
            self, args, args_2, args_3,
        );
        self.update_epoch::<NewArrayOp, { OPERATION_TO_OPCODE_V_NEW_ARRAY_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<NewArrayOp, false, { OperationT::<NewArrayOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_new_cons_string_op_index(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_new_cons_string_op_index(
                self, args, args_2, args_3,
            );
        self.update_epoch::<NewConsStringOp, { OPERATION_TO_OPCODE_V_NEW_CONS_STRING_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<NewConsStringOp, false, { OperationT::<NewConsStringOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_null(&self, args: ValueType) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_null_2(self, args);
        self.update_epoch::<NullOp, { OPERATION_TO_OPCODE_V_NULL_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<NullOp, false, { OperationT::<NullOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_object_is_op_index(
        &self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_object_is_op_index(
            self, args, args_2, args_3,
        );
        self.update_epoch::<ObjectIsOp, { OPERATION_TO_OPCODE_V_OBJECT_IS_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ObjectIsOp, false, { OperationT::<ObjectIsOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_object_is_numeric_value_op_index(
        &self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_object_is_numeric_value_op_index(
                self, args, args_2, args_3,
            );
        self.update_epoch::<ObjectIsNumericValueOp, { OPERATION_TO_OPCODE_V_OBJECT_IS_NUMERIC_VALUE_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ObjectIsNumericValueOp, false, { OperationT::<ObjectIsNumericValueOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_osr_value(&self, args: i32) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_osr_value_2(self, args);
        self.update_epoch::<OsrValueOp, { OPERATION_TO_OPCODE_V_OSR_VALUE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<OsrValueOp, false, { OperationT::<OsrValueOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_overflow_checked_binop_args_2(
                self, args, args_2, args_3, args_4,
            );
        self.update_epoch::<OverflowCheckedBinopOp, { OPERATION_TO_OPCODE_V_OVERFLOW_CHECKED_BINOP_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<OverflowCheckedBinopOp, false, { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_unary_op_index(
        &self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_overflow_checked_unary_op_index(
                self, args, args_2, args_3,
            );
        self.update_epoch::<OverflowCheckedUnaryOp, { OPERATION_TO_OPCODE_V_OVERFLOW_CHECKED_UNARY_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<OverflowCheckedUnaryOp, false, { OperationT::<OverflowCheckedUnaryOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_parameter(&self, args: i32, args_2: RegisterRepresentation, args_3: Ptr<i8>) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_parameter_3(
            self, args, args_2, args_3,
        );
        self.update_epoch::<ParameterOp, { OPERATION_TO_OPCODE_V_PARAMETER_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ParameterOp, false, { OperationT::<ParameterOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_pause(&self) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_pause_2(self);
        self.update_epoch::<PauseOp, { OPERATION_TO_OPCODE_V_PAUSE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<PauseOp, false, { OperationT::<PauseOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi(&self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_pending_loop_phi_3(
                self, args, args_2,
            );
        self.update_epoch::<PendingLoopPhiOp, { OPERATION_TO_OPCODE_V_PENDING_LOOP_PHI_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_phi(&self, args: Vector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_phi_3(
            self, args, args_2,
        );
        self.update_epoch::<PhiOp, { OPERATION_TO_OPCODE_V_PHI_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<PhiOp, true, { OperationT::<PhiOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_prepare_for_loop_op_index(&self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_prepare_for_loop_op_index(
                self, args, args_2,
            );
        self.update_epoch::<PrepareForLoopOp, { OPERATION_TO_OPCODE_V_PREPARE_FOR_LOOP_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<PrepareForLoopOp, false, { OperationT::<PrepareForLoopOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_process_wasm_argument_op_index(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_process_wasm_argument_op_index(
                self, args, args_2,
            );
        self.update_epoch::<ProcessWasmArgumentOp, { OPERATION_TO_OPCODE_V_PROCESS_WASM_ARGUMENT_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ProcessWasmArgumentOp, false, { OperationT::<ProcessWasmArgumentOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_projection_any(&self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_projection_2::<0>(
            self, args, args_2, args_3,
        );
        self.update_epoch::<ProjectionOp, { OPERATION_TO_OPCODE_V_PROJECTION_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ProjectionOp, false, { OperationT::<ProjectionOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_retain_op_index(&self, args: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_retain_2(self, args);
        self.update_epoch_retain_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<RetainOp, false, { OperationT::<RetainOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_return_op_index(&self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_return_2(self, args, args_2);
        self.update_epoch::<ReturnOp, { OPERATION_TO_OPCODE_V_RETURN_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_root_constant(&self, args: RootIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_root_constant_2(self, args);
        self.update_epoch::<RootConstantOp, { OPERATION_TO_OPCODE_V_ROOT_CONSTANT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<RootConstantOp, false, { OperationT::<RootConstantOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_runtime_abort(&self, args: AbortReason) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_runtime_abort_2(self, args);
        self.update_epoch::<RuntimeAbortOp, { OPERATION_TO_OPCODE_V_RUNTIME_ABORT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<RuntimeAbortOp, false, { OperationT::<RuntimeAbortOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_same_value_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_same_value_op_index(
            self, args, args_2, args_3,
        );
        self.update_epoch::<SameValueOp, { OPERATION_TO_OPCODE_V_SAME_VALUE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<SameValueOp, false, { OperationT::<SameValueOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_select_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_select_2(
            self, args, args_2, args_3, args_4, args_5, args_6,
        );
        self.update_epoch::<SelectOp, { OPERATION_TO_OPCODE_V_SELECT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<SelectOp, false, { OperationT::<SelectOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_set_continuation_preserved_embedder_data_op_index(&self, args: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_set_continuation_preserved_embedder_data_op_index(self, args);
        self.update_epoch::<SetContinuationPreservedEmbedderDataOp, { OPERATION_TO_OPCODE_V_SET_CONTINUATION_PRESERVED_EMBEDDER_DATA_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<SetContinuationPreservedEmbedderDataOp, false, { OperationT::<SetContinuationPreservedEmbedderDataOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_set_stack_pointer_op_index(&self, args: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_set_stack_pointer_op_index(
                self, args,
            );
        self.update_epoch::<SetStackPointerOp, { OPERATION_TO_OPCODE_V_SET_STACK_POINTER_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<SetStackPointerOp, false, { OperationT::<SetStackPointerOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_shift_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_shift_args_2(
            self, args, args_2, args_3, args_4,
        );
        self.update_epoch::<ShiftOp, { OPERATION_TO_OPCODE_V_SHIFT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<ShiftOp, false, { OperationT::<ShiftOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_binop_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_binop_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<Simd128BinopOp, { OPERATION_TO_OPCODE_V_SIMD128_BINOP_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128BinopOp, false, { OperationT::<Simd128BinopOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_constant_u8(&self, args: array<u8, 16>) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_constant_2::<
            array<u8, 16>,
        >(self, args);
        self.update_epoch::<Simd128ConstantOp, { OPERATION_TO_OPCODE_V_SIMD128_CONSTANT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128ConstantOp, false, { OperationT::<Simd128ConstantOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_extract_lane_op_index(
        &self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_extract_lane_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<Simd128ExtractLaneOp, { OPERATION_TO_OPCODE_V_SIMD128_EXTRACT_LANE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128ExtractLaneOp, false, { OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_lane_memory(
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
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_lane_memory_op_index(
                self, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
            );
        self.update_epoch_simd128_lane_memory_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128LaneMemoryOp, false, { OperationT::<Simd128LaneMemoryOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_load_pair_deinterleave(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_load_pair_deinterleave_2(
                self, args, args_2, args_3, args_4,
            );
        self.update_epoch_simd128_load_pair_deinterleave_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128LoadPairDeinterleaveOp, false, { OperationT::<Simd128LoadPairDeinterleaveOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_load_transform(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_load_transform_2(
                self, args, args_2, args_3, args_4, args_5,
            );
        self.update_epoch_simd128_load_transform_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128LoadTransformOp, false, { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd128_move_lane(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_move_lane_2(
            self, args, args_2, args_3, args_4, args_5,
        );
        self.update_epoch::<Simd128MoveLaneOp, { OPERATION_TO_OPCODE_V_SIMD128_MOVE_LANE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128MoveLaneOp, false, { OperationT::<Simd128MoveLaneOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_reduce(&self, args: OpIndex, args_2: Simd128ReduceOpKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_reduce_2(
            self, args, args_2,
        );
        self.update_epoch::<Simd128ReduceOp, { OPERATION_TO_OPCODE_V_SIMD128_REDUCE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128ReduceOp, false, { OperationT::<Simd128ReduceOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_replace_lane_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_replace_lane_op_index(
                self, args, args_2, args_3, args_4,
            );
        self.update_epoch::<Simd128ReplaceLaneOp, { OPERATION_TO_OPCODE_V_SIMD128_REPLACE_LANE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128ReplaceLaneOp, false, { OperationT::<Simd128ReplaceLaneOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_shift_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_shift_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<Simd128ShiftOp, { OPERATION_TO_OPCODE_V_SIMD128_SHIFT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128ShiftOp, false, { OperationT::<Simd128ShiftOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_shuffle(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_shuffle_2(
            self, args, args_2, args_3, args_4,
        );
        self.update_epoch::<Simd128ShuffleOp, { OPERATION_TO_OPCODE_V_SIMD128_SHUFFLE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128ShuffleOp, false, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_splat_op_index(&self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_splat_2(
            self, args, args_2,
        );
        self.update_epoch::<Simd128SplatOp, { OPERATION_TO_OPCODE_V_SIMD128_SPLAT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128SplatOp, false, { OperationT::<Simd128SplatOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_ternary_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_ternary_2(
            self, args, args_2, args_3, args_4,
        );
        self.update_epoch::<Simd128TernaryOp, { OPERATION_TO_OPCODE_V_SIMD128_TERNARY_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128TernaryOp, false, { OperationT::<Simd128TernaryOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_test_op_index(&self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_test_op_index(
            self, args, args_2,
        );
        self.update_epoch::<Simd128TestOp, { OPERATION_TO_OPCODE_V_SIMD128_TEST_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128TestOp, false, { OperationT::<Simd128TestOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_unary_op_index(&self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd128_unary_2(
            self, args, args_2,
        );
        self.update_epoch::<Simd128UnaryOp, { OPERATION_TO_OPCODE_V_SIMD128_UNARY_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd128UnaryOp, false, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_binop(&self, args: OpIndex, args_2: OpIndex, args_3: Simd256BinopOpKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd256_binop_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<Simd256BinopOp, { OPERATION_TO_OPCODE_V_SIMD256_BINOP_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd256BinopOp, false, { OperationT::<Simd256BinopOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_constant(&self, args: array<u8, 32>) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd256_constant_2::<
            array<u8, 32>,
        >(self, args);
        self.update_epoch::<Simd256ConstantOp, { OPERATION_TO_OPCODE_V_SIMD256_CONSTANT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd256ConstantOp, false, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane_op_index(&self, args: OpIndex, args_2: u8) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd256_extract128_lane_2(
                self, args, args_2,
            );
        self.update_epoch::<Simd256Extract128LaneOp, { OPERATION_TO_OPCODE_V_SIMD256_EXTRACT128_LANE_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd256Extract128LaneOp, false, { OperationT::<Simd256Extract128LaneOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd256_load_transform(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd256_load_transform_op_index(
                self, args, args_2, args_3, args_4, args_5,
            );
        self.update_epoch_simd256_load_transform_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd256LoadTransformOp, false, { OperationT::<Simd256LoadTransformOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd256_permq(&self, args: OpIndex, args_2: u8) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd256_permq_op_index(
            self, args, args_2,
        );
        self.update_epoch::<Simd256PermqOp, { OPERATION_TO_OPCODE_V_SIMD256_PERMQ_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd256PermqOp, false, { OperationT::<Simd256PermqOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shift(&self, args: OpIndex, args_2: OpIndex, args_3: Simd256ShiftOpKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd256_shift_op_index(
            self, args, args_2, args_3,
        );
        self.update_epoch::<Simd256ShiftOp, { OPERATION_TO_OPCODE_V_SIMD256_SHIFT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd256ShiftOp, false, { OperationT::<Simd256ShiftOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shufd(&self, args: OpIndex, args_2: u8) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd256_shufd_op_index(
            self, args, args_2,
        );
        self.update_epoch::<Simd256ShufdOp, { OPERATION_TO_OPCODE_V_SIMD256_SHUFD_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd256ShufdOp, false, { OperationT::<Simd256ShufdOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shufps(&self, args: OpIndex, args_2: OpIndex, args_3: u8) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd256_shufps_op_index(
            self, args, args_2, args_3,
        );
        self.update_epoch::<Simd256ShufpsOp, { OPERATION_TO_OPCODE_V_SIMD256_SHUFPS_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd256ShufpsOp, false, { OperationT::<Simd256ShufpsOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_splat(&self, args: OpIndex, args_2: Simd256SplatOpKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd256_splat_2(
            self, args, args_2,
        );
        self.update_epoch::<Simd256SplatOp, { OPERATION_TO_OPCODE_V_SIMD256_SPLAT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd256SplatOp, false, { OperationT::<Simd256SplatOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_ternary(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd256_ternary_op_index(
                self, args, args_2, args_3, args_4,
            );
        self.update_epoch::<Simd256TernaryOp, { OPERATION_TO_OPCODE_V_SIMD256_TERNARY_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd256TernaryOp, false, { OperationT::<Simd256TernaryOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_unary(&self, args: OpIndex, args_2: Simd256UnaryOpKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd256_unary_op_index(
            self, args, args_2,
        );
        self.update_epoch::<Simd256UnaryOp, { OPERATION_TO_OPCODE_V_SIMD256_UNARY_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd256UnaryOp, false, { OperationT::<Simd256UnaryOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_unpack(&self, args: OpIndex, args_2: OpIndex, args_3: Simd256UnpackOpKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd256_unpack_op_index(
            self, args, args_2, args_3,
        );
        self.update_epoch::<Simd256UnpackOp, { OPERATION_TO_OPCODE_V_SIMD256_UNPACK_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Simd256UnpackOp, false, { OperationT::<Simd256UnpackOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_simd_pack128_to256(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_simd_pack128_to256_op_index(
                self, args, args_2,
            );
        self.update_epoch::<SimdPack128To256Op, { OPERATION_TO_OPCODE_V_SIMD_PACK128_TO256_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<SimdPack128To256Op, false, { OperationT::<SimdPack128To256Op>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_stack_pointer_greater_than_op_index(&self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_stack_pointer_greater_than_op_index(self, args, args_2);
        self.update_epoch::<StackPointerGreaterThanOp, { OPERATION_TO_OPCODE_V_STACK_POINTER_GREATER_THAN_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StackPointerGreaterThanOp, false, { OperationT::<StackPointerGreaterThanOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_stack_slot(&self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_stack_slot_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<StackSlotOp, { OPERATION_TO_OPCODE_V_STACK_SLOT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StackSlotOp, false, { OperationT::<StackSlotOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_static_assert_op_index(&self, args: OpIndex, args_2: Ptr<i8>) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_static_assert_2(
            self, args, args_2,
        );
        self.update_epoch::<StaticAssertOp, { OPERATION_TO_OPCODE_V_STATIC_ASSERT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StaticAssertOp, false, { OperationT::<StaticAssertOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_store(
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
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_store_3(
            self, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        );
        self.update_epoch_store_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StoreOp, false, { OperationT::<StoreOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_store_data_view_element_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_store_data_view_element_op_index(
                self, args, args_2, args_3, args_4, args_5, args_6,
            );
        self.update_epoch::<StoreDataViewElementOp, { OPERATION_TO_OPCODE_V_STORE_DATA_VIEW_ELEMENT_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StoreDataViewElementOp, false, { OperationT::<StoreDataViewElementOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_store_message_op_index(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_store_message_op_index(
            self, args, args_2,
        );
        self.update_epoch::<StoreMessageOp, { OPERATION_TO_OPCODE_V_STORE_MESSAGE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StoreMessageOp, false, { OperationT::<StoreMessageOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_store_typed_element_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_store_typed_element_op_index(
                self, args, args_2, args_3, args_4, args_5, args_6,
            );
        self.update_epoch::<StoreTypedElementOp, { OPERATION_TO_OPCODE_V_STORE_TYPED_ELEMENT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StoreTypedElementOp, false, { OperationT::<StoreTypedElementOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_string_as_wtf16(&self, args: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_string_as_wtf16_2(self, args);
        self.update_epoch::<StringAsWtf16Op, { OPERATION_TO_OPCODE_V_STRING_AS_WTF16_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StringAsWtf16Op, false, { OperationT::<StringAsWtf16Op>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_string_at_op_index(&self, args: OpIndex, args_2: OpIndex, args_3: StringAtOpKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_string_at_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<StringAtOp, { OPERATION_TO_OPCODE_V_STRING_AT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StringAtOp, false, { OperationT::<StringAtOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_string_comparison_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_string_comparison_op_index(
                self, args, args_2, args_3,
            );
        self.update_epoch::<StringComparisonOp, { OPERATION_TO_OPCODE_V_STRING_COMPARISON_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StringComparisonOp, false, { OperationT::<StringComparisonOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_string_concat_op_index(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_string_concat_op_index(
            self, args, args_2, args_3,
        );
        self.update_epoch::<StringConcatOp, { OPERATION_TO_OPCODE_V_STRING_CONCAT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StringConcatOp, false, { OperationT::<StringConcatOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_string_from_code_point_at_op_index(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_string_from_code_point_at_op_index(self, args, args_2);
        self.update_epoch::<StringFromCodePointAtOp, { OPERATION_TO_OPCODE_V_STRING_FROM_CODE_POINT_AT_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StringFromCodePointAtOp, false, { OperationT::<StringFromCodePointAtOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_string_index_of_op_index(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_string_index_of_op_index(
                self, args, args_2, args_3,
            );
        self.update_epoch::<StringIndexOfOp, { OPERATION_TO_OPCODE_V_STRING_INDEX_OF_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StringIndexOfOp, false, { OperationT::<StringIndexOfOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_string_length_op_index(&self, args: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_string_length_2(self, args);
        self.update_epoch::<StringLengthOp, { OPERATION_TO_OPCODE_V_STRING_LENGTH_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StringLengthOp, false, { OperationT::<StringLengthOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_string_locale_compare_intl_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_string_locale_compare_intl_op_index(self, args, args_2, args_3, args_4, args_5, args_6, args_7).base;
        self.update_epoch::<StringLocaleCompareIntlOp, { OPERATION_TO_OPCODE_V_STRING_LOCALE_COMPARE_INTL_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_string_or_oddball_strict_equal_op_index(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_string_or_oddball_strict_equal_op_index(self, args, args_2);
        self.update_epoch::<StringOrOddballStrictEqualOp, { OPERATION_TO_OPCODE_V_STRING_OR_ODDBALL_STRICT_EQUAL_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StringOrOddballStrictEqualOp, false, { OperationT::<StringOrOddballStrictEqualOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit(&self, args: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_string_prepare_for_get_code_unit_op_index(self, args);
        self.update_epoch::<StringPrepareForGetCodeUnitOp, { OPERATION_TO_OPCODE_V_STRING_PREPARE_FOR_GET_CODE_UNIT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_string_slice_op_index(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_string_slice_op_index(
            self, args, args_2, args_3,
        );
        self.update_epoch::<StringSliceOp, { OPERATION_TO_OPCODE_V_STRING_SLICE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StringSliceOp, false, { OperationT::<StringSliceOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_string_substring_op_index(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_string_substring_op_index(
                self, args, args_2, args_3,
            );
        self.update_epoch::<StringSubstringOp, { OPERATION_TO_OPCODE_V_STRING_SUBSTRING_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StringSubstringOp, false, { OperationT::<StringSubstringOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_string_to_case_intl_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_string_to_case_intl_op_index(self, args, args_2, args_3, args_4, args_5).base;
        self.update_epoch::<StringToCaseIntlOp, { OPERATION_TO_OPCODE_V_STRING_TO_CASE_INTL_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_struct_atomic_rmw(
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
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_struct_atomic_rmw_op_index(
                self, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
            );
        self.update_epoch_struct_atomic_rmw_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StructAtomicRMWOp, false, { OperationT::<StructAtomicRMWOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_struct_get_op_index(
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
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_struct_get_2(
            self, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        );
        self.update_epoch_struct_get_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StructGetOp, false, { OperationT::<StructGetOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_struct_set_op_index(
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
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_struct_set_2(
            self, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        );
        self.update_epoch_struct_set_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<StructSetOp, false, { OperationT::<StructSetOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_switch_word32(
        &self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_switch(
            self, args, args_2, args_3, args_4,
        )
        .base;
        self.update_epoch::<SwitchOp, { OPERATION_TO_OPCODE_V_SWITCH_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast_op_index(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_tagged_bitcast_args_2::<
            0,
        >(self, args, args_2, args_3, args_4);
        self.update_epoch_tagged_bitcast_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<TaggedBitcastOp, false, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_tail_call_op_index(
        &self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: Ptr<TSCallDescriptor>,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_tail_call_op_index(
            self, args, args_2, args_3,
        );
        self.update_epoch::<TailCallOp, { OPERATION_TO_OPCODE_V_TAIL_CALL_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_to_number_or_numeric_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::reduce_to_number_or_numeric_op_index(self, args, args_2, args_3, args_4, args_5).base;
        self.update_epoch::<ToNumberOrNumericOp, { OPERATION_TO_OPCODE_V_TO_NUMBER_OR_NUMERIC_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_transition_and_store_array_element_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_transition_and_store_array_element_op_index(self, args, args_2, args_3, args_4, args_5, args_6);
        self.update_epoch::<TransitionAndStoreArrayElementOp, { OPERATION_TO_OPCODE_V_TRANSITION_AND_STORE_ARRAY_ELEMENT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<TransitionAndStoreArrayElementOp, false, { OperationT::<TransitionAndStoreArrayElementOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind_op_index(
        &self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_transition_elements_kind_op_index(self, args, args_2);
        self.update_epoch::<TransitionElementsKindOp, { OPERATION_TO_OPCODE_V_TRANSITION_ELEMENTS_KIND_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<TransitionElementsKindOp, false, { OperationT::<TransitionElementsKindOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind_or_check_map_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_transition_elements_kind_or_check_map_op_index(self, args, args_2, args_3, args_4);
        self.update_epoch::<TransitionElementsKindOrCheckMapOp, { OPERATION_TO_OPCODE_V_TRANSITION_ELEMENTS_KIND_OR_CHECK_MAP_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<TransitionElementsKindOrCheckMapOp, false, { OperationT::<TransitionElementsKindOrCheckMapOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_trap_if_op_index(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_trap_if_2(
            self, args, args_2, args_3, args_4,
        );
        self.update_epoch::<TrapIfOp, { OPERATION_TO_OPCODE_V_TRAP_IF_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<TrapIfOp, false, { OperationT::<TrapIfOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged_op_index(
        &self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_truncate_js_primitive_to_untagged_op_index(self, args, args_2, args_3);
        self.update_epoch::<TruncateJSPrimitiveToUntaggedOp, { OPERATION_TO_OPCODE_V_TRUNCATE_JS_PRIMITIVE_TO_UNTAGGED_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<TruncateJSPrimitiveToUntaggedOp, false, { OperationT::<TruncateJSPrimitiveToUntaggedOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_truncate_js_primitive_to_word32_or_deopt_op_index(self, args, args_2, args_3, args_4);
        self.update_epoch::<TruncateJSPrimitiveToWord32OrDeoptOp, { OPERATION_TO_OPCODE_V_TRUNCATE_JS_PRIMITIVE_TO_WORD32_OR_DEOPT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<TruncateJSPrimitiveToWord32OrDeoptOp, false, { OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_try_change_op_index(
        &self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_try_change_op_index(
            self, args, args_2, args_3, args_4,
        );
        self.update_epoch::<TryChangeOp, { OPERATION_TO_OPCODE_V_TRY_CHANGE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<TryChangeOp, false, { OperationT::<TryChangeOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_typed_array_length_op_index(&self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_typed_array_length_op_index(
                self, args, args_2,
            );
        self.update_epoch::<TypedArrayLengthOp, { OPERATION_TO_OPCODE_V_TYPED_ARRAY_LENGTH_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<TypedArrayLengthOp, false, { OperationT::<TypedArrayLengthOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_unreachable(&self) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_unreachable_3(self);
        self.update_epoch::<UnreachableOp, { OPERATION_TO_OPCODE_V_UNREACHABLE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_array(&self, args: OpIndex, args_2: OpIndex, args_3: Ptr<ArrayType>) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_wasm_allocate_array_op_index(
                self, args, args_2, args_3,
            );
        self.update_epoch::<WasmAllocateArrayOp, { OPERATION_TO_OPCODE_V_WASM_ALLOCATE_ARRAY_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<WasmAllocateArrayOp, false, { OperationT::<WasmAllocateArrayOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_struct(
        &self,
        args: OpIndex,
        args_2: Ptr<StructType>,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_wasm_allocate_struct_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<WasmAllocateStructOp, { OPERATION_TO_OPCODE_V_WASM_ALLOCATE_STRUCT_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<WasmAllocateStructOp, false, { OperationT::<WasmAllocateStructOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_fx_arg_buffer(&self) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_wasm_fx_arg_buffer_2(self);
        self.update_epoch::<WasmFXArgBufferOp, { OPERATION_TO_OPCODE_V_WASM_FX_ARG_BUFFER_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<WasmFXArgBufferOp, false, { OperationT::<WasmFXArgBufferOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_inc_coverage_counter(&self, args: usize) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_wasm_inc_coverage_counter_2(
                self, args,
            );
        self.update_epoch::<WasmIncCoverageCounterOp, { OPERATION_TO_OPCODE_V_WASM_INC_COVERAGE_COUNTER_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<WasmIncCoverageCounterOp, false, { OperationT::<WasmIncCoverageCounterOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_wasm_ref_func_op_index(&self, args: OpIndex, args_2: u32) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_wasm_ref_func_op_index(
            self, args, args_2,
        );
        self.update_epoch::<WasmRefFuncOp, { OPERATION_TO_OPCODE_V_WASM_REF_FUNC_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<WasmRefFuncOp, false, { OperationT::<WasmRefFuncOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_stack_check(&self, args: JSStackCheckOpKind) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_wasm_stack_check_2(self, args);
        self.update_epoch_wasm_stack_check_op(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<WasmStackCheckOp, false, { OperationT::<WasmStackCheckOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_trap_optional_op_index(&self, args: OptionalOpIndex, args_2: TrapId) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_wasm_trap_2::<
            OptionalOpIndex,
        >(self, args, args_2);
        self.update_epoch::<WasmTrapOp, { OPERATION_TO_OPCODE_V_WASM_TRAP_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_annotation_op_index(&self, args: OpIndex, args_2: ValueType) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_wasm_type_annotation_2(
            self, args, args_2,
        );
        self.update_epoch::<WasmTypeAnnotationOp, { OPERATION_TO_OPCODE_V_WASM_TYPE_ANNOTATION_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<WasmTypeAnnotationOp, false, { OperationT::<WasmTypeAnnotationOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_op_index(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_wasm_type_cast_2(
            self, args, args_2, args_3, args_4,
        );
        self.update_epoch::<WasmTypeCastOp, { OPERATION_TO_OPCODE_V_WASM_TYPE_CAST_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<WasmTypeCastOp, false, { OperationT::<WasmTypeCastOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_wasm_type_check_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<WasmTypeCheckOp, { OPERATION_TO_OPCODE_V_WASM_TYPE_CHECK_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<WasmTypeCheckOp, false, { OperationT::<WasmTypeCheckOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_weak_collection_get_op_index(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_weak_collection_get_op_index(
                self, args, args_2,
            );
        self.update_epoch::<WeakCollectionGetOp, { OPERATION_TO_OPCODE_V_WEAK_COLLECTION_GET_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<WeakCollectionGetOp, false, { OperationT::<WeakCollectionGetOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_word32_pair_binop_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_word32_pair_binop_op_index(
                self, args, args_2, args_3, args_4, args_5,
            );
        self.update_epoch::<Word32PairBinopOp, { OPERATION_TO_OPCODE_V_WORD32_PAIR_BINOP_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Word32PairBinopOp, false, { OperationT::<Word32PairBinopOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_word64_add3_op_index(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_word64_add3_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<Word64Add3Op, { OPERATION_TO_OPCODE_V_WORD64_ADD3_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Word64Add3Op, false, { OperationT::<Word64Add3Op>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result =
            GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_word64_add_sub128_binop_2(
                self, args, args_2, args_3, args_4, args_5,
            );
        self.update_epoch::<Word64AddSub128BinopOp, { OPERATION_TO_OPCODE_V_WORD64_ADD_SUB128_BINOP_OP as u8 }>(
            next_index,
        );
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Word64AddSub128BinopOp, false, { OperationT::<Word64AddSub128BinopOp>::OPCODE as u8 }>(
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_word64_mul_wide(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_word64_mul_wide_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<Word64MulWideOp, { OPERATION_TO_OPCODE_V_WORD64_MUL_WIDE_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<Word64MulWideOp, false, { OperationT::<Word64MulWideOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_word_binop_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_word_binop_args_2(
            self, args, args_2, args_3, args_4,
        );
        self.update_epoch::<WordBinopOp, { OPERATION_TO_OPCODE_V_WORD_BINOP_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<WordBinopOp, false, { OperationT::<WordBinopOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_word_binop_deopt_on_overflow_op_index(self, args, args_2, args_3, args_4, args_5, args_6, args_7);
        self.update_epoch::<WordBinopDeoptOnOverflowOp, { OPERATION_TO_OPCODE_V_WORD_BINOP_DEOPT_ON_OVERFLOW_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<WordBinopDeoptOnOverflowOp, false, { OperationT::<WordBinopDeoptOnOverflowOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn reduce_word_unary_op_index(
        &self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        let next_index = self.asm().output_graph().next_operation_index();
        let result = GraphEmitter::<StackBottom<AssemblerValueNumberingReducer, List1>>::reduce_word_unary_2(
            self, args, args_2, args_3,
        );
        self.update_epoch::<WordUnaryOp, { OPERATION_TO_OPCODE_V_WORD_UNARY_OP as u8 }>(next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        self.add_or_find::<WordUnaryOp, false, { OperationT::<WordUnaryOp>::OPCODE as u8 }>(result)
    }

    #[inline]
    pub unsafe fn update_epoch_array_atomic_rmw_op(&self, idx: OpIndex) {
        let effects = OperationT::<ArrayAtomicRMWOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<ArrayAtomicRMWOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_ARRAY_ATOMIC_RMW_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_array_get_op(&self, idx: OpIndex) {
        let effects = OperationT::<ArrayGetOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<ArrayGetOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_ARRAY_GET_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_array_length_op(&self, idx: OpIndex) {
        let effects = OperationT::<ArrayLengthOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<ArrayLengthOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_ARRAY_LENGTH_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_array_set_op(&self, idx: OpIndex) {
        let effects = OperationT::<ArraySetOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<ArraySetOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_ARRAY_SET_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_atomic_rmw_op(&self, idx: OpIndex) {
        let effects = OperationT::<AtomicRMWOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<AtomicRMWOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_ATOMIC_RMW_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_atomic_word32_pair_op(&self, idx: OpIndex) {
        let effects = OperationT::<AtomicWord32PairOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<AtomicWord32PairOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_ATOMIC_WORD32_PAIR_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_call_op(&self, idx: OpIndex) {
        let effects = OperationT::<CallOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<CallOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_CALL_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_find_ordered_hash_entry_op(&self, idx: OpIndex) {
        let effects = OperationT::<FindOrderedHashEntryOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<FindOrderedHashEntryOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_FIND_ORDERED_HASH_ENTRY_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_js_stack_check_op(&self, idx: OpIndex) {
        let effects = OperationT::<JSStackCheckOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<JSStackCheckOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_JS_STACK_CHECK_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_load_op(&self, idx: OpIndex) {
        let effects = OperationT::<LoadOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<LoadOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_LOAD_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_load_trusted_pointer_op(&self, idx: OpIndex) {
        let effects = OperationT::<LoadTrustedPointerOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<LoadTrustedPointerOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_LOAD_TRUSTED_POINTER_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_simd128_lane_memory_op(&self, idx: OpIndex) {
        let effects = OperationT::<Simd128LaneMemoryOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<Simd128LaneMemoryOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_SIMD128_LANE_MEMORY_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_simd128_load_pair_deinterleave_op(&self, idx: OpIndex) {
        let effects = OperationT::<Simd128LoadPairDeinterleaveOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<Simd128LoadPairDeinterleaveOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_SIMD128_LOAD_PAIR_DEINTERLEAVE_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_simd128_load_transform_op(&self, idx: OpIndex) {
        let effects = OperationT::<Simd128LoadTransformOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<Simd128LoadTransformOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_SIMD128_LOAD_TRANSFORM_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_simd256_load_transform_op(&self, idx: OpIndex) {
        let effects = OperationT::<Simd256LoadTransformOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<Simd256LoadTransformOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_SIMD256_LOAD_TRANSFORM_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_store_op(&self, idx: OpIndex) {
        let effects = OperationT::<StoreOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<StoreOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_STORE_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_struct_atomic_rmw_op(&self, idx: OpIndex) {
        let effects = OperationT::<StructAtomicRMWOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<StructAtomicRMWOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_STRUCT_ATOMIC_RMW_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_struct_get_op(&self, idx: OpIndex) {
        let effects = OperationT::<StructGetOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<StructGetOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_STRUCT_GET_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_struct_set_op(&self, idx: OpIndex) {
        let effects = OperationT::<StructSetOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<StructSetOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_STRUCT_SET_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_tagged_bitcast_op(&self, idx: OpIndex) {
        let effects = OperationT::<TaggedBitcastOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<TaggedBitcastOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_TAGGED_BITCAST_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn update_epoch_wasm_stack_check_op(&self, idx: OpIndex) {
        let effects = OperationT::<WasmStackCheckOp>::effects_if_static();
        if !effects.to_bool() {
            effects.assign_value((*self.asm().get(idx)).cast::<WasmStackCheckOp>().effects());
        }
        if effects.arrow_mut().can_write() {
            self.m().current_epoch = self.current_epoch.wrapping_add(1);
        }
        if effects.arrow_mut().can_allocate_bit()
            || Self::is_still_to_be_lowered::<{ OPERATION_TO_OPCODE_V_WASM_STACK_CHECK_OP as u8 }>()
        {
            self.m().current_gc_epoch = self.current_gc_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn add_or_find_value_numbering_reducer(&self, op_idx: OpIndex) -> OpIndex {
        if self.is_disabled() {
            return op_idx;
        }
        let op = (*self.asm().output_graph().get_mut(op_idx)).cast_mut::<DeoptimizeIfOp>();
        if !self.effects_allow_gvn_op_deoptimize_if_op(op) {
            return op_idx;
        }
        self.rehash_if_needed();
        let mut hash: usize = 0;
        let entry = self.find_value_numbering_reducer(op, hash.p());
        if entry.is_empty() {
            entry.assign_move(Ptr::to(&mut ValueNumberingReducerEntry::<AssemblerOpInterfaceValueNumberingReducer> {
                value: op_idx,
                block: self.asm().current_block().index(),
                hash,
                depth_neighboring_entry: *self.depths_heads.back_mut(),
                epoch: self.epoch_of(op),
                _of: PhantomData,
            }));
            *self.depths_heads.back_mut().m() = entry;
            self.m().entry_count = self.entry_count.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1>>>::remove_last(self, op_idx);
            entry.value
        }
    }

    #[inline]
    pub unsafe fn find_value_numbering_reducer(
        &self,
        op: Ptr<DeoptimizeIfOp>,
        hash_ret: Ptr<usize>,
    ) -> Ptr<ValueNumberingReducerEntry<AssemblerOpInterfaceValueNumberingReducer>> {
        let epoch = self.epoch_of(op);
        let same_block_only = false;
        let hash = self.compute_hash_deoptimize_if_op(op, epoch);
        let start_index = hash & self.mask;
        let mut i = start_index;
        loop {
            let entry = self.table.index(i);
            if entry.is_empty() {
                if !hash_ret.is_null() {
                    *hash_ret.m() = hash;
                }
                return entry;
            }
            if entry.hash == hash {
                let entry_op = self.asm().output_graph().get_mut(entry.value);
                if entry_op.is::<{ OperationT::<DeoptimizeIfOp>::OPCODE as u8 }>()
                    && (!same_block_only || entry.block.eq(self.asm().current_block().index()))
                    && epoch == entry.epoch
                    && (*entry_op).cast::<DeoptimizeIfOp>().equals_for_gvn(op)
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            // DCHECK_NE(start_index, next_entry_index(i));
            i = self.next_entry_index(i);
        }
    }

    /// If the table is too full, double its size and re-insert the old entries.
    #[inline]
    pub unsafe fn rehash_if_needed(&self) {
        if self.table.size().wrapping_sub(self.table.size() / 4) > self.entry_count {
            return;
        }
        self.m().table = self
            .asm()
            .phase_zone()
            .new_vector::<ValueNumberingReducerEntry<AssemblerOpInterfaceValueNumberingReducer>>(
                self.table.size().wrapping_mul(2),
            );
        let new_table = self.table;
        self.m().mask = self.table.size().wrapping_sub(1);
        let mask = self.mask;
        let mut depth_idx: usize = 0;
        while depth_idx < self.depths_heads.size() {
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
            let mut entry = *self.depths_heads.index_mut(depth_idx);
            *self.depths_heads.index_mut(depth_idx).m() = Ptr::null();
            while !entry.is_null() {
                let mut i = entry.hash & mask;
                loop {
                    if new_table.index(i).hash == 0 {
                        new_table.index(i).assign(entry);
                        let next_entry = entry.depth_neighboring_entry;
                        new_table.index(i).m().depth_neighboring_entry = *self.depths_heads.index_mut(depth_idx);
                        *self.depths_heads.index_mut(depth_idx).m() = new_table.index(i);
                        entry = next_entry;
                        break;
                    }
                    i = self.next_entry_index(i);
                }
            }
            depth_idx += 1;
        }
    }

    #[inline]
    pub unsafe fn compute_hash_value_numbering_reducer(&self, op: Ptr<PhiOp>, epoch: i32) -> usize {
        let mut hash = op.hash_value();
        hash = fast_hash_combine_block_index_usize(self.asm().current_block().index(), hash);
        if epoch != MAX_EPOCH {
            hash = fast_hash_combine_i32_usize(epoch, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }
}
