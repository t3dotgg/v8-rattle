//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/integral_constant.h, third_party/libc++/src/include/__type_traits/invoke.h, third_party/libc++/src/include/__type_traits/make_unsigned.h

use crate::lib::functional;
use crate::lib::algorithm::{AllOfClosureIsEmptyClosureFreeListEntry, FindGenericClosure, LessVoid, __equal_to};
use crate::lib::functional::{EqualToVoid, RangesLess};
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::lib::tuple::{TupleI16I32U8, TupleI16I32U8_2, TupleI16U8};
use crate::lib::type_traits::{InvokeVoidReturnWrapperVoid, __invoke_void_return_wrapper, integral_constant};
use crate::lib::variant::{__convert_to_bool, monostate};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::globals::VariableMode;
use crate::src::compiler::backend::register_allocator::{
    InactiveLiveRangeOrdering, LiveRange, LiveRangeOrdering, TopLevelLiveRange, UseInterval,
};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::heap_refs::{MapRef, NameRef};
use crate::src::compiler::js_operator::PrintEmbeddedHintParameterClosure;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::Opcode;
use crate::src::copies::lib::functional::logical_not;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::heap::cppgc_internal::free_list::FreeListEntry;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollectorAllocationObserver;
use crate::src::heap::mark_compact::ClearFlushedJsFunctionsClosure;
use crate::src::maglev::maglev_assembler::{MaglevAssembler, MapCompare, ValueIsCompressed, ZoneLabelRef};
use crate::src::maglev::maglev_cse::HashNodeClosure;
use crate::src::maglev::maglev_ir::{
    BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt,
    CheckValueEqualsString, CheckedInternalizedString, Float64ToSilencedFloat64, FunctionEntryStackCheck,
    HasInPrototypeChain, LoadContextSlot, MigrateMapIfNeeded, NewConsString, Node, RegisterSnapshot,
    StoreContextSlotWithWriteBarrier, ThrowReferenceErrorIfTdzHole, ToNumberOrNumeric,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::{
    CommonSubexpressionEliminationProcessorTryCSEClosure,
    CommonSubexpressionEliminationProcessorTryCSEClosureNewConsString,
};
use crate::src::maglev::x64::maglev_ir_x64::ReduceInterruptBudgetType;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::objects::ObjectConversion;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::profiler::profile_generator::SourcePositionTuple;
use crate::src::regexp::regexp_bytecodes::{
    BytecodeOperandNamesOperandPushBacktrack, BytecodeOperandNamesOperandSkipUntilBitInTable,
    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable, BytecodeOperandNamesOperandSkipUntilOneOfMasked3,
    BytecodeOperandsBaseForEachOperandClosurePushBacktrackForEachOperandOfTypeClosure,
    BytecodeOperandsSkipUntilBitInTable, BytecodeOperandsSkipUntilGtOrNotBitInTable,
    BytecodeOperandsSkipUntilOneOfMasked3,
};
use crate::src::regexp::regexp_code_generator::GetArgumentValuesAsTupleClosure;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::canonical_types::{CanonicalEquality, CanonicalType};
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
use crate::src::wasm::wasm_debug::{DebugSideTableEntry, EntryPositionLess};

impl integral_constant<Opcode> {
    pub const VALUE_ABORT_CSA_DCHECK: Opcode = Opcode::AbortCSADcheck;

    pub const VALUE_ALLOCATE: Opcode = Opcode::Allocate;

    pub const VALUE_ANY_CONVERT_EXTERN: Opcode = Opcode::AnyConvertExtern;

    pub const VALUE_ARGUMENTS_LENGTH: Opcode = Opcode::ArgumentsLength;

    pub const VALUE_ARRAY_ATOMIC_RMW: Opcode = Opcode::ArrayAtomicRMW;

    pub const VALUE_ARRAY_GET: Opcode = Opcode::ArrayGet;

    pub const VALUE_ARRAY_LENGTH: Opcode = Opcode::ArrayLength;

    pub const VALUE_ARRAY_SET: Opcode = Opcode::ArraySet;

    pub const VALUE_ASSERT_NOT_NULL: Opcode = Opcode::AssertNotNull;

    pub const VALUE_ASSUME_MAP: Opcode = Opcode::AssumeMap;

    pub const VALUE_ATOMIC_RMW: Opcode = Opcode::AtomicRMW;

    pub const VALUE_ATOMIC_WORD32_PAIR: Opcode = Opcode::AtomicWord32Pair;

    pub const VALUE_BIGINT_BINOP: Opcode = Opcode::BigIntBinop;

    pub const VALUE_BIGINT_COMPARISON: Opcode = Opcode::BigIntComparison;

    pub const VALUE_BIGINT_UNARY: Opcode = Opcode::BigIntUnary;

    pub const VALUE_BITCAST_WORD32_PAIR_TO_FLOAT64: Opcode = Opcode::BitcastWord32PairToFloat64;

    pub const VALUE_BRANCH: Opcode = Opcode::Branch;

    pub const VALUE_CALL: Opcode = Opcode::Call;

    pub const VALUE_CATCH_BLOCK_BEGIN: Opcode = Opcode::CatchBlockBegin;

    pub const VALUE_CHANGE: Opcode = Opcode::Change;

    pub const VALUE_CHANGE_OR_DEOPT: Opcode = Opcode::ChangeOrDeopt;

    pub const VALUE_CHECK_EQUALS_INTERNALIZED_STRING: Opcode = Opcode::CheckEqualsInternalizedString;

    pub const VALUE_CHECK_EXCEPTION: Opcode = Opcode::CheckException;

    pub const VALUE_CHECK_HOMOMORPHIC: Opcode = Opcode::CheckHomomorphic;

    pub const VALUE_CHECK_MAGLEV_TYPE: Opcode = Opcode::CheckMaglevType;

    pub const VALUE_CHECK_MAPS: Opcode = Opcode::CheckMaps;

    pub const VALUE_CHECK_TURBOSHAFT_TYPE_OF: Opcode = Opcode::CheckTurboshaftTypeOf;

    pub const VALUE_CHECKED_CLOSURE: Opcode = Opcode::CheckedClosure;

    pub const VALUE_COMMENT: Opcode = Opcode::Comment;

    pub const VALUE_COMPARE_MAPS: Opcode = Opcode::CompareMaps;

    pub const VALUE_COMPARISON: Opcode = Opcode::Comparison;

    pub const VALUE_CONSTANT: Opcode = Opcode::Constant;

    pub const VALUE_CONVERT: Opcode = Opcode::Convert;

    pub const VALUE_CONVERT_JS_PRIMITIVE_TO_OBJECT: Opcode = Opcode::ConvertJSPrimitiveToObject;

    pub const VALUE_CONVERT_JS_PRIMITIVE_TO_UNTAGGED: Opcode = Opcode::ConvertJSPrimitiveToUntagged;

    pub const VALUE_CONVERT_JS_PRIMITIVE_TO_UNTAGGED_OR_DEOPT: Opcode = Opcode::ConvertJSPrimitiveToUntaggedOrDeopt;

    pub const VALUE_CONVERT_UNTAGGED_TO_JS_PRIMITIVE: Opcode = Opcode::ConvertUntaggedToJSPrimitive;

    pub const VALUE_CONVERT_WORD_TO_SMI_OR_DEOPT: Opcode = Opcode::ConvertWordToSmiOrDeopt;

    pub const VALUE_DEAD: Opcode = Opcode::Dead;

    pub const VALUE_DEBUG_BREAK: Opcode = Opcode::DebugBreak;

    pub const VALUE_DEBUG_PRINT: Opcode = Opcode::DebugPrint;

    pub const VALUE_DEOPTIMIZE: Opcode = Opcode::Deoptimize;

    pub const VALUE_DEOPTIMIZE_IF: Opcode = Opcode::DeoptimizeIf;

    pub const VALUE_DIDNT_THROW: Opcode = Opcode::DidntThrow;

    pub const VALUE_DOUBLE_ARRAY_MIN_MAX: Opcode = Opcode::DoubleArrayMinMax;

    pub const VALUE_ENSURE_WRITABLE_FAST_ELEMENTS: Opcode = Opcode::EnsureWritableFastElements;

    pub const VALUE_EXTERN_CONVERT_ANY: Opcode = Opcode::ExternConvertAny;

    pub const VALUE_FAST_API_CALL: Opcode = Opcode::FastApiCall;

    pub const VALUE_FIND_ORDERED_HASH_ENTRY: Opcode = Opcode::FindOrderedHashEntry;

    pub const VALUE_FLOAT64_SAME_VALUE: Opcode = Opcode::Float64SameValue;

    pub const VALUE_FLOAT_BINOP: Opcode = Opcode::FloatBinop;

    pub const VALUE_FLOAT_IS: Opcode = Opcode::FloatIs;

    pub const VALUE_FLOAT_UNARY: Opcode = Opcode::FloatUnary;

    pub const VALUE_FRAME_CONSTANT: Opcode = Opcode::FrameConstant;

    pub const VALUE_FRAME_STATE: Opcode = Opcode::FrameState;

    pub const VALUE_GENERIC_BINOP: Opcode = Opcode::GenericBinop;

    pub const VALUE_GENERIC_UNOP: Opcode = Opcode::GenericUnop;

    pub const VALUE_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA: Opcode = Opcode::GetContinuationPreservedEmbedderData;

    pub const VALUE_GLOBAL_GET: Opcode = Opcode::GlobalGet;

    pub const VALUE_GLOBAL_SET: Opcode = Opcode::GlobalSet;

    pub const VALUE_GOTO: Opcode = Opcode::Goto;

    pub const VALUE_IS_NULL: Opcode = Opcode::IsNull;

    pub const VALUE_IS_ROOT_CONSTANT: Opcode = Opcode::IsRootConstant;

    pub const VALUE_JS_STACK_CHECK: Opcode = Opcode::JSStackCheck;

    pub const VALUE_LOAD: Opcode = Opcode::Load;

    pub const VALUE_LOAD_DATA_VIEW_ELEMENT: Opcode = Opcode::LoadDataViewElement;

    pub const VALUE_LOAD_DICTIONARY_FIELD: Opcode = Opcode::LoadDictionaryField;

    pub const VALUE_LOAD_EXTERNAL_POINTER: Opcode = Opcode::LoadExternalPointer;

    pub const VALUE_LOAD_FIELD_BY_INDEX: Opcode = Opcode::LoadFieldByIndex;

    pub const VALUE_LOAD_MESSAGE: Opcode = Opcode::LoadMessage;

    pub const VALUE_LOAD_ROOT_REGISTER: Opcode = Opcode::LoadRootRegister;

    pub const VALUE_LOAD_STACK_ARGUMENT: Opcode = Opcode::LoadStackArgument;

    pub const VALUE_LOAD_STACK_POINTER: Opcode = Opcode::LoadStackPointer;

    pub const VALUE_LOAD_TRUSTED_POINTER: Opcode = Opcode::LoadTrustedPointer;

    pub const VALUE_LOAD_TYPED_ELEMENT: Opcode = Opcode::LoadTypedElement;

    pub const VALUE_MAJOR_GC_FOR_COMPILER_TESTING: Opcode = Opcode::MajorGCForCompilerTesting;

    pub const VALUE_MAKE_TUPLE: Opcode = Opcode::MakeTuple;

    pub const VALUE_MAYBE_GROW_FAST_ELEMENTS: Opcode = Opcode::MaybeGrowFastElements;

    pub const VALUE_MEMORY_BARRIER: Opcode = Opcode::MemoryBarrier;

    pub const VALUE_MEMORY_COPY: Opcode = Opcode::MemoryCopy;

    pub const VALUE_MEMORY_FILL: Opcode = Opcode::MemoryFill;

    pub const VALUE_NEW_ARGUMENTS_ELEMENTS: Opcode = Opcode::NewArgumentsElements;

    pub const VALUE_NEW_ARRAY: Opcode = Opcode::NewArray;

    pub const VALUE_NEW_CONS_STRING: Opcode = Opcode::NewConsString;

    pub const VALUE_NULL: Opcode = Opcode::Null;

    pub const VALUE_OBJECT_IS: Opcode = Opcode::ObjectIs;

    pub const VALUE_OBJECT_IS_NUMERIC_VALUE: Opcode = Opcode::ObjectIsNumericValue;

    pub const VALUE_OSR_VALUE: Opcode = Opcode::OsrValue;

    pub const VALUE_OVERFLOW_CHECKED_BINOP: Opcode = Opcode::OverflowCheckedBinop;

    pub const VALUE_OVERFLOW_CHECKED_UNARY: Opcode = Opcode::OverflowCheckedUnary;

    pub const VALUE_PARAMETER: Opcode = Opcode::Parameter;

    pub const VALUE_PAUSE: Opcode = Opcode::Pause;

    pub const VALUE_PENDING_LOOP_PHI: Opcode = Opcode::PendingLoopPhi;

    pub const VALUE_PHI: Opcode = Opcode::Phi;

    pub const VALUE_PREPARE_FOR_LOOP: Opcode = Opcode::PrepareForLoop;

    pub const VALUE_PROCESS_WASM_ARGUMENT: Opcode = Opcode::ProcessWasmArgument;

    pub const VALUE_PROJECTION: Opcode = Opcode::Projection;

    pub const VALUE_RETAIN: Opcode = Opcode::Retain;

    pub const VALUE_RETURN: Opcode = Opcode::Return;

    pub const VALUE_ROOT_CONSTANT: Opcode = Opcode::RootConstant;

    pub const VALUE_RTT_CANON: Opcode = Opcode::RttCanon;

    pub const VALUE_RUNTIME_ABORT: Opcode = Opcode::RuntimeAbort;

    pub const VALUE_SAME_VALUE: Opcode = Opcode::SameValue;

    pub const VALUE_SELECT: Opcode = Opcode::Select;

    pub const VALUE_SET_CONTINUATION_PRESERVED_EMBEDDER_DATA: Opcode = Opcode::SetContinuationPreservedEmbedderData;

    pub const VALUE_SET_STACK_POINTER: Opcode = Opcode::SetStackPointer;

    pub const VALUE_SHIFT: Opcode = Opcode::Shift;

    pub const VALUE_SIMD128_BINOP: Opcode = Opcode::Simd128Binop;

    pub const VALUE_SIMD128_CONSTANT: Opcode = Opcode::Simd128Constant;

    pub const VALUE_SIMD128_EXTRACT_LANE: Opcode = Opcode::Simd128ExtractLane;

    pub const VALUE_SIMD128_LANE_MEMORY: Opcode = Opcode::Simd128LaneMemory;

    pub const VALUE_SIMD128_LOAD_PAIR_DEINTERLEAVE: Opcode = Opcode::Simd128LoadPairDeinterleave;

    pub const VALUE_SIMD128_LOAD_TRANSFORM: Opcode = Opcode::Simd128LoadTransform;

    pub const VALUE_SIMD128_MOVE_LANE: Opcode = Opcode::Simd128MoveLane;

    pub const VALUE_SIMD128_REDUCE: Opcode = Opcode::Simd128Reduce;

    pub const VALUE_SIMD128_REPLACE_LANE: Opcode = Opcode::Simd128ReplaceLane;

    pub const VALUE_SIMD128_SHIFT: Opcode = Opcode::Simd128Shift;

    pub const VALUE_SIMD128_SHUFFLE: Opcode = Opcode::Simd128Shuffle;

    pub const VALUE_SIMD128_SPLAT: Opcode = Opcode::Simd128Splat;

    pub const VALUE_SIMD128_TERNARY: Opcode = Opcode::Simd128Ternary;

    pub const VALUE_SIMD128_TEST: Opcode = Opcode::Simd128Test;

    pub const VALUE_SIMD128_UNARY: Opcode = Opcode::Simd128Unary;

    pub const VALUE_SIMD256_BINOP: Opcode = Opcode::Simd256Binop;

    pub const VALUE_SIMD256_CONSTANT: Opcode = Opcode::Simd256Constant;

    pub const VALUE_SIMD256_EXTRACT128_LANE: Opcode = Opcode::Simd256Extract128Lane;

    pub const VALUE_SIMD256_LOAD_TRANSFORM: Opcode = Opcode::Simd256LoadTransform;

    pub const VALUE_SIMD256_SHIFT: Opcode = Opcode::Simd256Shift;

    pub const VALUE_SIMD256_SHUFD: Opcode = Opcode::Simd256Shufd;

    pub const VALUE_SIMD256_SHUFPS: Opcode = Opcode::Simd256Shufps;

    pub const VALUE_SIMD256_SPLAT: Opcode = Opcode::Simd256Splat;

    pub const VALUE_SIMD256_TERNARY: Opcode = Opcode::Simd256Ternary;

    pub const VALUE_SIMD256_UNARY: Opcode = Opcode::Simd256Unary;

    pub const VALUE_SIMD256_UNPACK: Opcode = Opcode::Simd256Unpack;

    pub const VALUE_SIMD_PACK128_TO256: Opcode = Opcode::SimdPack128To256;

    pub const VALUE_STACK_POINTER_GREATER_THAN: Opcode = Opcode::StackPointerGreaterThan;

    pub const VALUE_STACK_SLOT: Opcode = Opcode::StackSlot;

    pub const VALUE_STATIC_ASSERT: Opcode = Opcode::StaticAssert;

    pub const VALUE_STORE: Opcode = Opcode::Store;

    pub const VALUE_STORE_DATA_VIEW_ELEMENT: Opcode = Opcode::StoreDataViewElement;

    pub const VALUE_STORE_MESSAGE: Opcode = Opcode::StoreMessage;

    pub const VALUE_STORE_TYPED_ELEMENT: Opcode = Opcode::StoreTypedElement;

    pub const VALUE_STRING_AS_WTF16: Opcode = Opcode::StringAsWtf16;

    pub const VALUE_STRING_AT: Opcode = Opcode::StringAt;

    pub const VALUE_STRING_COMPARISON: Opcode = Opcode::StringComparison;

    pub const VALUE_STRING_CONCAT: Opcode = Opcode::StringConcat;

    pub const VALUE_STRING_FROM_CODE_POINT_AT: Opcode = Opcode::StringFromCodePointAt;

    pub const VALUE_STRING_INDEX_OF: Opcode = Opcode::StringIndexOf;

    pub const VALUE_STRING_LENGTH: Opcode = Opcode::StringLength;

    pub const VALUE_STRING_LOCALE_COMPARE_INTL: Opcode = Opcode::StringLocaleCompareIntl;

    pub const VALUE_STRING_OR_ODDBALL_STRICT_EQUAL: Opcode = Opcode::StringOrOddballStrictEqual;

    pub const VALUE_STRING_PREPARE_FOR_GET_CODE_UNIT: Opcode = Opcode::StringPrepareForGetCodeUnit;

    pub const VALUE_STRING_SLICE: Opcode = Opcode::StringSlice;

    pub const VALUE_STRING_SUBSTRING: Opcode = Opcode::StringSubstring;

    pub const VALUE_STRING_TO_CASE_INTL: Opcode = Opcode::StringToCaseIntl;

    pub const VALUE_STRUCT_ATOMIC_RMW: Opcode = Opcode::StructAtomicRMW;

    pub const VALUE_STRUCT_GET: Opcode = Opcode::StructGet;

    pub const VALUE_STRUCT_SET: Opcode = Opcode::StructSet;

    pub const VALUE_SWITCH: Opcode = Opcode::Switch;

    pub const VALUE_TAGGED_BITCAST: Opcode = Opcode::TaggedBitcast;

    pub const VALUE_TAIL_CALL: Opcode = Opcode::TailCall;

    pub const VALUE_TO_NUMBER_OR_NUMERIC: Opcode = Opcode::ToNumberOrNumeric;

    pub const VALUE_TRANSITION_AND_STORE_ARRAY_ELEMENT: Opcode = Opcode::TransitionAndStoreArrayElement;

    pub const VALUE_TRANSITION_ELEMENTS_KIND: Opcode = Opcode::TransitionElementsKind;

    pub const VALUE_TRANSITION_ELEMENTS_KIND_OR_CHECK_MAP: Opcode = Opcode::TransitionElementsKindOrCheckMap;

    pub const VALUE_TRAP_IF: Opcode = Opcode::TrapIf;

    pub const VALUE_TRUNCATE_JS_PRIMITIVE_TO_UNTAGGED: Opcode = Opcode::TruncateJSPrimitiveToUntagged;

    pub const VALUE_TRUNCATE_JS_PRIMITIVE_TO_WORD32_OR_DEOPT: Opcode = Opcode::TruncateJSPrimitiveToWord32OrDeopt;

    pub const VALUE_TRY_CHANGE: Opcode = Opcode::TryChange;

    pub const VALUE_TYPED_ARRAY_LENGTH: Opcode = Opcode::TypedArrayLength;

    pub const VALUE_UNREACHABLE: Opcode = Opcode::Unreachable;

    pub const VALUE_WASM_ALLOCATE_ARRAY: Opcode = Opcode::WasmAllocateArray;

    pub const VALUE_WASM_ALLOCATE_STRUCT: Opcode = Opcode::WasmAllocateStruct;

    pub const VALUE_WASM_FX_ARG_BUFFER: Opcode = Opcode::WasmFXArgBuffer;

    pub const VALUE_WASM_INC_COVERAGE_COUNTER: Opcode = Opcode::WasmIncCoverageCounter;

    pub const VALUE_WASM_REF_FUNC: Opcode = Opcode::WasmRefFunc;

    pub const VALUE_WASM_STACK_CHECK: Opcode = Opcode::WasmStackCheck;

    pub const VALUE_WASM_TRAP: Opcode = Opcode::WasmTrap;

    pub const VALUE_WASM_TYPE_ANNOTATION: Opcode = Opcode::WasmTypeAnnotation;

    pub const VALUE_WASM_TYPE_CAST: Opcode = Opcode::WasmTypeCast;

    pub const VALUE_WASM_TYPE_CHECK: Opcode = Opcode::WasmTypeCheck;

    pub const VALUE_WEAK_COLLECTION_GET: Opcode = Opcode::WeakCollectionGet;

    pub const VALUE_WORD32_PAIR_BINOP: Opcode = Opcode::Word32PairBinop;

    pub const VALUE_WORD64_ADD3: Opcode = Opcode::Word64Add3;

    pub const VALUE_WORD64_ADD_SUB128_BINOP: Opcode = Opcode::Word64AddSub128Binop;

    pub const VALUE_WORD64_MUL_WIDE: Opcode = Opcode::Word64MulWide;

    pub const VALUE_WORD_BINOP: Opcode = Opcode::WordBinop;

    pub const VALUE_WORD_BINOP_DEOPT_ON_OVERFLOW: Opcode = Opcode::WordBinopDeoptOnOverflow;

    pub const VALUE_WORD_UNARY: Opcode = Opcode::WordUnary;
}

#[inline]
pub unsafe fn __invoke_print_embedded_hint_parameter_closure(
    __args: *mut PrintEmbeddedHintParameterClosure,
    __args_2: monostate,
) {
    PrintEmbeddedHintParameterClosure::call_monostate(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_compressed_object_slot(
    __args: *mut ClearFlushedJsFunctionsClosure,
    __args_2: TaggedHeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: TaggedHeapObject,
) {
    ClearFlushedJsFunctionsClosure::call(__args, __args_2, __args_3, TaggedObject::from_tagged_impl(__args_4.base));
}

#[inline]
pub unsafe fn __invoke_hash_node_closure(
    __args: *mut HashNodeClosure<ThrowReferenceErrorIfTdzHole>,
    __args_2: *mut NameRef,
) -> usize {
    HashNodeClosure::<ThrowReferenceErrorIfTdzHole>::call_throw_reference_error_if_tdz_hole(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke(
    __args: *mut CommonSubexpressionEliminationProcessorTryCSEClosureNewConsString,
) -> *mut NewConsString {
    CommonSubexpressionEliminationProcessorTryCSEClosureNewConsString::call_new_cons_string(__args)
}

#[inline]
pub unsafe fn __invoke_2(
    __args: *mut CommonSubexpressionEliminationProcessorTryCSEClosure<Float64ToSilencedFloat64>,
) -> *mut Float64ToSilencedFloat64 {
    <CommonSubexpressionEliminationProcessorTryCSEClosure<Float64ToSilencedFloat64>>::call_float64_to_silenced_float64(
        __args,
    )
}

#[inline]
pub unsafe fn __invoke_for_each_operand_closure(
    __args: *mut BytecodeOperandsBaseForEachOperandClosurePushBacktrackForEachOperandOfTypeClosure,
    __args_2: integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
) {
    BytecodeOperandsBaseForEachOperandClosurePushBacktrackForEachOperandOfTypeClosure::call_for_each_operand_of_type_closure(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_get_argument_values_as_tuple_closure(
    ret: *mut TupleI16I32U8_2,
    __args: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilBitInTable>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
) {
    GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilBitInTable>::call_skip_until_bit_in_table(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    );
}

#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_get_argument_values_as_tuple_closure(
    ret: *mut TupleI16U8,
    __args: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilGtOrNotBitInTable>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
) {
    GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilGtOrNotBitInTable>::call_bytecode_operands(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand(
    ret: *mut TupleI16I32U8,
    __args: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked3>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_13: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_14: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_15: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_16: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_17: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_18: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_19: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_20: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_21: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
) {
    GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilOneOfMasked3>::call_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand(ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11, __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21);
}

#[inline]
pub unsafe fn __invoke_all_of_closure(
    __args: *mut AllOfClosureIsEmptyClosureFreeListEntry,
    __args_2: *mut FreeListEntry,
) -> bool {
    AllOfClosureIsEmptyClosureFreeListEntry::call_free_list_entry(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_find_generic_closure(
    __args: *mut FindGenericClosure<*mut *mut StatsCollectorAllocationObserver, *mut rt::c_void>,
    __args_2: *mut StatsCollectorAllocationObserver,
) -> bool {
    FindGenericClosure::<*mut *mut StatsCollectorAllocationObserver, *mut rt::c_void>::call_allocation_observer(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_fn(__args: Option<unsafe fn(u8) -> bool>, __args_2: VariableMode) -> bool {
    rt::known(__args)(__args_2 as u8)
}

#[inline]
pub unsafe fn __invoke_canonical_type(
    __args: *mut rt::MemberFn,
    __args_2: *const CanonicalEquality,
    __args_3: *const CanonicalType,
    __args_4: *const CanonicalType,
) -> bool {
    (*__args)
        .get::<unsafe fn(*const CanonicalEquality, *const CanonicalType, *const CanonicalType) -> bool, _>(__args_2)(
        (*__args).adjust(__args_2 as *mut CanonicalEquality),
        __args_3,
        __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_canonical_value_type(
    __args: *mut rt::MemberFn,
    __args_2: *const CanonicalEquality,
    __args_3: CanonicalValueType,
    __args_4: CanonicalValueType,
) -> bool {
    (*__args).get::<unsafe fn(*const CanonicalEquality, u32, u32) -> bool, _>(__args_2)(
        (*__args).adjust(__args_2 as *mut CanonicalEquality),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
    )
}

#[inline]
pub unsafe fn __invoke_member_loop_info(__args: *mut rt::MemberFn, __args_2: *const LoopInfo) -> i32 {
    (*__args).get::<unsafe fn(*const LoopInfo) -> i32, _>(__args_2)((*__args).adjust(__args_2 as *mut LoopInfo))
}

#[inline]
pub unsafe fn __invoke_member_loop_info_ref(__args: *mut rt::MemberFn, __args_2: *mut LoopInfo) -> i32 {
    (*__args).get::<unsafe fn(*const LoopInfo) -> i32, _>(__args_2)((*__args).adjust(__args_2))
}

#[inline]
pub unsafe fn __invoke_monostate(
    __args: __convert_to_bool<EqualToVoid>,
    __args_2: monostate,
    __args_3: monostate,
) -> bool {
    __args.call_monostate(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_binary_operation_hint(
    __args: __convert_to_bool<EqualToVoid>,
    __args_2: BinaryOperationHint,
    __args_3: BinaryOperationHint,
) -> bool {
    __args.call_binary_operation_hint(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_compare_operation_hint(
    __args: __convert_to_bool<EqualToVoid>,
    __args_2: CompareOperationHint,
    __args_3: CompareOperationHint,
) -> bool {
    __args.call_compare_operation_hint(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_u8_equal_to(__args: __equal_to, __args_2: i8, __args_3: u8) -> bool {
    __args.call_i8_u8(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_string(
    __args: __equal_to,
    __args_2: *const basic_string<i8>,
    __args_3: *const basic_string<i8>,
) -> bool {
    __args.call_string(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_i8(__args: __equal_to, __args_2: u8, __args_3: i8) -> bool {
    __args.call_u8_i8(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_u16(__args: __equal_to, __args_2: u16, __args_3: u16) -> bool {
    __args.call_u16(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_op_index(__args: __equal_to, __args_2: OpIndex, __args_3: OpIndex) -> bool {
    __args.call_op_index(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_value_type(__args: __equal_to, __args_2: ValueType, __args_3: ValueType) -> bool {
    __args.call_value_type(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_f64(__args: __equal_to, __args_2: f64, __args_3: f64) -> bool {
    __args.call_f64(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_f32(__args: __equal_to, __args_2: f32, __args_3: f32) -> bool {
    __args.call_f32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_u32_ref(__args: __equal_to, __args_2: u32, __args_3: u32) -> bool {
    __args.call_u32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_machine_type(__args: __equal_to, __args_2: MachineType, __args_3: MachineType) -> bool {
    __args.call_machine_type(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_u8_void(__args: LessVoid, __args_2: u8, __args_3: u8) -> bool {
    __args.call_u8_u8(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_usize(__args: LessVoid, __args_2: usize, __args_3: usize) -> bool {
    __args.call_usize_usize(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_source_position_tuple(
    __args: LessVoid,
    __args_2: SourcePositionTuple,
    __args_3: SourcePositionTuple,
) -> bool {
    __args.call_source_position_tuple(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_use_interval(__args: LessVoid, __args_2: UseInterval, __args_3: UseInterval) -> bool {
    __args.call_use_interval(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_u32(__args: functional::LessVoid, __args_2: u32, __args_3: u32) -> bool {
    __args.call_u32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_usize_logical_not_ref(__args: logical_not, __args_2: usize) -> bool { __args.call(__args_2) }

#[inline]
pub unsafe fn __invoke_isize(__args: RangesLess, __args_2: isize, __args_3: isize) -> bool {
    __args.call_isize(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_live_range(
    __args: InactiveLiveRangeOrdering,
    __args_2: *mut LiveRange,
    __args_3: *mut LiveRange,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_top_level_live_range(
    __args: LiveRangeOrdering,
    __args_2: *mut TopLevelLiveRange,
    __args_3: *mut TopLevelLiveRange,
) -> bool {
    __args.call(__args_2 as *const LiveRange, __args_3 as *const LiveRange)
}

#[inline]
pub unsafe fn __invoke_debug_side_table_entry(
    __args: EntryPositionLess,
    __args_2: *const DebugSideTableEntry,
    __args_3: *const DebugSideTableEntry,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_object_conversion(
    __args: Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ObjectConversion,
    __args_4: Register,
    __args_5: Register,
    __args_6: *mut ToNumberOrNumeric,
    __args_7: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        __args_3 as i32,
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        __args_6,
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_register_register(
    __args: Option<
        unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
    >,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: Register,
    __args_5: Register,
    __args_6: Register,
    __args_7: *mut StoreContextSlotWithWriteBarrier,
    __args_8: ZoneLabelRef,
    __args_9: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7,
        rt::same_bytes(__args_8),
        rt::same_bytes(__args_9),
    );
}

#[inline]
pub unsafe fn __invoke_register_register_snapshot(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: Register,
    __args_5: Register,
    __args_6: RegisterSnapshot,
    __args_7: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        __args_6,
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_register_zone_label_ref(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: Register,
    __args_5: *mut LoadContextSlot,
    __args_6: ZoneLabelRef,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), __args_5, rt::same_bytes(__args_6));
}

#[inline]
pub unsafe fn __invoke_register_map_ref(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: Register,
    __args_5: RegisterSnapshot,
    __args_6: MapRef,
    __args_7: bool,
    __args_8: ZoneLabelRef,
    __args_9: optional<Register>,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        __args_5,
        rt::same_bytes(__args_6),
        __args_7,
        rt::same_bytes(__args_8),
        rt::same_bytes(__args_9),
    );
}

#[inline]
pub unsafe fn __invoke_register_maglev_assembler(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: ZoneLabelRef,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4));
}

#[inline]
pub unsafe fn __invoke_builtin_string_prototype_char_code_or_code_point_at_mode(
    __args: Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>,
    __args_2: *mut MaglevAssembler,
    __args_3: BuiltinStringPrototypeCharCodeOrCodePointAtMode,
    __args_4: RegisterSnapshot,
    __args_5: ZoneLabelRef,
    __args_6: Register,
    __args_7: Register,
    __args_8: Register,
) {
    rt::known(__args)(
        __args_2,
        __args_3 as u32,
        __args_4,
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
        rt::same_bytes(__args_8),
    );
}

#[inline]
pub unsafe fn __invoke_check_value_equals_string(
    __args: Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
    __args_2: *mut MaglevAssembler,
    __args_3: *mut CheckValueEqualsString,
    __args_4: ZoneLabelRef,
    __args_5: DeoptimizeReason,
) {
    rt::known(__args)(__args_2, __args_3, rt::same_bytes(__args_4), __args_5 as u8);
}

#[inline]
pub unsafe fn __invoke_register_snapshot_zone_label_ref_i32(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: Register,
    __args_5: Builtin,
    __args_6: i32,
    __args_7: ZoneLabelRef,
) {
    rt::known(__args)(__args_2, __args_3, rt::same_bytes(__args_4), __args_5, __args_6, rt::same_bytes(__args_7));
}

#[inline]
pub unsafe fn __invoke_register_snapshot_zone_label_ref_register(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: Register,
    __args_5: Builtin,
    __args_6: Register,
    __args_7: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        __args_3,
        rt::same_bytes(__args_4),
        __args_5,
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_register_snapshot_register_register(
    __args: Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: Register,
    __args_5: Register,
    __args_6: Register,
    __args_7: Register,
    __args_8: Register,
    __args_9: *mut HasInPrototypeChain,
    __args_10: ZoneLabelRef,
    __args_11: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        __args_3,
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
        rt::same_bytes(__args_8),
        __args_9,
        rt::same_bytes(__args_10),
        rt::same_bytes(__args_11),
    );
}

#[inline]
pub unsafe fn __invoke_register_snapshot_maglev_assembler(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt)>,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: *mut MapCompare,
    __args_5: *mut CheckMapsWithMigrationAndDeopt,
) {
    rt::known(__args)(__args_2, __args_3, *__args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_register_snapshot_register_zone_label_ref(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: ZoneLabelRef,
    __args_5: Register,
    __args_6: Register,
    __args_7: Register,
) {
    rt::known(__args)(
        __args_2,
        __args_3,
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_register_snapshot_migrate_map_if_needed(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: ZoneLabelRef,
    __args_5: Register,
    __args_6: Register,
    __args_7: *mut MigrateMapIfNeeded,
) {
    rt::known(__args)(
        __args_2,
        __args_3,
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7,
    );
}

#[inline]
pub unsafe fn __invoke_register_snapshot_fn(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration)>,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: ZoneLabelRef,
    __args_5: *mut MapCompare,
    __args_6: *mut CheckMapsWithMigration,
) {
    rt::known(__args)(__args_2, __args_3, rt::same_bytes(__args_4), *__args_5, __args_6);
}

#[inline]
pub unsafe fn __invoke_zone_label_ref_i32_trusted_pointer_tag(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: i32,
    __args_6: Register,
    __args_7: RegisterSnapshot,
    __args_8: TrustedPointerTag,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        __args_5,
        rt::same_bytes(__args_6),
        __args_7,
        __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_zone_label_ref_i32_value_is_compressed(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: i32,
    __args_6: Register,
    __args_7: RegisterSnapshot,
    __args_8: ValueIsCompressed,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        __args_5,
        rt::same_bytes(__args_6),
        __args_7,
        __args_8 as u32,
    );
}

#[inline]
pub unsafe fn __invoke_zone_label_ref_register_register(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: Register,
    __args_6: Register,
    __args_7: RegisterSnapshot,
    __args_8: ValueIsCompressed,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7,
        __args_8 as u32,
    );
}

#[inline]
pub unsafe fn __invoke_zone_label_ref_register_checked_internalized_string(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: *mut CheckedInternalizedString,
    __args_5: Register,
    __args_6: Register,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), __args_4, rt::same_bytes(__args_5), rt::same_bytes(__args_6));
}

#[inline]
pub unsafe fn __invoke_zone_label_ref_builtin(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: *mut FunctionEntryStackCheck,
    __args_5: Builtin,
    __args_6: i32,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), __args_4, __args_5, __args_6);
}

#[inline]
pub unsafe fn __invoke_zone_label_ref_fn(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: *mut Node,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), __args_4);
}

#[inline]
pub unsafe fn __invoke_zone_label_ref_reduce_interrupt_budget_type(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: *mut Node,
    __args_5: ReduceInterruptBudgetType,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), __args_4, __args_5 as i32);
}

impl __invoke_void_return_wrapper<bool> {
    #[inline]
    pub unsafe fn __call_variable_mode(__args: Option<unsafe fn(u8) -> bool>, __args_2: VariableMode) -> bool {
        __invoke_fn(__args, __args_2)
    }
}

impl InvokeVoidReturnWrapperVoid {
    #[inline]
    pub unsafe fn __call_heap_object(
        __args: *mut ClearFlushedJsFunctionsClosure,
        __args_2: TaggedHeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: TaggedHeapObject,
    ) {
        __invoke_compressed_object_slot(__args, __args_2, __args_3, __args_4);
    }
}

#[inline]
pub unsafe fn __invoke_r_bool(__args: Option<unsafe fn(u8) -> bool>, __args_2: VariableMode) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_variable_mode(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_void(
    __args: *mut ClearFlushedJsFunctionsClosure,
    __args_2: TaggedHeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: TaggedHeapObject,
) {
    InvokeVoidReturnWrapperVoid::__call_heap_object(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __to_unsigned_like(__x: i16) -> u16 { __x as u16 }
